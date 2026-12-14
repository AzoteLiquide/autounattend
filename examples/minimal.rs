use autounattend::{Config, Draft, generate, position};

fn main() -> Result<(), autounattend::Problems> {
    let mut draft = Draft::default();
    draft.install.language = "en-US".into();
    draft.install.computer_name = "LIVING-ROOM".into();
    draft.bypass.tpm = true;
    draft.set("file-extensions", position::ON);

    let config = Config::try_from(&draft)?;

    print!("{}", generate(&config));
    Ok(())
}
