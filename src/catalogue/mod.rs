//! The catalogue: the one list of settings.

use std::fmt;
use std::str::FromStr;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::effect::{Effect, Source};
use crate::text::{Lang, Text, t};
use crate::types::InvalidValue;

mod add;
mod builder;
mod customize;
mod remove;
mod services;
mod tune;

pub(crate) use customize::privacy_questions_off;

pub mod position {
    pub const ON: &str = "on";
    pub const OFF: &str = "off";
    pub const KEEP: &str = "keep";
    pub const REMOVE: &str = "remove";
    pub const SKIP: &str = "skip";
    pub const ADD: &str = "add";
    pub const AUTOMATIC: &str = "automatic";
    pub const MANUAL: &str = "manual";
    pub const DISABLED: &str = "disabled";
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Screen {
    Remove,
    Add,
    Customize,
    Tune,
}

impl Screen {
    pub const ALL: &'static [Screen] = &[Screen::Remove, Screen::Add, Screen::Customize, Screen::Tune];

    pub fn id(self) -> &'static str {
        match self {
            Screen::Remove => "remove",
            Screen::Add => "add",
            Screen::Customize => "customize",
            Screen::Tune => "tune",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Screen::Remove => t("Remove", "Retirer"),
            Screen::Add => t("Add", "Ajouter"),
            Screen::Customize => t("Customize", "Personnaliser"),
            Screen::Tune => t("Tune", "Régler"),
        }
        .get(lang)
    }

    pub fn hint(self, lang: Lang) -> &'static str {
        match self {
            Screen::Remove => t("Apps and components", "Applications et composants"),
            Screen::Add => t("Windows features", "Fonctionnalités de Windows"),
            Screen::Customize => t("Appearance and privacy", "Apparence et vie privée"),
            Screen::Tune => t("Power, network, services", "Énergie, réseau, services"),
        }
        .get(lang)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Tab {
    Apps,
    Components,
    Tasks,
    Features,
    Windows,
    Desktop,
    Taskbar,
    Explorer,
    LockScreen,
    Start,
    FirstRun,
    Privacy,
    Hardware,
    Gaming,
    Updates,
    Services,
    Security,
}

impl Tab {
    pub const ALL: &'static [Tab] = &[
        Tab::Apps,
        Tab::Components,
        Tab::Tasks,
        Tab::Features,
        Tab::Windows,
        Tab::Desktop,
        Tab::Taskbar,
        Tab::Explorer,
        Tab::LockScreen,
        Tab::Start,
        Tab::FirstRun,
        Tab::Privacy,
        Tab::Hardware,
        Tab::Gaming,
        Tab::Updates,
        Tab::Services,
        Tab::Security,
    ];

    pub fn screen(self) -> Screen {
        match self {
            Tab::Apps | Tab::Components | Tab::Tasks => Screen::Remove,
            Tab::Features => Screen::Add,
            Tab::Windows
            | Tab::Desktop
            | Tab::Taskbar
            | Tab::Explorer
            | Tab::LockScreen
            | Tab::Start
            | Tab::FirstRun
            | Tab::Privacy => Screen::Customize,
            Tab::Hardware | Tab::Gaming | Tab::Updates | Tab::Services | Tab::Security => Screen::Tune,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Tab::Apps => "apps",
            Tab::Components => "components",
            Tab::Tasks => "tasks",
            Tab::Features => "features",
            Tab::Windows => "windows",
            Tab::Desktop => "desktop",
            Tab::Taskbar => "taskbar",
            Tab::Explorer => "explorer",
            Tab::LockScreen => "lock-screen",
            Tab::Start => "start",
            Tab::FirstRun => "first-run",
            Tab::Privacy => "privacy",
            Tab::Hardware => "hardware",
            Tab::Gaming => "gaming",
            Tab::Updates => "updates",
            Tab::Services => "services",
            Tab::Security => "security",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Tab::Apps => t("Apps", "Applications"),
            Tab::Components => t("Components and integrations", "Composants et intégrations"),
            Tab::Tasks => t("Background tasks", "Tâches de fond"),
            Tab::Features => t("Features", "Fonctionnalités"),
            Tab::Windows => t("Windows and effects", "Fenêtres et effets"),
            Tab::Desktop => t("Desktop", "Bureau"),
            Tab::Taskbar => t("Taskbar", "Barre des tâches"),
            Tab::Explorer => t("File Explorer", "Explorateur"),
            Tab::LockScreen => t("Lock screen", "Écran de verrouillage"),
            Tab::Start => t("Start menu", "Menu Démarrer"),
            Tab::FirstRun => t("First run", "Premier démarrage"),
            Tab::Privacy => t("Privacy", "Confidentialité"),
            Tab::Hardware => t("Hardware", "Matériel et fonctionnement"),
            Tab::Gaming => t("Gaming and comfort", "Jeu et confort"),
            Tab::Updates => t("Updates", "Mises à jour"),
            Tab::Services => t("Windows services", "Services Windows"),
            Tab::Security => t("Security and administration", "Sécurité et administration"),
        }
        .get(lang)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RowKind {
    Toggle,
    Select,
    Remove,
    Add,
    Service,
}

impl RowKind {
    pub const ALL: &'static [RowKind] = &[
        RowKind::Toggle,
        RowKind::Select,
        RowKind::Remove,
        RowKind::Add,
        RowKind::Service,
    ];

    pub fn id(self) -> &'static str {
        match self {
            RowKind::Toggle => "toggle",
            RowKind::Select => "select",
            RowKind::Remove => "remove",
            RowKind::Add => "add",
            RowKind::Service => "service",
        }
    }
}

