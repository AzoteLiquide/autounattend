//! The installation part:

use crate::config::Config;
use crate::unattend::Unattend;

mod accounts;
mod bypass;
mod disk;
mod edition;
mod locale;
mod oobe;

pub(crate) fn apply(config: &Config, file: &mut Unattend) {
    locale::apply(config, file);
    edition::apply(config, file);
    disk::apply(config, file);
    bypass::apply(config, file);
    accounts::apply(config, file);
    oobe::apply(config, file);
}
