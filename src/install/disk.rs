//! Disk: wiping, partitions and installation target.

use crate::config::Config;
use crate::draft::{Disk, Firmware};
use crate::unattend::{DiskConfiguration, ImageInstall, OsImage, Partition, Unattend};

fn layout(firmware: Firmware) -> &'static [Partition] {
    match firmware {
        // Boot, Microsoft reserved, then Windows on all the rest
        Firmware::Uefi => &[Partition::Efi(300), Partition::Msr(16), Partition::Windows],
        Firmware::Bios => &[Partition::BiosSystem(300), Partition::Windows],
    }
}

pub(super) fn apply(config: &Config, file: &mut Unattend) {
    let install_to = match config.disk {
        Disk::Ask => None,
        Disk::Wipe { number, firmware } => {
            let (configuration, install_to) =
                DiskConfiguration::wipe(number, layout(firmware)).expect("every layout contains the Windows partition");
            file.windows_pe.setup.disk_configuration = Some(configuration);
            Some(install_to)
        }
    };
    let compact = config.compact_os.then_some(true);
    if install_to.is_some() || compact.is_some() {
        file.windows_pe.setup.image_install = Some(ImageInstall {
            os_image: OsImage { install_to, compact },
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts_have_windows_partition() {
        for firmware in [Firmware::Uefi, Firmware::Bios] {
            assert!(DiskConfiguration::wipe(0, layout(firmware)).is_some());
        }
    }
}
