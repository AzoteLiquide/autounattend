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

/// Identifiers of the positions that rows share.
///
/// A row with named choices has its own, listed in [`Row::positions`].
///
/// ```
/// use autounattend::position::{OFF, ON};
///
/// let row = autounattend::row("dark-mode").unwrap();
/// assert!(row.position(ON).is_some() && row.position(OFF).is_some());
/// ```
pub mod position {
    /// A toggle that is on.
    pub const ON: &str = "on";
    /// A toggle that is off.
    pub const OFF: &str = "off";
    /// Origin of a removable item: it stays.
    pub const KEEP: &str = "keep";
    /// The item is removed.
    pub const REMOVE: &str = "remove";
    /// Origin of an item that can be added: nothing is added.
    pub const SKIP: &str = "skip";
    /// The item is added.
    pub const ADD: &str = "add";
    /// A service that starts with Windows.
    pub const AUTOMATIC: &str = "automatic";
    /// A service that starts on demand.
    pub const MANUAL: &str = "manual";
    /// A service that no longer starts.
    pub const DISABLED: &str = "disabled";
}

/// A screen of an interface: one big step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Screen {
    /// Remove apps, components and background tasks.
    Remove,
    /// Add Windows features.
    Add,
    /// Appearance and privacy.
    Customize,
    /// Hardware, gaming, updates, services and security.
    Tune,
}

impl Screen {
    /// Every screen, in order.
    pub const ALL: &'static [Screen] = &[Screen::Remove, Screen::Add, Screen::Customize, Screen::Tune];

    /// The identifier of the screen.
    pub fn id(self) -> &'static str {
        match self {
            Screen::Remove => "remove",
            Screen::Add => "add",
            Screen::Customize => "customize",
            Screen::Tune => "tune",
        }
    }

    /// The name of the screen.
    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Screen::Remove => t("Remove", "Retirer"),
            Screen::Add => t("Add", "Ajouter"),
            Screen::Customize => t("Customize", "Personnaliser"),
            Screen::Tune => t("Tune", "Régler"),
        }
        .get(lang)
    }

    /// What it is for, in a few words.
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

/// A tab of a screen. The screen follows from the tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Tab {
    /// Remove > Apps.
    Apps,
    /// Remove > Components and integrations.
    Components,
    /// Remove > Background tasks.
    Tasks,
    /// Add > Features.
    Features,
    /// Customize > Windows and effects.
    Windows,
    /// Customize > Desktop.
    Desktop,
    /// Customize > Taskbar.
    Taskbar,
    /// Customize > File Explorer.
    Explorer,
    /// Customize > Lock screen.
    LockScreen,
    /// Customize > Start menu.
    Start,
    /// Customize > First run.
    FirstRun,
    /// Customize > Privacy.
    Privacy,
    /// Tune > Hardware.
    Hardware,
    /// Tune > Gaming and comfort.
    Gaming,
    /// Tune > Updates.
    Updates,
    /// Tune > Windows services.
    Services,
    /// Tune > Security and administration.
    Security,
}

impl Tab {
    /// Every tab, in display order.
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

    /// The screen this tab belongs to.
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

    /// The identifier of the tab.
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

    /// The name of the tab.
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

/// The kind of a row: it decides which control an interface gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RowKind {
    /// An on/off toggle.
    Toggle,
    /// A choice between named positions.
    Select,
    /// A Windows item to keep or remove.
    Remove,
    /// A Windows item to add.
    Add,
    /// The startup of a service: automatic, manual or disabled.
    Service,
}

impl RowKind {
    /// Every kind of row.
    pub const ALL: &'static [RowKind] = &[
        RowKind::Toggle,
        RowKind::Select,
        RowKind::Remove,
        RowKind::Add,
        RowKind::Service,
    ];

    /// The identifier of the kind.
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

/// One position of a row, and the states Windows must be in when it is chosen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Position {
    /// The identifier of the position, like `on` or `remove`.
    pub id: &'static str,
    /// Its name on screen.
    pub label: Text,
    /// The wanted states. Empty for an origin that forces nothing.
    pub effects: &'static [Effect],
}

/// A row of the catalogue: one setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Row {
    /// The identifier of the row, unique in the catalogue.
    pub id: &'static str,
    /// The screen, which follows from the tab.
    pub screen: Screen,
    /// The tab the row belongs to.
    pub tab: Tab,
    /// The card that groups it with others in the tab; empty if there is none.
    pub card: Text,
    /// The name of the setting.
    pub label: Text,
    /// What the setting does, in one sentence; may be empty.
    pub note: Text,
    /// True for a setting that opens up the PC: the note should then be shown as a warning.
    pub warning: bool,
    /// The kind of the row.
    pub kind: RowKind,
    /// Where the setting comes from: official policy, component, preference or command.
    pub source: Source,
    /// The position Windows is in after a plain installation.
    pub origin: &'static str,
    /// The possible positions, in display order.
    pub positions: &'static [Position],
}

impl Row {
    /// The position with this identifier, if the row has it.
    #[must_use]
    pub fn position(&self, id: &str) -> Option<&'static Position> {
        self.positions.iter().find(|position| position.id == id)
    }

    /// The position Windows is in after a plain installation.
    ///
    /// ```
    /// use autounattend::Lang;
    ///
    /// let row = autounattend::row("paint").unwrap();
    /// assert_eq!(row.origin_position().label.get(Lang::En), "Keep");
    /// ```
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

/// Every row, in display order.
///
/// ```
/// use autounattend::{Screen, catalogue};
///
/// let to_remove = catalogue().iter().filter(|row| row.screen == Screen::Remove).count();
/// assert!(to_remove > 50);
/// ```
#[must_use]
pub fn catalogue() -> &'static [Row] {
    &CATALOGUE
}

/// The row with this identifier.
///
/// ```
/// use autounattend::Lang;
///
/// let row = autounattend::row("file-extensions").unwrap();
/// assert_eq!(row.label.get(Lang::En), "File name extensions");
/// assert_eq!(row.origin, autounattend::position::OFF);
/// assert!(autounattend::row("no-such-row").is_none());
/// ```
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
