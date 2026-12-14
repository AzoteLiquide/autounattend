#![forbid(unsafe_code)]

mod catalogue;
mod config;
mod draft;
mod effect;
mod generate;
mod install;
mod lists;
mod manifest;
mod problem;
mod text;
mod types;
mod unattend;

pub use catalogue::{Position, Row, RowKind, Screen, Tab, catalogue, position, row};
pub use config::Config;
pub use draft::{
    AccountDraft, Bypass, Counts, Disk, Draft, Firmware, InstallDraft, LicenseDraft, Moment, ScriptDraft, ScriptKind,
};
pub use effect::{Effect, Hive, RegValue, ServiceStart, Source, TaskState};
pub use generate::generate;
pub use lists::{Edition, Entry, edition, editions, keyboards, languages, time_zones};
pub use problem::{Problem, ProblemKind, Problems};
pub use text::{Lang, Text};
pub use types::{AccountName, Arch, ComputerName, InvalidValue, Keyboard, Language, ProductKey, ProgramId, TimeZone};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
