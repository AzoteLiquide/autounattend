//! "Windows services" tab of the "Tune" screen:

use super::Tab::Services;
use super::builder::{collect, service};
use crate::catalogue::Row;
use crate::effect::ServiceStart::{Automatic, Manual};
use crate::text::{Text, t};

const DAILY: Text = t("Everyday use", "Usages du quotidien");
const XBOX: Text = t("Xbox and controllers", "Xbox et manettes");

pub(super) fn rows() -> Vec<Row> {
    collect([
        service(
            Services,
            "MapsBroker",
            t("Offline maps", "Cartes hors connexion"),
            Automatic,
        )
        .card(DAILY),
        service(Services, "Spooler", t("Print Spooler", "Impression"), Automatic)
            .card(DAILY)
            .note(t("No more printing, even to PDF.", "Plus d'impression, même en PDF.")),
        service(
            Services,
            "WSearch",
            t("Search indexing", "Indexation de la recherche"),
            Automatic,
        )
        .card(DAILY)
        .note(t("Slow file search.", "Recherche de fichiers lente.")),
        service(Services, "bthserv", t("Bluetooth", "Bluetooth"), Manual)
            .card(DAILY)
            .note(t("No more Bluetooth.", "Plus de Bluetooth.")),
        service(
            Services,
            "XblAuthManager",
            t("Xbox account sign-in", "Connexion au compte Xbox"),
            Manual,
        )
        .card(XBOX),
        service(
            Services,
            "XblGameSave",
            t("Online game saves", "Sauvegardes de jeu en ligne"),
            Manual,
        )
        .card(XBOX),
        service(
            Services,
            "XboxNetApiSvc",
            t("Online game networking", "Réseau des parties en ligne"),
            Manual,
        )
        .card(XBOX),
        service(
            Services,
            "XboxGipSvc",
            t("Xbox controllers and headsets", "Manettes et casques Xbox"),
            Manual,
        )
        .card(XBOX)
        .note(t("No more Xbox controllers.", "Plus de manette Xbox.")),
    ])
}
