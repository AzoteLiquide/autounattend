//! The `Microsoft-Windows-Setup` component:

use serde::{Serialize, Serializer};

use super::{Commands, WcmAdd};
use crate::types::ProductKey as Key;

component! {
    struct Setup = "Microsoft-Windows-Setup" {
        #[serde(rename = "DiskConfiguration", skip_serializing_if = "Option::is_none")]
        disk_configuration: Option<DiskConfiguration>,
        #[serde(rename = "ImageInstall", skip_serializing_if = "Option::is_none")]
        image_install: Option<ImageInstall>,
        #[serde(rename = "UserData", skip_serializing_if = "Option::is_none")]
        user_data: Option<UserData>,
        #[serde(
            rename = "RunSynchronous",
            skip_serializing_if = "Commands::is_empty",
            serialize_with = "run_synchronous"
        )]
        run_synchronous: Commands,
    }
}

pub(super) fn run_synchronous<S: Serializer>(commands: &Commands, serializer: S) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Item<'a> {
        #[serde(rename = "@wcm:action")]
        action: WcmAdd,
        #[serde(rename = "Order")]
        order: usize,
        #[serde(rename = "Path")]
        path: &'a str,
        #[serde(rename = "Description")]
        description: &'a str,
    }
    #[derive(Serialize)]
    struct List<'a> {
        #[serde(rename = "RunSynchronousCommand")]
        items: Vec<Item<'a>>,
    }
    let items = commands
        .numbered()
        .map(|(order, command)| Item {
            action: WcmAdd,
            order,
            path: command.line,
            description: command.description,
        })
        .collect();
    List { items }.serialize(serializer)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) enum WillShowUi {
    OnError,
}

// Disk

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct DiskConfiguration {
    #[serde(rename = "Disk")]
    disk: Disk,
    #[serde(rename = "WillShowUI")]
    will_show_ui: WillShowUi,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Disk {
    #[serde(rename = "@wcm:action")]
    action: WcmAdd,
    #[serde(rename = "DiskID")]
    disk_id: u32,
    #[serde(rename = "WillWipeDisk")]
    will_wipe_disk: bool,
    #[serde(rename = "CreatePartitions")]
    create_partitions: CreatePartitions,
    #[serde(rename = "ModifyPartitions")]
    modify_partitions: ModifyPartitions,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct CreatePartitions {
    #[serde(rename = "CreatePartition")]
    items: Vec<CreatePartition>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct ModifyPartitions {
    #[serde(rename = "ModifyPartition")]
    items: Vec<ModifyPartition>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct CreatePartition {
    #[serde(rename = "@wcm:action")]
    action: WcmAdd,
    #[serde(rename = "Order")]
    order: u32,
    #[serde(rename = "Type")]
    kind: PartitionType,
    /// In megabytes.
    #[serde(rename = "Size", skip_serializing_if = "Option::is_none")]
    size: Option<u32>,
    /// The partition takes all the remaining space.
    #[serde(rename = "Extend", skip_serializing_if = "Option::is_none")]
    extend: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct ModifyPartition {
    #[serde(rename = "@wcm:action")]
    action: WcmAdd,
    #[serde(rename = "Order")]
    order: u32,
    #[serde(rename = "PartitionID")]
    partition_id: u32,
    #[serde(rename = "Label", skip_serializing_if = "Option::is_none")]
    label: Option<&'static str>,
    #[serde(rename = "Letter", skip_serializing_if = "Option::is_none")]
    letter: Option<char>,
    #[serde(rename = "Format", skip_serializing_if = "Option::is_none")]
    format: Option<FileSystem>,
    #[serde(rename = "Active", skip_serializing_if = "Option::is_none")]
    active: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) enum PartitionType {
    Primary,
    #[serde(rename = "EFI")]
    Efi,
    #[serde(rename = "MSR")]
    Msr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) enum FileSystem {
    #[serde(rename = "NTFS")]
    Ntfs,
    #[serde(rename = "FAT32")]
    Fat32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Partition {
    /// The boot partition of a UEFI PC, in megabytes.
    Efi(u32),
    /// The Microsoft reserved partition on a GPT disk, in megabytes.
    Msr(u32),
    /// The boot partition of a BIOS PC, in megabytes.
    BiosSystem(u32),
    /// The Windows partition: it takes all the remaining space.
    Windows,
}

impl DiskConfiguration {
    pub(crate) fn wipe(disk_id: u32, partitions: &[Partition]) -> Option<(Self, InstallTo)> {
        let mut create = Vec::new();
        let mut modify = Vec::new();
        let mut windows = None;
        for (rank, partition) in partitions.iter().enumerate() {
            // Windows numbers partitions from 1, in order of creation
            let number = u32::try_from(rank + 1).ok()?;
            let (kind, size, extend, label, letter, format, active) = match *partition {
                Partition::Efi(size) => (
                    PartitionType::Efi,
                    Some(size),
                    None,
                    Some("System"),
                    None,
                    Some(FileSystem::Fat32),
                    None,
                ),
                Partition::Msr(size) => (PartitionType::Msr, Some(size), None, None, None, None, None),
                Partition::BiosSystem(size) => (
                    PartitionType::Primary,
                    Some(size),
                    None,
                    Some("System"),
                    None,
                    Some(FileSystem::Ntfs),
                    Some(true),
                ),
                Partition::Windows => {
                    windows = Some(number);
                    (
                        PartitionType::Primary,
                        None,
                        Some(true),
                        Some("Windows"),
                        Some('C'),
                        Some(FileSystem::Ntfs),
                        None,
                    )
                }
            };
            create.push(CreatePartition {
                action: WcmAdd,
                order: number,
                kind,
                size,
                extend,
            });
            modify.push(ModifyPartition {
                action: WcmAdd,
                order: number,
                partition_id: number,
                label,
                letter,
                format,
                active,
            });
        }
        let install_to = InstallTo {
            disk_id,
            partition_id: windows?,
        };
        let configuration = Self {
            disk: Disk {
                action: WcmAdd,
                disk_id,
                will_wipe_disk: true,
                create_partitions: CreatePartitions { items: create },
                modify_partitions: ModifyPartitions { items: modify },
            },
            will_show_ui: WillShowUi::OnError,
        };
        Some((configuration, install_to))
    }
}

// Image

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct ImageInstall {
    #[serde(rename = "OSImage")]
    pub(crate) os_image: OsImage,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub(crate) struct OsImage {
    #[serde(rename = "InstallTo", skip_serializing_if = "Option::is_none")]
    pub(crate) install_to: Option<InstallTo>,
    #[serde(rename = "Compact", skip_serializing_if = "Option::is_none")]
    pub(crate) compact: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct InstallTo {
    #[serde(rename = "DiskID")]
    disk_id: u32,
    #[serde(rename = "PartitionID")]
    partition_id: u32,
}

// License

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct UserData {
    #[serde(rename = "ProductKey", skip_serializing_if = "Option::is_none")]
    pub(crate) product_key: Option<ProductKey>,
    #[serde(rename = "AcceptEula")]
    pub(crate) accept_eula: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct ProductKey {
    #[serde(rename = "Key")]
    pub(crate) key: Key,
    #[serde(rename = "WillShowUI")]
    pub(crate) will_show_ui: WillShowUi,
}
