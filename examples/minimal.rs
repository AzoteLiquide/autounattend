//! The shortest path: a few choices, one check, one file.
//!
//! `cargo run --example minimal`

use autounattend::{Config, Draft, generate, position};

fn main() -> Result<(), autounattend::Problems> {
    let mut draft = Draft::default();
    draft.install.language = "en-US".into();
    draft.install.computer_name = "LIVING-ROOM".into();
    draft.bypass.tpm = true;
    draft.set("file-extensions", position::ON);

    // the only place an error can come from
    let config = Config::try_from(&draft)?;

    print!("{}", generate(&config));
    Ok(())
}
