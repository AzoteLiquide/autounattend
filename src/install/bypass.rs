//! The Windows 11 requirements that the installation does not check.

use crate::config::Config;
use crate::unattend::{MAX_RUN_SYNCHRONOUS, Unattend, command_line};

command_line!(
    TPM,
    max = MAX_RUN_SYNCHRONOUS,
    r"reg.exe add HKLM\SYSTEM\Setup\LabConfig /v BypassTPMCheck /t REG_DWORD /d 1 /f"
);
command_line!(
    SECURE_BOOT,
    max = MAX_RUN_SYNCHRONOUS,
    r"reg.exe add HKLM\SYSTEM\Setup\LabConfig /v BypassSecureBootCheck /t REG_DWORD /d 1 /f"
);
command_line!(
    RAM,
    max = MAX_RUN_SYNCHRONOUS,
    r"reg.exe add HKLM\SYSTEM\Setup\LabConfig /v BypassRAMCheck /t REG_DWORD /d 1 /f"
);
command_line!(
    CPU,
    max = MAX_RUN_SYNCHRONOUS,
    r"reg.exe add HKLM\SYSTEM\Setup\LabConfig /v BypassCPUCheck /t REG_DWORD /d 1 /f"
);
command_line!(
    STORAGE,
    max = MAX_RUN_SYNCHRONOUS,
    r"reg.exe add HKLM\SYSTEM\Setup\LabConfig /v BypassStorageCheck /t REG_DWORD /d 1 /f"
);

pub(super) fn apply(config: &Config, file: &mut Unattend) {
    let bypass = config.bypass;
    let commands = &mut file.windows_pe.setup.run_synchronous;
    for (wanted, line, description) in [
        (bypass.tpm, TPM, "Skip the TPM 2.0 check"),
        (bypass.secure_boot, SECURE_BOOT, "Skip the Secure Boot check"),
        (bypass.ram, RAM, "Skip the 4 GB memory check"),
        (bypass.cpu, CPU, "Skip the supported CPU check"),
        (bypass.storage, STORAGE, "Skip the 64 GB storage check"),
    ] {
        if wanted {
            commands.push(line, description);
        }
    }
}
