//! "Add" screen: the Windows features that can be turned on.

use super::Tab::Features;
use super::builder::{add, collect};
use crate::catalogue::Row;
use crate::effect::feature;
use crate::text::{Text, t};

const GAMING: Text = t("Gaming", "Jeu");
const VIRTUAL: Text = t("Trials and virtual machines", "Essais et machines virtuelles");

pub(super) fn rows() -> Vec<Row> {
    collect([
        add(
            Features,
            "dotnet-framework-3-5",
            t(".NET Framework 3.5", ".NET Framework 3.5"),
        )
        .card(GAMING)
        .note(t("Old games and software.", "Vieux jeux et logiciels"))
        .adds([feature("NetFx3", true)]),
        add(Features, "directplay", t("DirectPlay", "DirectPlay"))
            .card(GAMING)
            .note(t("Games from the 1990s and 2000s.", "Jeux des années 1990-2000"))
            .adds([feature("DirectPlay", true)]),
        add(
            Features,
            "windows-subsystem-for-linux",
            t("Windows Subsystem for Linux", "Linux dans Windows (WSL)"),
        )
        .card(VIRTUAL)
        .note(t(
            "Also turns on the Virtual Machine Platform, which Microsoft says can slow down games.",
            "Allume aussi la plateforme de machine virtuelle, qui peut peser sur les jeux d'après Microsoft.",
        ))
        .adds([
            feature("Microsoft-Windows-Subsystem-Linux", true),
            feature("VirtualMachinePlatform", true),
        ]),
        add(Features, "windows-sandbox", t("Windows Sandbox", "Bac à sable Windows"))
            .card(VIRTUAL)
            .note(t(
                "A disposable Windows, to try a program safely.",
                "Un Windows jetable, pour essayer un programme sans risque.",
            ))
            .adds([feature("Containers-DisposableClientVM", true)]),
        add(Features, "hyper-v", t("Hyper-V", "Hyper-V"))
            .card(VIRTUAL)
            .note(t(
                "Virtual machines. VMware and VirtualBox may then run slowly.",
                "Machines virtuelles. VMware et VirtualBox peuvent alors tourner au ralenti.",
            ))
            .adds([feature("Microsoft-Hyper-V-All", true)]),
        add(
            Features,
            "windows-hypervisor-platform",
            t("Windows Hypervisor Platform", "Plateforme de l'hyperviseur Windows"),
        )
        .card(VIRTUAL)
        .note(t(
            "For an emulator that requires it. Other emulators may then stop working.",
            "Pour un émulateur qui la réclame. D'autres émulateurs peuvent alors ne plus marcher.",
        ))
        .adds([feature("HypervisorPlatform", true)]),
    ])
}
