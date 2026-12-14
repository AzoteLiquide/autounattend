//! Microsoft's answer file format, written once as Rust types.

use serde::Serialize;

macro_rules! constant {
    ($(#[$meta:meta])* $name:ident = $value:literal) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
        pub(crate) struct $name;

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str($value)
            }
        }
    };
}

macro_rules! component {
    (
        $(#[$meta:meta])*
        struct $name:ident = $component:literal {
            $( $(#[$fmeta:meta])* $field:ident : $ty:ty ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, serde::Serialize)]
        pub(crate) struct $name {
            #[serde(rename = "@name")]
            name: &'static str,
            #[serde(rename = "@processorArchitecture")]
            arch: crate::types::Arch,
            #[serde(rename = "@publicKeyToken")]
            token: crate::unattend::PublicKeyToken,
            #[serde(rename = "@language")]
            language: crate::unattend::NeutralLanguage,
            #[serde(rename = "@versionScope")]
            scope: crate::unattend::NonSxs,
            $( $(#[$fmeta])* pub(crate) $field: $ty, )*
        }

        impl $name {
            pub(crate) fn new(arch: crate::types::Arch) -> Self {
                Self {
                    name: $component,
                    arch,
                    token: Default::default(),
                    language: Default::default(),
                    scope: Default::default(),
                    $( $field: Default::default(), )*
                }
            }

            pub(crate) fn is_empty(&self) -> bool {
                *self == Self::new(self.arch)
            }
        }
    };
}

mod deployment;
mod international;
mod setup;
mod shell_setup;

pub(crate) use deployment::Deployment;
pub(crate) use international::{InputLocale, InternationalCore, InternationalCoreWinPe, SetupUiLanguage};
pub(crate) use setup::{DiskConfiguration, ImageInstall, OsImage, Partition, ProductKey, Setup, UserData, WillShowUi};
pub(crate) use shell_setup::{
    AutoLogon, ExpressSettingsOff, Group, LocalAccount, LocalAccounts, Oobe, ShellSetupOobe, ShellSetupSpecialize,
    UserAccounts,
};

constant!(
    /// Microsoft's signature, shared by all Windows components.
    PublicKeyToken = "31bf3856ad364e35"
);
constant!(NeutralLanguage = "neutral");
constant!(NonSxs = "nonSxS");
constant!(XmlnsUnattend = "urn:schemas-microsoft-com:unattend");
constant!(XmlnsWcm = "http://schemas.microsoft.com/WMIConfig/2002/State");
constant!(XmlnsEmbedded = "urn:autounattend");
constant!(
    /// `wcm:action="add"`: the element is added to a list.
    WcmAdd = "add"
);
constant!(PassWindowsPe = "windowsPE");
constant!(PassSpecialize = "specialize");
constant!(PassOobeSystem = "oobeSystem");

#[cfg(test)]
pub(crate) const EMBEDDED_ELEMENT: &str = "Autounattend";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename = "unattend")]
pub(crate) struct Unattend {
    #[serde(rename = "@xmlns")]
    xmlns: XmlnsUnattend,
    #[serde(rename = "@xmlns:wcm")]
    xmlns_wcm: XmlnsWcm,
    #[serde(rename = "settings", skip_serializing_if = "WindowsPe::is_empty")]
    pub(crate) windows_pe: WindowsPe,
    #[serde(rename = "settings", skip_serializing_if = "Specialize::is_empty")]
    pub(crate) specialize: Specialize,
    #[serde(rename = "settings", skip_serializing_if = "OobeSystem::is_empty")]
    pub(crate) oobe_system: OobeSystem,
    #[serde(rename = "Autounattend", skip_serializing_if = "Embedded::is_empty")]
    pub(crate) embedded: Embedded,
}

impl Unattend {
    pub(crate) fn new(arch: crate::types::Arch) -> Self {
        Self {
            xmlns: XmlnsUnattend,
            xmlns_wcm: XmlnsWcm,
            windows_pe: WindowsPe {
                pass: PassWindowsPe,
                international: InternationalCoreWinPe::new(arch),
                setup: Setup::new(arch),
            },
            specialize: Specialize {
                pass: PassSpecialize,
                shell_setup: ShellSetupSpecialize::new(arch),
                deployment: Deployment::new(arch),
            },
            oobe_system: OobeSystem {
                pass: PassOobeSystem,
                international: InternationalCore::new(arch),
                shell_setup: ShellSetupOobe::new(arch),
            },
            embedded: Embedded::default(),
        }
    }

    pub(crate) fn to_xml(&self) -> String {
        let mut xml = String::new();
        let mut serializer = quick_xml::se::Serializer::new(&mut xml);
        serializer.indent(' ', 2);
        self.serialize(serializer)
            .expect("the answer file format is always written as XML");
        let mut ascii = String::with_capacity(xml.len() + 64);
        ascii.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
        for character in xml.chars() {
            if character.is_ascii() {
                ascii.push(character);
            } else {
                ascii.push_str(&format!("&#x{:X};", u32::from(character)));
            }
        }
        ascii.push('\n');
        ascii
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct WindowsPe {
    #[serde(rename = "@pass")]
    pass: PassWindowsPe,
    #[serde(rename = "component", skip_serializing_if = "InternationalCoreWinPe::is_empty")]
    pub(crate) international: InternationalCoreWinPe,
    #[serde(rename = "component", skip_serializing_if = "Setup::is_empty")]
    pub(crate) setup: Setup,
}

impl WindowsPe {
    fn is_empty(&self) -> bool {
        self.international.is_empty() && self.setup.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Specialize {
    #[serde(rename = "@pass")]
    pass: PassSpecialize,
    #[serde(rename = "component", skip_serializing_if = "ShellSetupSpecialize::is_empty")]
    pub(crate) shell_setup: ShellSetupSpecialize,
    #[serde(rename = "component", skip_serializing_if = "Deployment::is_empty")]
    pub(crate) deployment: Deployment,
}

impl Specialize {
    fn is_empty(&self) -> bool {
        self.shell_setup.is_empty() && self.deployment.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct OobeSystem {
    #[serde(rename = "@pass")]
    pass: PassOobeSystem,
    #[serde(rename = "component", skip_serializing_if = "InternationalCore::is_empty")]
    pub(crate) international: InternationalCore,
    #[serde(rename = "component", skip_serializing_if = "ShellSetupOobe::is_empty")]
    pub(crate) shell_setup: ShellSetupOobe,
}

impl OobeSystem {
    fn is_empty(&self) -> bool {
        self.international.is_empty() && self.shell_setup.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub(crate) struct Embedded {
    #[serde(rename = "@xmlns")]
    xmlns: XmlnsEmbedded,
    #[serde(rename = "File")]
    pub(crate) files: Vec<EmbeddedFile>,
}

impl Embedded {
    fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct EmbeddedFile {
    #[serde(rename = "@path")]
    pub(crate) path: String,
    #[serde(rename = "$text")]
    pub(crate) content: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Commands(pub(crate) Vec<Command>);

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Command {
    pub(crate) line: &'static str,
    pub(crate) description: &'static str,
}

impl Commands {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn push(&mut self, line: &'static str, description: &'static str) {
        self.0.push(Command { line, description });
    }

    fn numbered(&self) -> impl Iterator<Item = (usize, &Command)> {
        self.0.iter().enumerate().map(|(rank, command)| (rank + 1, command))
    }
}

macro_rules! command_line {
    ($(#[$meta:meta])* $name:ident, max = $max:expr, $line:expr) => {
        $(#[$meta])*
        pub(crate) const $name: &str = {
            const LINE: &str = $line;
            assert!(LINE.len() <= $max, "command too long for the answer file");
            LINE
        };
    };
}
pub(crate) use command_line;

pub(crate) const MAX_RUN_SYNCHRONOUS: usize = 259;
pub(crate) const MAX_FIRST_LOGON: usize = 1024;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Arch;

    #[test]
    fn empty_file() {
        let xml = Unattend::new(Arch::Amd64).to_xml();
        assert_eq!(
            xml,
            concat!(
                "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n",
                "<unattend xmlns=\"urn:schemas-microsoft-com:unattend\" ",
                "xmlns:wcm=\"http://schemas.microsoft.com/WMIConfig/2002/State\"/>\n"
            )
        );
    }

    #[test]
    fn command_order() {
        let mut file = Unattend::new(Arch::Arm64);
        file.specialize.deployment.run_synchronous.push("premiere.exe", "First");
        file.specialize.deployment.run_synchronous.push("seconde.exe", "Second");
        file.embedded.files.push(EmbeddedFile {
            path: r"C:\a.txt".into(),
            content: "a < b & c\nligne 2".into(),
        });
        let xml = file.to_xml();
        println!("{xml}");
        assert!(xml.contains("<Order>1</Order>\n          <Path>premiere.exe</Path>"));
        assert!(xml.contains("<Order>2</Order>\n          <Path>seconde.exe</Path>"));
        assert!(xml.contains("processorArchitecture=\"arm64\""));
        assert!(xml.contains("<File path=\"C:\\a.txt\">a &lt; b &amp; c\nligne 2</File>"));
    }

    #[test]
    fn embedded_element_name() {
        let mut file = Unattend::new(Arch::Amd64);
        file.embedded.files.push(EmbeddedFile {
            path: "x".into(),
            content: "y".into(),
        });
        assert!(
            file.to_xml()
                .contains(&format!("<{EMBEDDED_ELEMENT} xmlns=\"urn:autounattend\">"))
        );
    }
}
