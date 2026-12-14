//! Checked choices, turned into the answer file.

use crate::config::Config;
use crate::install;
use crate::manifest::{Manifest, RUNNER, SCRIPT_DIRECTORY};
use crate::unattend::{EmbeddedFile, MAX_FIRST_LOGON, MAX_RUN_SYNCHRONOUS, Unattend, command_line};

command_line!(
    /// Reads back the answer file, which Windows keeps under this name, and writes the
    /// embedded files. The command is fixed: nothing the user types goes into it.
    EXTRACT,
    max = MAX_RUN_SYNCHRONOUS,
    concat!(
        r#"powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$x=[xml]::new();"#,
        r#"$x.Load('C:\Windows\Panther\unattend.xml');foreach($f in $x.unattend.Autounattend.File)"#,
        r#"{$null=mkdir (Split-Path $f.path) -Force;[IO.File]::WriteAllText($f.path,$f.InnerText)}""#
    )
);
command_line!(
    /// Hidden window: a click in a visible console window pauses the script.
    RUN_AS_SYSTEM,
    max = MAX_RUN_SYNCHRONOUS,
    r"powershell.exe -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File C:\Windows\Setup\Scripts\Autounattend.ps1 -Phase System"
);
command_line!(
    /// Sets the per-user values again in the session being opened: Windows rewrites some of them
    /// when it creates the account. The script registers this same command for every account created later.
    RUN_FOR_USER,
    max = MAX_FIRST_LOGON,
    r"powershell.exe -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File C:\Windows\Setup\Scripts\Autounattend.ps1 -Phase User"
);
command_line!(
    /// Visible window, on purpose: the user sees the programs being installed.
    RUN_AT_FIRST_LOGON,
    max = MAX_FIRST_LOGON,
    r"powershell.exe -NoProfile -ExecutionPolicy Bypass -File C:\Windows\Setup\Scripts\Autounattend.ps1 -Phase FirstLogon"
);

/// Builds the answer file: the text to save under the name `autounattend.xml`, at the root of
/// the installation USB key.
///
/// This function cannot fail: everything was checked when building the [`Config`].
///
/// ```
/// use autounattend::{Config, Draft, generate};
///
/// let draft = Draft::default();
/// let xml = generate(&Config::try_from(&draft)?);
/// assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>"));
/// # Ok::<(), autounattend::Problems>(())
/// ```
#[must_use]
pub fn generate(config: &Config) -> String {
    let mut file = Unattend::new(config.arch);
    install::apply(config, &mut file);

    let manifest = Manifest::new(config);
    if !manifest.is_empty() {
        file.embedded.files = vec![
            EmbeddedFile {
                path: format!(r"{SCRIPT_DIRECTORY}\Autounattend.ps1"),
                content: RUNNER.to_owned(),
            },
            EmbeddedFile {
                path: format!(r"{SCRIPT_DIRECTORY}\Autounattend.json"),
                content: manifest.to_json(),
            },
        ];
        let commands = &mut file.specialize.deployment.run_synchronous;
        commands.push(EXTRACT, "Extract the embedded files");
        if manifest.runs_as_system() {
            commands.push(RUN_AS_SYSTEM, "Apply the settings");
        }
        if manifest.sets_user_registry() {
            file.oobe_system
                .shell_setup
                .first_logon_commands
                .push(RUN_FOR_USER, "Reapply the per-user settings in this session");
        }
        if manifest.runs_at_first_logon() {
            file.oobe_system.shell_setup.first_logon_commands.push(
                RUN_AT_FIRST_LOGON,
                "Check the settings, install the programs and run the scripts",
            );
        }
    }
    file.to_xml()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unattend::EMBEDDED_ELEMENT;

    #[test]
    fn commands_use_script_path() {
        assert!(EXTRACT.contains(&format!(".unattend.{EMBEDDED_ELEMENT}.File")));
        for command in [RUN_AS_SYSTEM, RUN_FOR_USER, RUN_AT_FIRST_LOGON] {
            assert!(command.contains(&format!(r"{SCRIPT_DIRECTORY}\Autounattend.ps1")));
        }
    }
}
