//! The state list embedded in the XML.

use serde::Serialize;

use crate::config::{Accounts, Config, Script};
use crate::draft::{Moment, ScriptKind};
use crate::effect::{Effect, Hive, RegValue, machine};
use crate::text::Lang;

pub(crate) const RUNNER: &str = include_str!("runner.ps1");

pub(crate) const SCRIPT_DIRECTORY: &str = r"C:\Windows\Setup\Scripts";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Manifest {
    /// The rows to apply as the system account.
    rows: Vec<ManifestRow>,
    /// The scripts to run as the system account.
    system_scripts: Vec<ManifestScript>,
    /// The programs to install with winget at first logon.
    programs: Vec<String>,
    /// The scripts to run at first logon.
    first_logon_scripts: Vec<ManifestScript>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct ManifestRow {
    id: &'static str,
    label: &'static str,
    effects: Vec<Effect>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct ManifestScript {
    name: String,
    kind: ScriptKind,
    content: String,
}

impl From<&Script> for ManifestScript {
    fn from(script: &Script) -> Self {
        Self {
            name: script.name.clone(),
            kind: script.kind,
            content: script.content.clone(),
        }
    }
}

impl Manifest {
    pub(crate) fn new(config: &Config) -> Self {
        let mut rows = Vec::new();
        if config.accounts != Accounts::Microsoft {
            // BypassNRO: ignored by recent Windows 11 builds, still read by older ones
            rows.push(ManifestRow {
                id: "install.local-account",
                label: "Microsoft account not required",
                effects: vec![machine(
                    r"SOFTWARE\Microsoft\Windows\CurrentVersion\OOBE",
                    "BypassNRO",
                    RegValue::Dword(1),
                )],
            });
        }
        rows.extend(config.steps.iter().map(|step| ManifestRow {
            id: step.row.id,
            label: step.row.label.get(Lang::En),
            effects: step.position.effects.to_vec(),
        }));
        let scripts = |moment| {
            config
                .scripts
                .iter()
                .filter(|script| script.moment == moment)
                .map(ManifestScript::from)
                .collect()
        };
        Self {
            rows,
            system_scripts: scripts(Moment::System),
            programs: config
                .programs
                .iter()
                .map(|program| program.as_str().to_owned())
                .collect(),
            first_logon_scripts: scripts(Moment::FirstLogon),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        !self.runs_as_system() && !self.runs_at_first_logon()
    }

    pub(crate) fn runs_as_system(&self) -> bool {
        !self.rows.is_empty() || !self.system_scripts.is_empty()
    }

    pub(crate) fn runs_at_first_logon(&self) -> bool {
        !self.programs.is_empty() || !self.first_logon_scripts.is_empty() || self.checked_after_restart()
    }

    /// Features, components and apps: Windows settles them at the restart that follows the
    /// system phase and may undo them there, so the script reads their state again at first logon.
    fn checked_after_restart(&self) -> bool {
        self.rows.iter().flat_map(|row| &row.effects).any(|effect| {
            matches!(
                effect,
                Effect::Feature { .. } | Effect::Capability { .. } | Effect::Appx { .. }
            )
        })
    }

    pub(crate) fn sets_user_registry(&self) -> bool {
        self.rows
            .iter()
            .flat_map(|row| &row.effects)
            .any(|effect| matches!(effect, Effect::Reg { hive: Hive::User, .. }))
    }

    pub(crate) fn to_json(&self) -> String {
        let json = serde_json::to_string_pretty(self).expect("the state list always serializes to JSON");
        let mut ascii = String::with_capacity(json.len());
        let mut units = [0u16; 2];
        for character in json.chars() {
            if character.is_ascii() {
                ascii.push(character);
            } else {
                for unit in character.encode_utf16(&mut units) {
                    ascii.push_str(&format!("\\u{unit:04x}"));
                }
            }
        }
        ascii
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Draft;

    #[test]
    fn runner_is_ascii() {
        // Windows PowerShell 5.1 reads a script without an encoding mark as ANSI
        assert!(RUNNER.is_ascii());
        assert!(!RUNNER.contains('\r'), "the script must keep LF line endings");
    }

    #[test]
    fn runner_no_psscriptroot() {
        // empty in the default values of param() under PS 5.1
        assert!(!RUNNER.contains("$PSScriptRoot"));
        assert!(RUNNER.contains("$MyInvocation.MyCommand.Path"));
    }

    #[test]
    fn runner_handles_all_kinds() {
        let handled = |word: &str| RUNNER.contains(&format!("'{word}' {{"));
        for kind in ["reg", "service", "task", "appx", "capability", "feature", "run"] {
            assert!(handled(kind), "the script does not handle the state {kind}");
        }
        for value in ["absent", "dword", "sz", "binary"] {
            assert!(handled(value), "the script does not handle the value {value}");
        }
        for phase in ["System", "User", "FirstLogon"] {
            assert!(
                RUNNER.contains(&format!("'{phase}'")),
                "the script does not know the phase {phase}"
            );
        }
        for field in [
            "$list.rows",
            "$list.systemScripts",
            "$list.programs",
            "$list.firstLogonScripts",
        ] {
            assert!(RUNNER.contains(field), "the script does not read {field}");
        }
    }

    #[test]
    fn checked_after_restart() {
        // the script and the library must agree on what is read again at first logon
        assert!(RUNNER.contains("@('feature', 'capability', 'appx') -contains $_.kind"));
        let first_logon = |id: &str, position: &str| {
            let mut draft = Draft::default();
            draft.set(id, position);
            Manifest::new(&Config::try_from(&draft).unwrap()).runs_at_first_logon()
        };
        assert!(first_logon("directplay", crate::position::ADD));
        assert!(first_logon("powershell-ise", crate::position::REMOVE));
        assert!(first_logon("clipchamp-video-editor", crate::position::REMOVE));
        assert!(!first_logon("file-extensions", crate::position::ON));
    }

    #[test]
    fn catalogue_kinds_known() {
        let known = ["reg", "service", "task", "appx", "capability", "feature", "run"];
        for row in crate::catalogue() {
            for effect in row.positions.iter().flat_map(|position| position.effects) {
                let json = serde_json::to_value(effect).unwrap();
                let kind = json["kind"].as_str().unwrap();
                assert!(known.contains(&kind), "{}: state {kind} unknown to the script", row.id);
            }
        }
    }

    #[test]
    fn manifest_ascii_roundtrip() {
        let mut draft = Draft::default();
        draft.set("clipchamp-video-editor", crate::position::REMOVE);
        draft.scripts.push(crate::ScriptDraft {
            name: "accents".into(),
            content: "echo é ' \"\" 😀".into(),
            ..Default::default()
        });
        let manifest = Manifest::new(&Config::try_from(&draft).unwrap());
        let json = manifest.to_json();
        assert!(json.is_ascii());
        let read: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(read["rows"][0]["label"], "Clipchamp (video editor)");
        let scripts = read["systemScripts"].as_array().unwrap().iter();
        let scripts = scripts.chain(read["firstLogonScripts"].as_array().unwrap());
        assert_eq!(scripts.last().unwrap()["content"], "echo é ' \"\" 😀");
    }

    #[test]
    fn user_registry_detection() {
        let mut draft = Draft::default();
        draft.set("clipchamp-video-editor", crate::position::REMOVE);
        assert!(!Manifest::new(&Config::try_from(&draft).unwrap()).sets_user_registry());
        draft.set("dark-mode", crate::position::ON);
        assert!(Manifest::new(&Config::try_from(&draft).unwrap()).sets_user_registry());
    }

    #[test]
    fn empty_manifest() {
        let config = Config::try_from(&Draft::default()).unwrap();
        assert!(Manifest::new(&config).is_empty());
    }

    #[test]
    fn bypass_nro_row() {
        let mut draft = Draft::default();
        draft.bypass.microsoft_account = true;
        let manifest = Manifest::new(&Config::try_from(&draft).unwrap());
        assert!(manifest.runs_as_system());
        assert!(manifest.to_json().contains("BypassNRO"));
    }
}
