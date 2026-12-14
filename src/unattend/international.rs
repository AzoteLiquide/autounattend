//! The language components:

use serde::Serialize;

use crate::types::{Keyboard, Language};

component! {
    struct InternationalCoreWinPe = "Microsoft-Windows-International-Core-WinPE" {
        #[serde(rename = "SetupUILanguage", skip_serializing_if = "Option::is_none")]
        setup_ui_language: Option<SetupUiLanguage>,
        #[serde(rename = "InputLocale", skip_serializing_if = "Option::is_none")]
        input_locale: Option<InputLocale>,
        #[serde(rename = "SystemLocale", skip_serializing_if = "Option::is_none")]
        system_locale: Option<Language>,
        #[serde(rename = "UILanguage", skip_serializing_if = "Option::is_none")]
        ui_language: Option<Language>,
        #[serde(rename = "UserLocale", skip_serializing_if = "Option::is_none")]
        user_locale: Option<Language>,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct SetupUiLanguage {
    #[serde(rename = "UILanguage")]
    pub(crate) ui_language: Language,
}

component! {
    struct InternationalCore = "Microsoft-Windows-International-Core" {
        #[serde(rename = "InputLocale", skip_serializing_if = "Option::is_none")]
        input_locale: Option<InputLocale>,
        #[serde(rename = "SystemLocale", skip_serializing_if = "Option::is_none")]
        system_locale: Option<Language>,
        #[serde(rename = "UILanguage", skip_serializing_if = "Option::is_none")]
        ui_language: Option<Language>,
        #[serde(rename = "UserLocale", skip_serializing_if = "Option::is_none")]
        user_locale: Option<Language>,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub(crate) enum InputLocale {
    Keyboard(Keyboard),
    OfLanguage(Language),
}