// Screen, Tab and RowKind are written, read and displayed by their id
macro_rules! identified {
    ($($name:ident : $en:literal, $fr:literal),* $(,)?) => {$(
        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.id())
            }
        }

        impl FromStr for $name {
            type Err = InvalidValue;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|item| item.id() == text.trim())
                    .ok_or_else(|| {
                        InvalidValue::new(
                            format!(concat!($en, " \"{}\""), text),
                            format!(concat!($fr, " \"{}\""), text),
                        )
                    })
            }
        }

        impl Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.id())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let text = String::deserialize(deserializer)?;
                text.parse().map_err(serde::de::Error::custom)
            }
        }
    )*};
}

identified!(
    Screen: "unknown screen", "écran inconnu",
    Tab: "unknown tab", "onglet inconnu",
    RowKind: "unknown row kind", "genre de fiche inconnu",
);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Position {
    pub id: &'static str,
    pub label: Text,
    pub effects: &'static [Effect],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Row {
    pub id: &'static str,
    pub screen: Screen,
    pub tab: Tab,
    pub card: Text,
    pub label: Text,
    pub note: Text,
    pub warning: bool,
    pub kind: RowKind,
    pub source: Source,
    pub origin: &'static str,
    pub positions: &'static [Position],
}

impl Row {
    #[must_use]
    pub fn position(&self, id: &str) -> Option<&'static Position> {
        self.positions.iter().find(|position| position.id == id)
    }

    #[must_use]
    pub fn origin_position(&self) -> &'static Position {
        self.position(self.origin)
            .expect("the origin of a row is one of its positions")
    }
}

static CATALOGUE: LazyLock<Vec<Row>> = LazyLock::new(|| {
    let mut rows = Vec::new();
    rows.extend(remove::rows());
    rows.extend(add::rows());
    rows.extend(customize::rows());
    rows.extend(tune::rows());
    rows.extend(services::rows());
    rows
});

#[must_use]
pub fn catalogue() -> &'static [Row] {
    &CATALOGUE
}

#[must_use]
pub fn row(id: &str) -> Option<&'static Row> {
    catalogue().iter().find(|row| row.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn identifiers_are_unique() {
        let mut seen = BTreeSet::new();
        for row in catalogue() {
            assert!(seen.insert(row.id), "duplicate id: {}", row.id);
        }
    }

    #[test]
    fn row_counts() {
        let count = |screen| catalogue().iter().filter(|row| row.screen == screen).count();
        let services = catalogue().iter().filter(|row| row.tab == Tab::Services).count();
        assert_eq!(count(Screen::Remove), 55);
        assert_eq!(count(Screen::Add), 6);
        assert_eq!(count(Screen::Customize), 79);
        assert_eq!(count(Screen::Tune) - services, 58);
        assert_eq!(services, 8);
        assert_eq!(catalogue().len(), 206);
    }

    #[test]
    fn rows_well_formed() {
        for row in catalogue() {
            assert_eq!(row.screen, row.tab.screen(), "{}", row.id);
            assert!(
                !row.label.is_empty() && !row.label.get(Lang::Fr).is_empty(),
                "{}",
                row.id
            );
            assert_eq!(row.note.is_empty(), row.note.get(Lang::Fr).is_empty(), "{}", row.id);
            assert!(row.positions.len() >= 2, "{}: needs at least two positions", row.id);
            assert!(row.position(row.origin).is_some(), "{}: unknown origin", row.id);
            let mut ids = BTreeSet::new();
            for position in row.positions {
                assert!(
                    ids.insert(position.id),
                    "{}: duplicate position {}",
                    row.id,
                    position.id
                );
                assert!(!position.label.is_empty(), "{}", row.id);
                // only the origin may have no effect
                assert!(
                    position.id == row.origin || !position.effects.is_empty(),
                    "{}: position {} does nothing",
                    row.id,
                    position.id
                );
            }
        }
    }

    #[test]
    fn positions_same_targets() {
        // switching position must undo the previous one (except a no-op origin)
        for row in catalogue() {
            let targets: Vec<BTreeSet<_>> = row
                .positions
                .iter()
                .filter(|position| !position.effects.is_empty())
                .map(|position| position.effects.iter().map(Effect::target).collect())
                .collect();
            for other in &targets[1..] {
                assert_eq!(&targets[0], other, "{}: positions do not set the same targets", row.id);
            }
        }
    }

    #[test]
    fn origins_consistent() {
        // with everything left at origin, no two rows may want different states
        let mut wanted: BTreeMap<_, (&str, &Effect)> = BTreeMap::new();
        for row in catalogue() {
            let origin = row.position(row.origin).unwrap();
            // a command has no known target
            for effect in origin
                .effects
                .iter()
                .filter(|effect| effect.target() != crate::effect::Target::Run)
            {
                if let Some((other, previous)) = wanted.insert(effect.target(), (row.id, effect)) {
                    assert_eq!(previous, effect, "{} and {} disagree at origin", other, row.id);
                }
            }
        }
    }

    #[test]
    fn unique_tab_ids() {
        let tabs: BTreeSet<_> = Tab::ALL.iter().map(|tab| tab.id()).collect();
        let screens: BTreeSet<_> = Screen::ALL.iter().map(|screen| screen.id()).collect();
        assert_eq!(tabs.len(), Tab::ALL.len());
        assert_eq!(screens.len(), Screen::ALL.len());
    }
}
