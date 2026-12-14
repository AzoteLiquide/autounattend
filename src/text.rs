//! Texts shown to the user, in every supported language.

use serde::{Deserialize, Serialize};

/// A language for the texts shown to the user. English is the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum Lang {
    /// English.
    #[default]
    En,
    /// French.
    Fr,
}

/// A fixed text in every supported language: a label, a note, a group title.
///
/// ```
/// use autounattend::Lang;
///
/// let row = autounattend::row("paint").unwrap();
/// assert_eq!(row.label.get(Lang::En), "Paint");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct Text {
    en: &'static str,
    fr: &'static str,
}

impl Text {
    pub(crate) const fn new(en: &'static str, fr: &'static str) -> Self {
        Self { en, fr }
    }

    /// The text in this language.
    #[must_use]
    pub const fn get(self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => self.en,
            Lang::Fr => self.fr,
        }
    }

    /// True when there is no text (a row without a note, for example).
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.en.is_empty()
    }
}

/// Shorthand to declare a [`Text`]: English first, then French.
pub(crate) const fn t(en: &'static str, fr: &'static str) -> Text {
    Text::new(en, fr)
}

/// A message built at run time, in every supported language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Message {
    en: String,
    fr: String,
}

impl Message {
    pub(crate) fn new(en: impl Into<String>, fr: impl Into<String>) -> Self {
        Self {
            en: en.into(),
            fr: fr.into(),
        }
    }

    pub(crate) fn get(&self, lang: Lang) -> &str {
        match lang {
            Lang::En => &self.en,
            Lang::Fr => &self.fr,
        }
    }
}
