//! The `Microsoft-Windows-Shell-Setup` component:

use serde::{Serialize, Serializer};

use super::{Commands, WcmAdd};
use crate::types::{AccountName, ComputerName, EncodedPassword, TimeZone};

component! {
    struct ShellSetupSpecialize = "Microsoft-Windows-Shell-Setup" {
        #[serde(rename = "ComputerName", skip_serializing_if = "Option::is_none")]
        computer_name: Option<ComputerName>,
        #[serde(rename = "TimeZone", skip_serializing_if = "Option::is_none")]
        time_zone: Option<TimeZone>,
    }
}

component! {
    struct ShellSetupOobe = "Microsoft-Windows-Shell-Setup" {
        #[serde(rename = "OOBE", skip_serializing_if = "Option::is_none")]
        oobe: Option<Oobe>,
        #[serde(rename = "UserAccounts", skip_serializing_if = "Option::is_none")]
        user_accounts: Option<UserAccounts>,
        #[serde(rename = "AutoLogon", skip_serializing_if = "Option::is_none")]
        auto_logon: Option<AutoLogon>,
        #[serde(
            rename = "FirstLogonCommands",
            skip_serializing_if = "Commands::is_empty",
            serialize_with = "first_logon_commands"
        )]
        first_logon_commands: Commands,
    }
}

constant!(
    /// The "quick settings" turned off: Windows does not show its privacy pages, and
    /// leaves off what they offered.
    ExpressSettingsOff = "3"
);

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub(crate) struct Oobe {
    #[serde(rename = "ProtectYourPC", skip_serializing_if = "Option::is_none")]
    pub(crate) protect_your_pc: Option<ExpressSettingsOff>,
    #[serde(rename = "HideEULAPage", skip_serializing_if = "is_false")]
    pub(crate) hide_eula_page: bool,
    #[serde(rename = "HideOnlineAccountScreens", skip_serializing_if = "is_false")]
    pub(crate) hide_online_account_screens: bool,
    #[serde(rename = "HideWirelessSetupInOOBE", skip_serializing_if = "is_false")]
    pub(crate) hide_wireless_setup_in_oobe: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct UserAccounts {
    #[serde(rename = "LocalAccounts")]
    pub(crate) local_accounts: LocalAccounts,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct LocalAccounts {
    #[serde(rename = "LocalAccount")]
    pub(crate) items: Vec<LocalAccount>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct LocalAccount {
    #[serde(rename = "@wcm:action")]
    action: WcmAdd,
    #[serde(rename = "Name")]
    name: AccountName,
    #[serde(rename = "DisplayName")]
    display_name: AccountName,
    #[serde(rename = "Group")]
    group: Group,
    #[serde(rename = "Password")]
    password: Password,
}

impl LocalAccount {
    pub(crate) fn new(name: &AccountName, group: Group, password: &EncodedPassword) -> Self {
        Self {
            action: WcmAdd,
            name: name.clone(),
            display_name: name.clone(),
            group,
            password: Password::new(password),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) enum Group {
    Administrators,
    Users,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Password {
    #[serde(rename = "Value")]
    value: EncodedPassword,
    /// Always `false`: the value is encoded, never stored in clear.
    #[serde(rename = "PlainText")]
    plain_text: bool,
}

impl Password {
    fn new(password: &EncodedPassword) -> Self {
        Self {
            value: password.clone(),
            plain_text: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct AutoLogon {
    #[serde(rename = "Enabled")]
    enabled: bool,
    #[serde(rename = "Username")]
    username: AccountName,
    #[serde(rename = "Password")]
    password: Password,
    #[serde(rename = "LogonCount")]
    logon_count: u32,
}

impl AutoLogon {
    pub(crate) fn once(username: &AccountName, password: &EncodedPassword) -> Self {
        Self {
            enabled: true,
            username: username.clone(),
            password: Password::new(password),
            logon_count: 1,
        }
    }
}

fn first_logon_commands<S: Serializer>(commands: &Commands, serializer: S) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Item<'a> {
        #[serde(rename = "@wcm:action")]
        action: WcmAdd,
        #[serde(rename = "Order")]
        order: usize,
        #[serde(rename = "CommandLine")]
        command_line: &'a str,
        #[serde(rename = "Description")]
        description: &'a str,
    }
    #[derive(Serialize)]
    struct List<'a> {
        #[serde(rename = "SynchronousCommand")]
        items: Vec<Item<'a>>,
    }
    let items = commands
        .numbered()
        .map(|(order, command)| Item {
            action: WcmAdd,
            order,
            command_line: command.line,
            description: command.description,
        })
        .collect();
    List { items }.serialize(serializer)
}
