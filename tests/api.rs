//! The public interface, as a program depending on the library uses it.
//!
//! This file only uses what `autounattend` exports: if it no longer compiles, a change
//! breaks the code of those who use it.

use autounattend::position::{OFF, ON, REMOVE};
use autounattend::{
    AccountDraft, AccountName, Arch, Config, Disk, Draft, Firmware, ProblemKind, RowKind, Screen, Source, Tab,
    catalogue, generate,
};

#[test]
fn row_lookup() {
    let row = autounattend::row("dark-mode").expect("row of the catalogue");
    assert_eq!(row.kind, RowKind::Toggle);
    assert_eq!(row.tab.screen(), row.screen);
    assert_eq!(row.origin_position().id, OFF);
    assert!(row.position(ON).is_some_and(|position| !position.effects.is_empty()));
    assert!(autounattend::row("Dark-Mode").is_none(), "ids are case sensitive");
    assert!(autounattend::edition("pro").is_some());
}

#[test]
fn ids_roundtrip() {
    for &tab in Tab::ALL {
        assert_eq!(tab.to_string(), tab.id());
        assert_eq!(tab.id().parse::<Tab>().unwrap(), tab);
        let json = serde_json::to_string(&tab).unwrap();
        assert_eq!(json, format!("\"{}\"", tab.id()));
        assert_eq!(serde_json::from_str::<Tab>(&json).unwrap(), tab);
    }
    for &screen in Screen::ALL {
        assert_eq!(serde_json::to_value(screen).unwrap(), screen.id());
        assert_eq!(screen.id().parse::<Screen>().unwrap(), screen);
    }
    for &kind in RowKind::ALL {
        assert_eq!(
            serde_json::from_value::<RowKind>(serde_json::json!(kind.id())).unwrap(),
            kind
        );
    }
    assert!("no-such-tab".parse::<Tab>().is_err());
    let row = serde_json::to_value(autounattend::row("paint").unwrap()).unwrap();
    assert_eq!(row["screen"], "remove");
    assert_eq!(row["tab"], "apps");
    assert_eq!(row["kind"], "remove");
}

#[test]
fn counts_match_choices() {
    let mut draft = Draft::default();
    draft.set("paint", REMOVE);
    draft.set("dark-mode", ON);
    // None of this will be applied: origin without effect, unknown position, unknown row
    let row = autounattend::row("clipchamp-video-editor").unwrap();
    draft.choose(row, row.origin_position());
    assert_eq!(draft.counts().total(), 2);
    assert_eq!(draft.counts().get(Screen::Remove), 1);
    let config = Config::try_from(&draft).unwrap();
    assert_eq!(config.choices().count(), draft.counts().total());
}

#[test]
fn problem_kinds() {
    let mut draft = Draft::default();
    draft.install.computer_name = "nom trop long pour un PC".into();
    draft.set("row.with.dots", ON);
    draft.set("paint", "no-such-position");
    draft.set("XblGameSave", autounattend::position::AUTOMATIC);
    draft.set("everything-used-by-xbox", REMOVE);
    let problems = Config::try_from(&draft).unwrap_err();
    let kinds: Vec<_> = problems.as_slice().iter().map(|problem| problem.kind()).collect();
    assert!(kinds.contains(&ProblemKind::InvalidValue));
    assert!(kinds.contains(&ProblemKind::UnknownRow));

    let position = problems
        .iter()
        .find(|problem| problem.kind() == ProblemKind::UnknownPosition)
        .unwrap();
    assert_eq!(position.row().unwrap().id, "paint");

    let conflict = problems
        .iter()
        .find_map(|problem| match problem.kind() {
            ProblemKind::Conflict { with } => Some((problem.row().unwrap().id, with.id)),
            _ => None,
        })
        .expect("the two Xbox rows conflict");
    let mut pair = [conflict.0, conflict.1];
    pair.sort_unstable();
    assert_eq!(pair, ["XblGameSave", "everything-used-by-xbox"]);

    // A single error, which goes through "?" and crosses threads
    fn portable<T: std::error::Error + Send + Sync + 'static>(_: &T) {}
    portable(&problems);
    portable(&problems.as_slice()[0]);
}

