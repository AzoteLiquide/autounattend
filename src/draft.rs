//! The raw choices, as a person or an interface gives them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use std::fmt;

use crate::catalogue::{self, Position, Row, Screen};
use crate::types::Arch;

/// The choices for one installation.
///
/// ```
/// use autounattend::Draft;
///
/// let draft: Draft = serde_json::from_str(r#"{
///     "install": { "language": "fr-FR", "computer_name": "PC-SALON" },
///     "choices": { "file-extensions": "on" }
/// }"#).unwrap();
/// assert_eq!(draft.install.computer_name, "PC-SALON");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Draft {
    /// What the Windows installation usually asks for.
    pub install: InstallDraft,
    /// The Windows 11 requirements to skip checking.
    pub bypass: Bypass,
    /// The rows that were set: row id, then position.
    pub choices: BTreeMap<String, String>,
    /// The programs to install with winget at the first logon.
    pub programs: Vec<String>,
    /// The scripts to run during the installation.
    pub scripts: Vec<ScriptDraft>,
}

/// What the Windows installation usually asks for.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct InstallDraft {
    /// The PC's architecture.
    pub arch: Arch,
    /// The language of the Windows ISO, such as `fr-FR`. Empty: the installation asks for it.
    pub language: String,
    /// The keyboard, such as `040c:0000040c`. Empty: the one of the language.
    pub keyboard: String,
    /// The time zone, such as `Romance Standard Time`. Empty: the one of the language.
    pub time_zone: String,
    /// The PC name. Empty: Windows makes one up.
    pub computer_name: String,
    /// The edition or the product key.
    pub license: LicenseDraft,
    /// The local accounts to create. Empty: Windows asks for a Microsoft account, or a local
    /// account if [`Bypass::microsoft_account`] is true.
    pub accounts: Vec<AccountDraft>,
    /// The disk to install Windows on.
    pub disk: Disk,
    /// Windows compressed on the disk: less space, a bit less speed.
    pub compact_os: bool,
}

/// The Windows edition to install.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum LicenseDraft {
    /// The installation asks for the key or the edition, or takes the PC's license.
    #[default]
    Ask,
    /// An edition from [`editions`](crate::editions), installed with its generic key.
    Edition(String),
    /// Your product key.
    Key(String),
}

/// A local account to create.
#[derive(Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AccountDraft {
    /// The account name.
    pub name: String,
    /// Its password; empty for none.
    pub password: String,
    /// True for an administrator. At least one is required.
    pub admin: bool,
    /// Logged on automatically at the first boot. Only one account can be, and it must be an
    /// administrator if there are first-logon programs or scripts.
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

/// The disk to install Windows on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum Disk {
    /// Choose it during the installation.
    #[default]
    Ask,
    /// Wipe a whole disk, without asking anything, and install Windows on it.
    Wipe {
        /// The disk number, as the installer gives it.
        number: u32,
        /// How the PC boots; UEFI if nothing is said.
        #[serde(default)]
        firmware: Firmware,
    },
}

/// How the PC boots, which sets the disk layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Firmware {
    /// Recent PC: UEFI, GPT disk.
    #[default]
    Uefi,
    /// Old PC: BIOS, MBR disk.
    Bios,
}

/// The Windows 11 requirements that the installation does not check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Bypass {
    /// The TPM 2.0 security chip.
    pub tpm: bool,
    /// Secure boot.
    pub secure_boot: bool,
    /// The 4 GB of memory.
    pub ram: bool,
    /// The list of accepted processors.
    pub cpu: bool,
    /// The 64 GB of disk.
    pub storage: bool,
    /// The Microsoft account: Windows offers a local account instead.
    pub microsoft_account: bool,
}

/// A script to run during the installation.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ScriptDraft {
    /// The script name, without extension: letters, digits, dashes and underscores.
    pub name: String,
    /// When it runs.
    pub moment: Moment,
    /// Its language.
    pub kind: ScriptKind,
    /// Its text.
    pub content: String,
}

/// The moment when a script runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Moment {
    /// By the system account, before users are created.
    System,
    /// At the first logon. Windows only runs them for an administrator.
    #[default]
    FirstLogon,
}

/// The language of a script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum ScriptKind {
    /// PowerShell.
    #[default]
    Ps1,
    /// Batch file.
    Cmd,
    /// Registry file.
    Reg,
}

impl ScriptKind {
    /// The file extension.
    pub fn extension(self) -> &'static str {
        match self {
            ScriptKind::Ps1 => "ps1",
            ScriptKind::Cmd => "cmd",
            ScriptKind::Reg => "reg",
        }
    }
}

/// The number of rows that were set, per screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[non_exhaustive]
pub struct Counts {
    /// Remove screen.
    pub remove: usize,
    /// Add screen.
    pub add: usize,
    /// Customize screen.
    pub customize: usize,
    /// Tune screen.
    pub tune: usize,
}

impl Counts {
    /// The number of rows that were set, all screens together.
    #[must_use]
    pub fn total(&self) -> usize {
        self.remove + self.add + self.customize + self.tune
    }

    /// The number of rows that were set on this screen.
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
    /// Sets a row to a position, by their ids.
    ///
    /// Nothing is checked here: an unknown id is reported by
    /// [`Config::try_from`](crate::Config). With a catalogue row in hand, [`Draft::choose`]
    /// cannot get it wrong.
    ///
    /// ```
    /// use autounattend::{Draft, position};
    ///
    /// let mut draft = Draft::default();
    /// draft.set("paint", position::REMOVE);
    /// assert_eq!(draft.choices["paint"], "remove");
    /// ```
    pub fn set(&mut self, row: &str, position: &str) {
        self.choices.insert(row.to_owned(), position.to_owned());
    }

    /// Sets a catalogue row to one of its positions.
    ///
    /// ```
    /// use autounattend::{Draft, position};
    ///
    /// let row = autounattend::row("paint").unwrap();
    /// let mut draft = Draft::default();
    /// draft.choose(row, row.position(position::REMOVE).unwrap());
    /// assert_eq!(draft.position(row), position::REMOVE);
    /// ```
    pub fn choose(&mut self, row: &Row, position: &Position) {
        self.set(row.id, position.id);
    }

    /// Resets a row to its origin: it is no longer set.
    ///
    /// ```
    /// use autounattend::{Draft, position};
    ///
    /// let mut draft = Draft::default();
    /// draft.set("paint", position::REMOVE);
    /// draft.reset("paint");
    /// assert!(draft.choices.is_empty());
    /// ```
    pub fn reset(&mut self, row: &str) {
        self.choices.remove(row);
    }

    /// The position of a row: the one that was set, otherwise its origin.
    ///
    /// ```
    /// use autounattend::Draft;
    /// use autounattend::position::{OFF, ON};
    ///
    /// let row = autounattend::row("dark-mode").unwrap();
    /// let mut draft = Draft::default();
    /// assert_eq!(draft.position(row), OFF);
    /// draft.set(row.id, ON);
    /// assert_eq!(draft.position(row), ON);
    /// ```
    #[must_use]
    pub fn position<'a>(&'a self, row: &'a Row) -> &'a str {
        self.choices.get(row.id).map_or(row.origin, String::as_str)
    }

    /// The number of rows that will be applied, per screen: the same as
    /// [`Config::choices`](crate::Config::choices).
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
