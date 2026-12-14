//! Validated values.

use std::fmt;
use std::str::FromStr;

use base64::Engine as _;
use serde::{Deserialize, Serialize};

use crate::lists;
use crate::text::{Lang, Message};

/// Why a text is not an acceptable value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidValue {
    message: Message,
}

impl InvalidValue {
    pub(crate) fn new(en: impl Into<String>, fr: impl Into<String>) -> Self {
        Self {
            message: Message::new(en, fr),
        }
    }

    /// The reason, in this language.
    #[must_use]
    pub fn message(&self, lang: Lang) -> &str {
        self.message.get(lang)
    }

    pub(crate) fn into_message(self) -> Message {
        self.message
    }
}

impl fmt::Display for InvalidValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message.get(Lang::En))
    }
}

impl std::error::Error for InvalidValue {}

macro_rules! validated_text {
    ($(#[$meta:meta])* $name:ident, $check:path) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(String);

        impl $name {
            /// The validated text.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl FromStr for $name {
            type Err = InvalidValue;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                $check(text).map(Self)
            }
        }

        impl TryFrom<String> for $name {
            type Error = InvalidValue;

            fn try_from(text: String) -> Result<Self, Self::Error> {
                text.parse()
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> String {
                value.0
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

/// The processor architecture of the PC being installed.
///
/// ```
/// use autounattend::Arch;
/// assert_eq!("arm64".parse::<Arch>().unwrap(), Arch::Arm64);
/// assert_eq!(Arch::default().to_string(), "amd64");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Arch {
    /// Intel or AMD 64-bit processor: almost all PCs.
    #[default]
    Amd64,
    /// ARM 64-bit processor (Snapdragon).
    Arm64,
}

impl Arch {
    /// The name Microsoft gives this architecture.
    pub fn as_str(self) -> &'static str {
        match self {
            Arch::Amd64 => "amd64",
            Arch::Arm64 => "arm64",
        }
    }
}

impl fmt::Display for Arch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Arch {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

impl FromStr for Arch {
    type Err = InvalidValue;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.trim().to_ascii_lowercase().as_str() {
            "amd64" | "x64" => Ok(Arch::Amd64),
            "arm64" => Ok(Arch::Arm64),
            _ => Err(InvalidValue::new(
                format!("unknown architecture \"{text}\": amd64 or arm64"),
                format!("architecture inconnue \"{text}\" : amd64 ou arm64"),
            )),
        }
    }
}

validated_text!(
    /// The computer name on the network.
    ///
    /// From 1 to 15 characters: unaccented letters, digits and hyphens. Not only digits, and no
    /// hyphen at the start or end.
    ///
    /// ```
    /// use autounattend::ComputerName;
    /// assert!("PC-SALON".parse::<ComputerName>().is_ok());
    /// assert!("PC SALON".parse::<ComputerName>().is_err());
    /// assert!("1234".parse::<ComputerName>().is_err());
    /// ```
    ComputerName,
    check_computer_name
);

fn check_computer_name(text: &str) -> Result<String, InvalidValue> {
    let name = text.trim();
    if name.is_empty() {
        return Err(InvalidValue::new("the computer name is empty", "le nom du PC est vide"));
    }
    if name.chars().count() > 15 {
        return Err(InvalidValue::new(
            format!("the computer name \"{name}\" is longer than 15 characters"),
            format!("le nom du PC \"{name}\" dépasse 15 caractères"),
        ));
    }
    if let Some(bad) = name.chars().find(|c| !(c.is_ascii_alphanumeric() || *c == '-')) {
        let (en, fr) = if bad.is_whitespace() {
            ("a space".to_owned(), "un espace".to_owned())
        } else {
            (format!("\"{bad}\""), format!("\"{bad}\""))
        };
        return Err(InvalidValue::new(
            format!("the computer name \"{name}\" contains {en}: only ASCII letters, digits and hyphens are allowed"),
            format!(
                "le nom du PC \"{name}\" contient {fr} : seuls les lettres sans accent, les chiffres et le tiret sont permis"
            ),
        ));
    }
    if name.starts_with('-') || name.ends_with('-') {
        return Err(InvalidValue::new(
            format!("the computer name \"{name}\" starts or ends with a hyphen"),
            format!("le nom du PC \"{name}\" commence ou finit par un tiret"),
        ));
    }
    if name.chars().all(|c| c.is_ascii_digit()) {
        return Err(InvalidValue::new(
            format!("the computer name \"{name}\" is made of digits only"),
            format!("le nom du PC \"{name}\" ne contient que des chiffres"),
        ));
    }
    Ok(name.to_owned())
}

validated_text!(
    /// The name of a local account.
    ///
    /// From 1 to 20 characters, without `" / \ [ ] : ; | = , + * ? < > @`, no trailing dot, and
    /// not a name Windows reserves (Administrator, Guest, CON...). Surrounding spaces are removed.
    ///
    /// ```
    /// use autounattend::AccountName;
    /// assert_eq!(" Camille ".parse::<AccountName>().unwrap().as_str(), "Camille");
    /// assert!("Administrateur".parse::<AccountName>().is_err());
    /// assert!("a/b".parse::<AccountName>().is_err());
    /// ```
    AccountName,
    check_account_name
);

const ACCOUNT_FORBIDDEN: &[char] = &[
    '"', '/', '\\', '[', ']', ':', ';', '|', '=', ',', '+', '*', '?', '<', '>', '@',
];

pub(crate) const DEVICE_NAMES: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2",
    "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

const ACCOUNT_RESERVED: &[&str] = &[
    "administrator",
    "administrateur",
    "guest",
    "invité",
    "invite",
    "defaultaccount",
    "defaultuser0",
    "wdagutilityaccount",
    "system",
    "système",
    "network service",
    "local service",
    "none",
    "public",
    "default",
    "default user",
    "all users",
];

fn check_account_name(text: &str) -> Result<String, InvalidValue> {
    let name = text.trim();
    if name.is_empty() {
        return Err(InvalidValue::new(
            "the account name is empty",
            "le nom du compte est vide",
        ));
    }
    if name.chars().count() > 20 {
        return Err(InvalidValue::new(
            format!("the account name \"{name}\" is longer than 20 characters"),
            format!("le nom de compte \"{name}\" dépasse 20 caractères"),
        ));
    }
    // The last two may not appear in an XML file
    let unwritable = |c: &char| c.is_control() || matches!(c, '\u{FFFE}' | '\u{FFFF}');
    if let Some(bad) = name.chars().find(|c| ACCOUNT_FORBIDDEN.contains(c) || unwritable(c)) {
        return Err(InvalidValue::new(
            format!("the account name \"{name}\" contains \"{bad}\", which Windows rejects"),
            format!("le nom de compte \"{name}\" contient \"{bad}\", que Windows refuse"),
        ));
    }
    if name.ends_with('.') {
        return Err(InvalidValue::new(
            format!("the account name \"{name}\" ends with a dot"),
            format!("le nom de compte \"{name}\" finit par un point"),
        ));
    }
    let lower = name.to_lowercase();
    if ACCOUNT_RESERVED.contains(&lower.as_str()) || DEVICE_NAMES.contains(&lower.as_str()) {
        return Err(InvalidValue::new(
            format!("\"{name}\" is a name reserved by Windows"),
            format!("\"{name}\" est un nom que Windows se réserve"),
        ));
    }
    Ok(name.to_owned())
}

validated_text!(
    /// A Windows product key: five groups of five letters or digits.
    ///
    /// The case is normalized to uppercase.
    ///
    /// ```
    /// use autounattend::ProductKey;
    /// let key: ProductKey = "vk7jg-nphtm-c97jm-9mpgt-3v66t".parse().unwrap();
    /// assert_eq!(key.as_str(), "VK7JG-NPHTM-C97JM-9MPGT-3V66T");
    /// assert!("VK7JG-NPHTM".parse::<ProductKey>().is_err());
    /// ```
    ProductKey,
    check_product_key
);

fn check_product_key(text: &str) -> Result<String, InvalidValue> {
    let key = text.trim().to_ascii_uppercase();
    let groups: Vec<&str> = key.split('-').collect();
    let well_formed = groups.len() == 5
        && groups
            .iter()
            .all(|group| group.len() == 5 && group.chars().all(|c| c.is_ascii_alphanumeric()));
    if well_formed {
        Ok(key)
    } else {
        Err(InvalidValue::new(
            format!(
                "the product key \"{}\" is not of the form XXXXX-XXXXX-XXXXX-XXXXX-XXXXX",
                text.trim()
            ),
            format!(
                "la clé de produit \"{}\" n'a pas la forme XXXXX-XXXXX-XXXXX-XXXXX-XXXXX",
                text.trim()
            ),
        ))
    }
}

validated_text!(
    /// The Windows language, among those Windows 11 offers ([`languages`](crate::languages)).
    ///
    /// It must be the language of the ISO used for the installation.
    ///
    /// ```
    /// use autounattend::Language;
    /// assert_eq!("FR-fr".parse::<Language>().unwrap().as_str(), "fr-FR");
    /// assert!("xx-XX".parse::<Language>().is_err());
    /// ```
    Language,
    check_language
);

fn check_language(text: &str) -> Result<String, InvalidValue> {
    let wanted = text.trim();
    lists::languages()
        .iter()
        .find(|known| known.id.eq_ignore_ascii_case(wanted))
        .map(|known| known.id.to_owned())
        .ok_or_else(|| {
            InvalidValue::new(
                format!("\"{wanted}\" is not a Windows 11 language (example: en-US)"),
                format!("\"{wanted}\" n'est pas une langue de Windows 11 (exemple : fr-FR)"),
            )
        })
}

validated_text!(
    /// A keyboard layout, in the form Windows expects: `040c:0000040c`.
    ///
    /// Common layouts are in [`keyboards`](crate::keyboards); any other value of this form is
    /// accepted.
    ///
    /// ```
    /// use autounattend::Keyboard;
    /// assert_eq!("040C:0000040C".parse::<Keyboard>().unwrap().as_str(), "040c:0000040c");
    /// assert!("azerty".parse::<Keyboard>().is_err());
    /// ```
    Keyboard,
    check_keyboard
);

fn check_keyboard(text: &str) -> Result<String, InvalidValue> {
    let id = text.trim().to_ascii_lowercase();
    let well_formed = match id.split_once(':') {
        Some((language, layout)) => {
            language.len() == 4
                && layout.len() == 8
                && language.chars().all(|c| c.is_ascii_hexdigit())
                && layout.chars().all(|c| c.is_ascii_hexdigit())
        }
        None => false,
    };
    if well_formed {
        Ok(id)
    } else {
        Err(InvalidValue::new(
            format!("the keyboard \"{}\" is not of the form 0409:00000409", text.trim()),
            format!("le clavier \"{}\" n'a pas la forme 040c:0000040c", text.trim()),
        ))
    }
}

validated_text!(
    /// A time zone, by its Windows identifier ([`time_zones`](crate::time_zones)).
    ///
    /// ```
    /// use autounattend::TimeZone;
    /// assert!("Romance Standard Time".parse::<TimeZone>().is_ok());
    /// assert!("Europe/Paris".parse::<TimeZone>().is_err());
    /// ```
    TimeZone,
    check_time_zone
);

fn check_time_zone(text: &str) -> Result<String, InvalidValue> {
    let wanted = text.trim();
    lists::time_zones()
        .iter()
        .find(|known| known.id.eq_ignore_ascii_case(wanted))
        .map(|known| known.id.to_owned())
        .ok_or_else(|| {
            InvalidValue::new(
                format!("\"{wanted}\" is not a Windows time zone (example: Pacific Standard Time)"),
                format!("\"{wanted}\" n'est pas un fuseau horaire de Windows (exemple : Romance Standard Time)"),
            )
        })
}

validated_text!(
    /// A program identifier for winget, such as `Mozilla.Firefox`.
    ///
    /// Letters, digits, dots, hyphens, underscores and plus signs; no spaces.
    ///
    /// ```
    /// use autounattend::ProgramId;
    /// assert!("Mozilla.Firefox".parse::<ProgramId>().is_ok());
    /// assert!("Mozilla Firefox".parse::<ProgramId>().is_err());
    /// ```
    ProgramId,
    check_program_id
);

fn check_program_id(text: &str) -> Result<String, InvalidValue> {
    let id = text.trim();
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+');
    if id.is_empty() {
        Err(InvalidValue::new(
            "the program identifier is empty",
            "l'identifiant du programme est vide",
        ))
    } else if id.len() > 255 || !id.chars().all(allowed) {
        Err(InvalidValue::new(
            format!("\"{id}\" is not a winget identifier (example: Mozilla.Firefox)"),
            format!("\"{id}\" n'est pas un identifiant winget (exemple : Mozilla.Firefox)"),
        ))
    } else {
        Ok(id.to_owned())
    }
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub(crate) struct EncodedPassword(String);

impl EncodedPassword {
    pub(crate) fn from_plain(plain: &str) -> Self {
        let bytes: Vec<u8> = plain
            .encode_utf16()
            .chain("Password".encode_utf16())
            .flat_map(u16::to_le_bytes)
            .collect();
        Self(base64::engine::general_purpose::STANDARD.encode(bytes))
    }
}

impl fmt::Debug for EncodedPassword {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EncodedPassword(...)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_password() {
        // The value Microsoft documents for an empty password
        assert_eq!(EncodedPassword::from_plain("").0, "UABhAHMAcwB3AG8AcgBkAA==");
    }

    #[test]
    fn computer_name_limits() {
        assert!("ABCDEFGHIJKLMNO".parse::<ComputerName>().is_ok());
        assert!("ABCDEFGHIJKLMNOP".parse::<ComputerName>().is_err());
        assert!("-PC".parse::<ComputerName>().is_err());
        assert!("".parse::<ComputerName>().is_err());
    }

    #[test]
    fn reserved_account_names() {
        assert!("GUEST".parse::<AccountName>().is_err());
        assert!("con".parse::<AccountName>().is_err());
        assert!("Marie.".parse::<AccountName>().is_err());
        assert!("Jean-Luc".parse::<AccountName>().is_ok());
    }

    #[test]
    fn validated_text_from_json() {
        assert!(serde_json::from_str::<ComputerName>("\"PC-1\"").is_ok());
        assert!(serde_json::from_str::<ComputerName>("\"PC 1\"").is_err());
    }
}
