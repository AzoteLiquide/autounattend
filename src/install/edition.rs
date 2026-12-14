//! License: the product key, which also chooses the edition installed.

use crate::config::{Config, License};
use crate::draft::Disk;
use crate::unattend::{ProductKey, Unattend, UserData, WillShowUi};

pub(super) fn apply(config: &Config, file: &mut Unattend) {
    let product_key = match &config.license {
        License::Ask => None,
        License::Key(key) => Some(ProductKey {
            key: key.clone(),
            will_show_ui: WillShowUi::OnError,
        }),
    };
    // an empty file must not accept the license in the person's place
    if product_key.is_some() || config.language.is_some() || config.disk != Disk::Ask {
        file.windows_pe.setup.user_data = Some(UserData {
            product_key,
            accept_eula: true,
        });
    }
}
