//! The desired states.

use serde::Serialize;

use crate::text::{Lang, t};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[non_exhaustive]
pub enum Effect {
    Reg {
        hive: Hive,
        key: &'static str,
        name: &'static str,
        value: RegValue,
    },
    Service {
        name: &'static str,
        start: ServiceStart,
    },
    Task {
        path: &'static str,
        name: &'static str,
        state: TaskState,
    },
    Appx {
        name: &'static str,
    },
    Capability {
        name: &'static str,
    },
    Feature {
        name: &'static str,
        enabled: bool,
    },
    Run {
        sets: &'static str,
        file: &'static str,
        args: &'static [&'static str],
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum Hive {
    Machine,
    User,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[non_exhaustive]
pub enum RegValue {
    Dword(u32),
    Sz(&'static str),
    Binary(&'static [u8]),
    Absent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum ServiceStart {
    Automatic,
    Manual,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum TaskState {
    Absent,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum Source {
    Policy,
    Component,
    Preference,
    Command,
}

impl Source {
    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Source::Policy => t("official policy", "stratégie officielle"),
            Source::Component => t("Windows component", "composant de Windows"),
            Source::Preference => t("preference", "préférence"),
            Source::Command => t("command", "commande"),
        }
        .get(lang)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Target {
    Reg(Hive, String, String),
    Service(String),
    Task(String),
    Appx(String),
    Capability(String),
    Feature(String),
    Setting(String),
    Run,
}

const POLICY_KEYS: &[&str] = &[
    "software\\policies\\",
    "software\\microsoft\\windows\\currentversion\\policies\\",
];

impl Effect {
    pub(crate) fn target(&self) -> Target {
        match self {
            Effect::Reg { hive, key, name, .. } => Target::Reg(*hive, key.to_lowercase(), name.to_lowercase()),
            Effect::Service { name, .. } => Target::Service(name.to_lowercase()),
            Effect::Task { path, name, .. } => Target::Task(format!("{path}{name}").to_lowercase()),
            Effect::Appx { name } => Target::Appx(name.to_lowercase()),
            Effect::Capability { name } => Target::Capability(name.to_lowercase()),
            Effect::Feature { name, .. } => Target::Feature(name.to_lowercase()),
            Effect::Run { sets: "", .. } => Target::Run,
            Effect::Run { sets, .. } => Target::Setting(sets.to_lowercase()),
        }
    }

    #[must_use]
    pub fn source(&self) -> Source {
        match self {
            Effect::Reg { key, .. } => {
                let key = key.to_lowercase();
                if POLICY_KEYS.iter().any(|prefix| key.starts_with(prefix)) {
                    Source::Policy
                } else {
                    Source::Preference
                }
            }
            Effect::Service { .. }
            | Effect::Task { .. }
            | Effect::Appx { .. }
            | Effect::Capability { .. }
            | Effect::Feature { .. } => Source::Component,
            Effect::Run { .. } => Source::Command,
        }
    }

    pub(crate) fn describe_target(&self, lang: Lang) -> String {
        let french = lang == Lang::Fr;
        match self {
            Effect::Reg { hive, key, name, .. } => {
                let root = match hive {
                    Hive::Machine => "HKLM",
                    Hive::User => "HKCU",
                };
                let what = if french {
                    "la valeur de registre"
                } else {
                    "the registry value"
                };
                format!("{what} {root}\\{key}\\{name}")
            }
            Effect::Service { name, .. } => format!("{} {name}", if french { "le service" } else { "the service" }),
            Effect::Task { path, name, .. } => {
                format!(
                    "{} {path}{name}",
                    if french {
                        "la tâche planifiée"
                    } else {
                        "the scheduled task"
                    }
                )
            }
            Effect::Appx { name } => format!("{} {name}", if french { "l'application" } else { "the app" }),
            Effect::Capability { name } => format!("{} {name}", if french { "le composant" } else { "the capability" }),
            Effect::Feature { name, .. } => {
                format!("{} {name}", if french { "la fonctionnalité" } else { "the feature" })
            }
            Effect::Run { sets: "", file, .. } => {
                format!("{} {file}", if french { "la commande" } else { "the command" })
            }
            Effect::Run { sets, .. } => (*sets).to_owned(),
        }
    }
}

// Helpers to write an effect in a few words

pub(crate) fn machine(key: &'static str, name: &'static str, value: RegValue) -> Effect {
    Effect::Reg {
        hive: Hive::Machine,
        key,
        name,
        value,
    }
}

pub(crate) fn user(key: &'static str, name: &'static str, value: RegValue) -> Effect {
    Effect::Reg {
        hive: Hive::User,
        key,
        name,
        value,
    }
}

pub(crate) fn service(name: &'static str, start: ServiceStart) -> Effect {
    Effect::Service { name, start }
}

pub(crate) fn no_task(path: &'static str, name: &'static str) -> Effect {
    Effect::Task {
        path,
        name,
        state: TaskState::Absent,
    }
}

pub(crate) fn no_appx(name: &'static str) -> Effect {
    Effect::Appx { name }
}

pub(crate) fn no_capability(name: &'static str) -> Effect {
    Effect::Capability { name }
}

pub(crate) fn feature(name: &'static str, enabled: bool) -> Effect {
    Effect::Feature { name, enabled }
}

pub(crate) fn run(file: &'static str, args: &'static [&'static str]) -> Effect {
    Effect::Run { sets: "", file, args }
}

pub(crate) fn run_setting(sets: &'static str, file: &'static str, args: &'static [&'static str]) -> Effect {
    Effect::Run { sets, file, args }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_keys_case() {
        let policy = machine(
            r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
            "AllowTelemetry",
            RegValue::Dword(0),
        );
        let preference = user(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "HideFileExt",
            RegValue::Dword(0),
        );
        assert_eq!(policy.source(), Source::Policy);
        assert_eq!(preference.source(), Source::Preference);
    }

    #[test]
    fn target_ignores_case() {
        let one = machine(r"SOFTWARE\Test", "Name", RegValue::Dword(0));
        let other = machine(r"software\test", "NAME", RegValue::Dword(1));
        assert_eq!(one.target(), other.target());
        assert_ne!(one, other);
    }

    #[test]
    fn effect_json() {
        let effect = machine(r"SOFTWARE\Test", "Name", RegValue::Dword(1));
        assert_eq!(
            serde_json::to_string(&effect).unwrap(),
            r#"{"kind":"reg","hive":"machine","key":"SOFTWARE\\Test","name":"Name","value":{"type":"dword","data":1}}"#
        );
        let absent = user(r"Software\Test", "Name", RegValue::Absent);
        assert!(
            serde_json::to_string(&absent)
                .unwrap()
                .ends_with(r#""value":{"type":"absent"}}"#)
        );
    }
}
