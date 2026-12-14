//! The raw choices, as a person or an interface gives them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use std::fmt;

use crate::catalogue::{self, Position, Row, Screen};
use crate::types::Arch;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Draft {
    pub install: InstallDraft,
    pub bypass: Bypass,
    pub choices: BTreeMap<String, String>,
    pub programs: Vec<String>,
    pub scripts: Vec<ScriptDraft>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct InstallDraft {
    pub arch: Arch,
    pub language: String,
    pub keyboard: String,
    pub time_zone: String,
    pub computer_name: String,
    pub license: LicenseDraft,
    pub accounts: Vec<AccountDraft>,
    pub disk: Disk,
    pub compact_os: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum LicenseDraft {
    #[default]
    Ask,
    Edition(String),
    Key(String),
}

#[derive(Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AccountDraft {
    pub name: String,
    pub password: String,
    pub admin: bool,
    pub autologon: bool,
}

impl fmt::Debug for AccountDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let password = if self.password.is_empty() { "" } else { "..." };
        f.debug_struct("AccountDraft")
            .field("name", &self.name)
            .field("password", &password)
            .field("admin", &self.admin)
            .field("autologon", &self.autologon)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum Disk {
    #[default]
    Ask,
    Wipe {
        number: u32,
        #[serde(default)]
        firmware: Firmware,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Firmware {
    #[default]
    Uefi,
    Bios,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Bypass {
    pub tpm: bool,
    pub secure_boot: bool,
    pub ram: bool,
    pub cpu: bool,
    pub storage: bool,
    pub microsoft_account: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ScriptDraft {
    pub name: String,
    pub moment: Moment,
    pub kind: ScriptKind,
    pub content: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Moment {
    System,
    #[default]
    FirstLogon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ScriptKind {
    #[default]
    Ps1,
    Cmd,
    Reg,
}

impl ScriptKind {
    pub fn extension(self) -> &'static str {
        match self {
            ScriptKind::Ps1 => "ps1",
            ScriptKind::Cmd => "cmd",
            ScriptKind::Reg => "reg",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[non_exhaustive]
pub struct Counts {
    pub remove: usize,
    pub add: usize,
    pub customize: usize,
    pub tune: usize,
}

impl Counts {
    #[must_use]
    pub fn total(&self) -> usize {
        self.remove + self.add + self.customize + self.tune
    }

    #[must_use]
    pub fn get(&self, screen: Screen) -> usize {
        match screen {
            Screen::Remove => self.remove,
            Screen::Add => self.add,
            Screen::Customize => self.customize,
            Screen::Tune => self.tune,
        }
    }
}

impl Draft {
    pub fn set(&mut self, row: &str, position: &str) {
        self.choices.insert(row.to_owned(), position.to_owned());
    }

    pub fn choose(&mut self, row: &Row, position: &Position) {
        self.set(row.id, position.id);
    }

    pub fn reset(&mut self, row: &str) {
        self.choices.remove(row);
    }

    #[must_use]
    pub fn position<'a>(&'a self, row: &'a Row) -> &'a str {
        self.choices.get(row.id).map_or(row.origin, String::as_str)
    }

    #[must_use]
    pub fn counts(&self) -> Counts {
        let mut counts = Counts::default();
        for (id, position) in &self.choices {
            let Some(row) = catalogue::row(id) else { continue };
            let applies = row
                .position(position)
                .is_some_and(|position| !position.effects.is_empty());
            if !applies {
                continue;
            }
            match row.screen {
                Screen::Remove => counts.remove += 1,
                Screen::Add => counts.add += 1,
                Screen::Customize => counts.customize += 1,
                Screen::Tune => counts.tune += 1,
            }
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_draft_json_roundtrip() {
        let draft = Draft::default();
        let json = serde_json::to_string_pretty(&draft).unwrap();
        assert_eq!(serde_json::from_str::<Draft>(&json).unwrap(), draft);
    }

    #[test]
    fn disk_and_license_keys() {
        let draft: Draft = serde_json::from_str(
            r#"{ "install": { "disk": { "wipe": { "number": 1, "firmware": "bios" } }, "license": { "edition": "pro" } } }"#,
        )
        .unwrap();
        assert_eq!(
            draft.install.disk,
            Disk::Wipe {
                number: 1,
                firmware: Firmware::Bios
            }
        );
        assert_eq!(draft.install.license, LicenseDraft::Edition("pro".into()));
    }

    #[test]
    fn unknown_keys() {
        assert!(serde_json::from_str::<Draft>(r#"{ "instalation": {} }"#).is_err());
    }
}
