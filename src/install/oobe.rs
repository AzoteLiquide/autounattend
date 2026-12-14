//! The first boot screens.

use crate::catalogue::privacy_questions_off;
use crate::config::{Accounts, Config};
use crate::unattend::{ExpressSettingsOff, Oobe, Unattend};

pub(super) fn apply(config: &Config, file: &mut Unattend) {
    // local account: no network screen, no online account prompt
    let local = config.accounts != Accounts::Microsoft;
    // the policy does not cover the first account, it needs ProtectYourPC
    let no_privacy_questions = config
        .choices()
        .any(|(_, position)| position.effects.contains(&privacy_questions_off()));
    if local || no_privacy_questions {
        file.oobe_system.shell_setup.oobe = Some(Oobe {
            protect_your_pc: no_privacy_questions.then_some(ExpressSettingsOff),
            hide_eula_page: local,
            hide_online_account_screens: local,
            hide_wireless_setup_in_oobe: local,
        });
    }
}
