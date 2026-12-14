//! Language, keyboard and time zone.

use crate::config::Config;
use crate::unattend::{InputLocale, SetupUiLanguage, Unattend};

pub(super) fn apply(config: &Config, file: &mut Unattend) {
    let input_locale = match (&config.keyboard, &config.language) {
        (Some(keyboard), _) => Some(InputLocale::Keyboard(keyboard.clone())),
        (None, Some(language)) => Some(InputLocale::OfLanguage(language.clone())),
        (None, None) => None,
    };

    let setup = &mut file.windows_pe.international;
    setup.setup_ui_language = config
        .language
        .clone()
        .map(|ui_language| SetupUiLanguage { ui_language });
    setup.input_locale = input_locale.clone();
    setup.system_locale = config.language.clone();
    setup.ui_language = config.language.clone();
    setup.user_locale = config.language.clone();

    let windows = &mut file.oobe_system.international;
    windows.input_locale = input_locale;
    windows.system_locale = config.language.clone();
    windows.ui_language = config.language.clone();
    windows.user_locale = config.language.clone();

    file.specialize.shell_setup.time_zone = config.time_zone.clone();
}
