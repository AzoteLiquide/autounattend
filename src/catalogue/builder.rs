//! Helpers to declare a row in a few lines.

use super::position::{ADD, AUTOMATIC, DISABLED, KEEP, MANUAL, OFF, ON, REMOVE, SKIP};
use super::{Position, Row, RowKind, Tab};
use crate::effect::{Effect, ServiceStart, Source};
use crate::text::{Text, t};

pub(super) struct RowBuilder {
    // positions are set at the end, once all declared
    row: Row,
    positions: Vec<Draft>,
    // an official policy stored outside the policy keys of the registry
    policy: bool,
}

struct Draft {
    id: &'static str,
    label: Text,
    effects: Vec<Effect>,
}

fn position(id: &'static str, label: Text) -> Draft {
    Draft {
        id,
        label,
        effects: Vec::new(),
    }
}

fn start(
    tab: Tab,
    id: &'static str,
    label: Text,
    kind: RowKind,
    origin: &'static str,
    positions: Vec<Draft>,
) -> RowBuilder {
    RowBuilder {
        row: Row {
            id,
            screen: tab.screen(),
            tab,
            card: t("", ""),
            label,
            note: t("", ""),
            warning: false,
            kind,
            source: Source::Policy,
            origin,
            positions: &[],
        },
        positions,
        policy: false,
    }
}

pub(super) fn toggle(tab: Tab, id: &'static str, label: Text) -> RowBuilder {
    start(
        tab,
        id,
        label,
        RowKind::Toggle,
        OFF,
        vec![position(ON, t("On", "Oui")), position(OFF, t("Off", "Non"))],
    )
}

pub(super) fn select(tab: Tab, id: &'static str, label: Text) -> RowBuilder {
    start(tab, id, label, RowKind::Select, "", Vec::new())
}

pub(super) fn remove(tab: Tab, id: &'static str, label: Text) -> RowBuilder {
    start(
        tab,
        id,
        label,
        RowKind::Remove,
        KEEP,
        vec![
            position(KEEP, t("Keep", "Garder")),
            position(REMOVE, t("Remove", "Retirer")),
        ],
    )
}

pub(super) fn add(tab: Tab, id: &'static str, label: Text) -> RowBuilder {
    start(
        tab,
        id,
        label,
        RowKind::Add,
        SKIP,
        vec![position(SKIP, t("No", "Non")), position(ADD, t("Add", "Ajouter"))],
    )
}

pub(super) fn service(tab: Tab, name: &'static str, label: Text, origin: ServiceStart) -> RowBuilder {
    let with = |id, label, start| Draft {
        id,
        label,
        effects: vec![Effect::Service { name, start }],
    };
    let positions = vec![
        with(AUTOMATIC, t("Automatic", "Automatique"), ServiceStart::Automatic),
        with(MANUAL, t("Manual", "Manuel"), ServiceStart::Manual),
        with(DISABLED, t("Disabled", "Désactivé"), ServiceStart::Disabled),
    ];
    let origin = match origin {
        ServiceStart::Automatic => AUTOMATIC,
        ServiceStart::Manual => MANUAL,
        ServiceStart::Disabled => DISABLED,
    };
    start(tab, name, label, RowKind::Service, origin, positions)
}

impl RowBuilder {
    pub(super) fn card(mut self, card: Text) -> Self {
        self.row.card = card;
        self
    }

    pub(super) fn note(mut self, note: Text) -> Self {
        self.row.note = note;
        self
    }

    pub(super) fn warning(mut self) -> Self {
        self.row.warning = true;
        self
    }

    pub(super) fn origin_on(mut self) -> Self {
        debug_assert_eq!(self.row.kind, RowKind::Toggle);
        self.row.origin = ON;
        self
    }

    pub(super) fn on(self, effects: impl IntoIterator<Item = Effect>) -> Self {
        self.set(ON, effects)
    }

    pub(super) fn off(self, effects: impl IntoIterator<Item = Effect>) -> Self {
        self.set(OFF, effects)
    }

    pub(super) fn removes(self, effects: impl IntoIterator<Item = Effect>) -> Self {
        self.set(REMOVE, effects)
    }

    pub(super) fn adds(self, effects: impl IntoIterator<Item = Effect>) -> Self {
        self.set(ADD, effects)
    }

    pub(super) fn option(mut self, id: &'static str, label: Text, effects: impl IntoIterator<Item = Effect>) -> Self {
        debug_assert_eq!(self.row.kind, RowKind::Select);
        if self.positions.is_empty() {
            self.row.origin = id;
        }
        self.positions.push(Draft {
            id,
            label,
            effects: effects.into_iter().collect(),
        });
        self
    }

    pub(super) fn origin(mut self, id: &'static str) -> Self {
        debug_assert_eq!(self.row.kind, RowKind::Select);
        self.row.origin = id;
        self
    }

    pub(super) fn policy(mut self) -> Self {
        self.policy = true;
        self
    }

    fn set(mut self, id: &'static str, effects: impl IntoIterator<Item = Effect>) -> Self {
        let position = self
            .positions
            .iter_mut()
            .find(|position| position.id == id)
            .unwrap_or_else(|| panic!("row {} has no position {id}", self.row.id));
        position.effects = effects.into_iter().collect();
        self
    }
}

impl From<RowBuilder> for Row {
    fn from(builder: RowBuilder) -> Row {
        let mut row = builder.row;
        // source = the least official of its effects
        let derived = builder
            .positions
            .iter()
            .flat_map(|position| &position.effects)
            .map(Effect::source)
            .max()
            .unwrap_or(Source::Policy);
        row.source = if builder.policy && derived == Source::Preference {
            Source::Policy
        } else {
            derived
        };
        // built once for the life of the program, so leaking is fine
        let positions: Vec<Position> = builder
            .positions
            .into_iter()
            .map(|position| Position {
                id: position.id,
                label: position.label,
                effects: position.effects.leak(),
            })
            .collect();
        row.positions = positions.leak();
        row
    }
}

pub(super) fn collect(builders: impl IntoIterator<Item = RowBuilder>) -> Vec<Row> {
    builders.into_iter().map(Row::from).collect()
}