#[test]
fn config_accessors() {
    let draft: Draft = serde_json::from_str(
        r#"{
            "install": {
                "arch": "X64",
                "language": "fr-FR",
                "computer_name": "PC-SALON",
                "license": { "edition": "pro" },
                "accounts": [{ "name": "Hélène", "admin": true }],
                "disk": { "wipe": { "number": 1 } }
            },
            "bypass": { "tpm": true, "secure_boot": true },
            "programs": ["Mozilla.Firefox", "mozilla.firefox"]
        }"#,
    )
    .unwrap();
    let config = Config::try_from(&draft).unwrap();
    assert_eq!(config.arch(), Arch::Amd64);
    assert_eq!(config.language().unwrap().as_str(), "fr-FR");
    assert_eq!(config.computer_name().unwrap().as_str(), "PC-SALON");
    assert!(config.keyboard().is_none() && config.time_zone().is_none());
    assert_eq!(
        config.product_key().unwrap().as_str(),
        autounattend::edition("pro").unwrap().generic_key
    );
    assert_eq!(
        config.accounts().map(AccountName::as_str).collect::<Vec<_>>(),
        ["Hélène"]
    );
    assert_eq!(
        config.disk(),
        Disk::Wipe {
            number: 1,
            firmware: Firmware::Uefi
        }
    );
    assert!(config.bypass().secure_boot && !config.bypass().ram);
    assert_eq!(config.programs().len(), 1);
    assert!(!config.compact_os());
    assert!(generate(&config).is_ascii());
}

#[test]
fn cross_checks() {
    let kinds = |draft: &Draft| -> Vec<ProblemKind> {
        match Config::try_from(draft) {
            Ok(_) => Vec::new(),
            Err(problems) => problems.iter().map(|problem| problem.kind()).collect(),
        }
    };
    let script = |name: &str| autounattend::ScriptDraft {
        name: name.into(),
        content: "echo ok".into(),
        ..Default::default()
    };

    // A Windows device name: no file is written under this name
    let mut draft = Draft::default();
    draft.scripts.push(script("CON"));
    assert_eq!(kinds(&draft), [ProblemKind::InvalidValue]);
    draft.scripts[0] = script("bienvenue");
    assert!(kinds(&draft).is_empty());

    // The first-logon script would not run in a standard account's session
    draft.install.accounts.push(AccountDraft {
        name: "Camille".into(),
        admin: true,
        ..Default::default()
    });
    draft.install.accounts.push(AccountDraft {
        name: "Zoé".into(),
        autologon: true,
        ..Default::default()
    });
    assert_eq!(kinds(&draft), [ProblemKind::AutologonNotAdministrator]);
    draft.scripts.clear();
    assert!(
        kinds(&draft).is_empty(),
        "with nothing to run, a standard account's session can open on its own"
    );

    // An account cannot carry the name of the PC
    draft.install.computer_name = "CAMILLE".into();
    assert_eq!(kinds(&draft), [ProblemKind::InvalidValue]);
}

#[test]
fn unknown_json_fields() {
    assert!(serde_json::from_str::<Draft>(r#"{ "unknown": 1 }"#).is_err());
    let unknown_in_disk = r#"{ "install": { "disk": { "wipe": { "number": 0, "unknown": 1 } } } }"#;
    assert!(serde_json::from_str::<Draft>(unknown_in_disk).is_err());
    assert!(serde_json::from_str::<Draft>(r#"{ "install": { "arch": "mips" } }"#).is_err());
}

#[test]
fn debug_hides_password() {
    let account = AccountDraft {
        name: "Camille".into(),
        password: "motdepasse-tres-secret".into(),
        admin: true,
        ..Default::default()
    };
    let mut draft = Draft::default();
    draft.install.accounts.push(account);
    assert!(!format!("{draft:?}").contains("secret"));
    assert!(!format!("{:?}", Config::try_from(&draft).unwrap()).contains("secret"));
}

#[test]
fn account_name_xml_chars() {
    for name in ["a\u{FFFE}b", "a\u{FFFF}b", "a\u{0}b", "a\u{1B}b"] {
        assert!(name.parse::<AccountName>().is_err(), "{name:?}");
    }
    assert!("Hélène".parse::<AccountName>().is_ok());
}

#[test]
fn effect_sources() {
    for row in catalogue() {
        let least_official = row
            .positions
            .iter()
            .flat_map(|position| position.effects)
            .map(|effect| effect.source())
            .max();
        if let Some(source) = least_official {
            // A row marked as official policy can hold through a value stored elsewhere
            assert!(
                row.source == source || (row.source == Source::Policy && source == Source::Preference),
                "{}",
                row.id
            );
        }
    }
}
