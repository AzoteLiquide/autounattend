//! The produced file, end to end.

use std::path::{Path, PathBuf};
use std::process::Command;

use autounattend::{Config, Draft, generate};

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name)
}

fn complete() -> Draft {
    let text = std::fs::read_to_string(data("full.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn xml_of(draft: &Draft) -> String {
    generate(&Config::try_from(draft).expect("the test choices are valid"))
}

/// Gives a text from the XML its original characters back.
fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// The files embedded in an answer file: path on the PC, then content.
fn embedded_files(xml: &str) -> Vec<(String, String)> {
    let mut files = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<File path=\"") {
        let after = &rest[start + "<File path=\"".len()..];
        let (path, after) = after.split_once("\">").unwrap();
        let (content, after) = after.split_once("</File>").unwrap();
        files.push((unescape(path), unescape(content)));
        rest = after;
    }
    files
}

#[test]
fn reference_file() {
    let xml = xml_of(&complete());
    let reference = data("full.xml");
    // To regenerate the reference file after an intended change: MAJ_REFERENCE=1 cargo test
    if std::env::var_os("MAJ_REFERENCE").is_some() {
        std::fs::write(&reference, &xml).unwrap();
    }
    let expected =
        std::fs::read_to_string(&reference).expect("tests/data/full.xml is missing: MAJ_REFERENCE=1 cargo test");
    assert!(
        xml == expected,
        "the produced file changed; if it should change: MAJ_REFERENCE=1 cargo test"
    );
}

#[test]
fn empty_draft() {
    let xml = xml_of(&Draft::default());
    assert_eq!(xml.lines().count(), 2, "{xml}");
    assert!(xml.ends_with("/>\n"));
}

#[test]
fn deterministic() {
    assert_eq!(xml_of(&complete()), xml_of(&complete()));
}

#[test]
fn embedded_files_roundtrip() {
    let files = embedded_files(&xml_of(&complete()));
    let paths: Vec<_> = files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        paths,
        [
            r"C:\Windows\Setup\Scripts\Autounattend.ps1",
            r"C:\Windows\Setup\Scripts\Autounattend.json"
        ]
    );

    assert_eq!(files[0].1, include_str!("../src/runner.ps1"));

    let list: serde_json::Value = serde_json::from_str(&files[1].1).unwrap();
    let ids: Vec<_> = list["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids.first(), Some(&"install.local-account"));
    assert!(ids.contains(&"paint") && ids.contains(&"WSearch") && ids.contains(&"Spooler"));
    assert_eq!(list["programs"], serde_json::json!(["Mozilla.Firefox", "7zip.7zip"]));
    assert_eq!(
        list["firstLogonScripts"][0]["content"],
        "Write-Host 'Installé < & > avec succès'\n"
    );
    assert_eq!(list["systemScripts"][0]["kind"], "reg");
}

#[test]
fn no_clear_password() {
    let xml = xml_of(&complete());
    assert!(!xml.contains("secret"));
    assert!(!xml.contains("<PlainText>true</PlainText>"));
}

#[test]
fn command_lengths() {
    let xml = xml_of(&complete());
    let between = |line: &str, tag: &str| {
        let open = format!("<{tag}>");
        line.trim()
            .strip_prefix(&open)
            .and_then(|rest| rest.strip_suffix(&format!("</{tag}>")))
            .map(str::to_owned)
    };
    let mut seen = 0;
    for line in xml.lines() {
        if let Some(path) = between(line, "Path") {
            // XML-escaped characters count as one once read back
            let length = path
                .replace("&quot;", "\"")
                .replace("&amp;", "&")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .len();
            assert!(length <= 259, "command of {length} characters: {path}");
            seen += 1;
        }
        if let Some(command) = between(line, "CommandLine") {
            assert!(command.len() <= 1024);
            seen += 1;
        }
    }
    assert_eq!(
        seen, 9,
        "5 requirement bypasses, extraction, settings, replay in the session, first session"
    );
}

#[test]
fn ascii_output() {
    // The Windows installation replaces with "?" any non-ASCII character in its copy of the file
    let mut draft = Draft::default();
    draft.install.accounts.push(autounattend::AccountDraft {
        name: "Hélène".into(),
        admin: true,
        ..Default::default()
    });
    draft.set("dark-mode", autounattend::position::ON);
    let xml = xml_of(&draft);
    assert!(xml.is_ascii());
    assert!(xml.contains("<Name>H&#xE9;l&#xE8;ne</Name>"), "{xml}");
    let Ok(read) = Command::new("xmllint")
        .args([
            "--xpath",
            "string(//*[local-name()='LocalAccount']/*[local-name()='Name'])",
            "-",
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
    else {
        eprintln!("xmllint missing: read-back not done");
        return;
    };
    use std::io::Write;
    read.stdin.as_ref().unwrap().write_all(xml.as_bytes()).unwrap();
    let output = read.wait_with_output().unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "Hélène");
}

#[test]
fn xsd_envelope() {
    let Ok(version) = Command::new("xmllint").arg("--version").output() else {
        eprintln!("xmllint is missing: envelope not checked");
        return;
    };
    assert!(version.status.success());
    let directory = std::env::temp_dir().join(format!("autounattend-enveloppe-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    for (name, draft) in [("vide.xml", Draft::default()), ("full.xml", complete())] {
        let file = directory.join(name);
        std::fs::write(&file, xml_of(&draft)).unwrap();
        let output = Command::new("xmllint")
            .arg("--noout")
            .arg("--schema")
            .arg(data("envelope.xsd"))
            .arg(&file)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{name} : {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn whole_catalogue() {
    // all the rows at once; the ones that contradict each other are removed
    let mut draft = Draft::default();
    draft.install.license = autounattend::LicenseDraft::Edition("pro".into());
    for row in autounattend::catalogue() {
        if let Some(position) = row
            .positions
            .iter()
            .find(|position| position.id != row.origin && !position.effects.is_empty())
        {
            draft.choose(row, position);
        }
    }
    let mut set_aside = Vec::new();
    let config = loop {
        match Config::try_from(&draft) {
            Ok(config) => break config,
            Err(problems) => {
                let before = set_aside.len();
                for problem in &problems {
                    let row = problem.row().expect("only rows contradict each other");
                    draft.reset(row.id);
                    set_aside.push(row.id);
                }
                assert!(set_aside.len() > before, "{problems}");
            }
        }
    };
    assert!(set_aside.len() < 10, "rows set aside: {set_aside:?}");
    assert_eq!(config.choices().count(), draft.counts().total());
    assert!(config.choices().count() > 190, "only {} rows", config.choices().count());

    let xml = generate(&config);
    assert!(xml.is_ascii());
    assert!(xml.contains("-Phase System") && xml.contains("-Phase User"));
    assert!(xml.contains("<Key>VK7JG-NPHTM-C97JM-9MPGT-3V66T</Key>"));
    assert!(xml.contains("<ProtectYourPC>3</ProtectYourPC>"));
}
