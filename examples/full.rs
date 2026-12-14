//! What a program does with the library: read the catalogue, set some rows, show the problems,
//! then write the file.
//!
//! `cargo run --example full`

use autounattend::{
    AccountDraft, Config, Disk, Draft, Firmware, Lang, LicenseDraft, ProblemKind, Tab, catalogue, generate, position,
};

fn main() {
    let lang = Lang::En;

    // the catalogue has everything an interface needs to display
    let explorer: Vec<_> = catalogue().iter().filter(|row| row.tab == Tab::Explorer).collect();
    println!(
        "{} > {}: {} rows",
        Tab::Explorer.screen().label(lang),
        Tab::Explorer.label(lang),
        explorer.len()
    );
    for row in explorer.iter().take(3) {
        let positions: Vec<_> = row.positions.iter().map(|position| position.label.get(lang)).collect();
        println!(
            "  {} ({}), default \"{}\", {}",
            row.label.get(lang),
            positions.join(" / "),
            row.origin_position().label.get(lang),
            row.source.label(lang)
        );
    }

    let mut draft = Draft::default();
    draft.install.language = "en-US".into();
    draft.install.license = LicenseDraft::Edition("pro".into());
    draft.install.disk = Disk::Wipe {
        number: 0,
        firmware: Firmware::Uefi,
    };
    draft.install.accounts.push(AccountDraft {
        name: "Alex".into(),
        admin: true,
        autologon: true,
        ..Default::default()
    });
    for id in ["paint", "clipchamp-video-editor", "news"] {
        draft.set(id, position::REMOVE);
    }
    draft.set("dark-mode", position::ON);
    println!("\n{} rows set", draft.counts().total());

    // a typo and two rows that disagree: every problem comes out at once
    draft.install.computer_name = "my PC".into();
    draft.set("XblGameSave", position::AUTOMATIC);
    draft.set("everything-used-by-xbox", position::REMOVE);
    match Config::try_from(&draft) {
        Ok(_) => unreachable!("these choices hold two problems"),
        Err(problems) => {
            println!("\n{} problems:\n{problems}", problems.len());
            for problem in &problems {
                if let ProblemKind::Conflict { with } = problem.kind() {
                    let row = problem.row().expect("a conflict is about a row");
                    println!(
                        "-> \"{}\" and \"{}\" do not go together",
                        row.label.get(lang),
                        with.label.get(lang)
                    );
                }
            }
        }
    }

    draft.install.computer_name = "LIVING-ROOM".into();
    draft.reset("XblGameSave");
    let config = Config::try_from(&draft).expect("the choices are valid now");
    let xml = generate(&config);
    println!(
        "\nAnswer file: {} lines, {} rows applied",
        xml.lines().count(),
        config.choices().count()
    );
}
