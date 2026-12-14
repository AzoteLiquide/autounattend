//! Local accounts, automatic sign-in and PC name.

use crate::config::{Accounts, Config};
use crate::unattend::{AutoLogon, Group, LocalAccount, LocalAccounts, Unattend, UserAccounts};

pub(super) fn apply(config: &Config, file: &mut Unattend) {
    file.specialize.shell_setup.computer_name = config.computer_name.clone();

    let Accounts::Local(accounts) = &config.accounts else {
        return;
    };
    let items = accounts
        .iter()
        .map(|user| {
            let group = if user.admin {
                Group::Administrators
            } else {
                Group::Users
            };
            LocalAccount::new(&user.name, group, &user.password)
        })
        .collect();
    let shell = &mut file.oobe_system.shell_setup;
    shell.user_accounts = Some(UserAccounts {
        local_accounts: LocalAccounts { items },
    });
    shell.auto_logon = accounts
        .autologon()
        .map(|user| AutoLogon::once(&user.name, &user.password));
}
