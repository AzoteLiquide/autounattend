//! Generates an `autounattend.xml` answer file for Windows 11.
//!
//! ```
//! use autounattend::{Config, Draft, generate, position};
//!
//! let mut draft = Draft::default();
//! draft.install.language = "fr-FR".into();
//! draft.install.computer_name = "PC-LIVING".into();
//! draft.set("file-extensions", position::ON);
//!
//! let config = Config::try_from(&draft)?;
//! let xml = generate(&config);
//! assert!(xml.contains("<ComputerName>PC-LIVING</ComputerName>"));
//! # Ok::<(), autounattend::Problems>(())
//! ```
//!
//! [`Draft`] holds the raw choices, and it can also be read from JSON. [`Config::try_from`] checks
//! them and returns all the problems at once in [`Problems`]; after that, [`generate`] can no
//! longer fail.
//!
//! [`catalogue`] lists the available settings with what is needed to display them, and [`row`]
//! finds one by its identifier. [`languages`], [`keyboards`], [`time_zones`] and [`editions`] give
//! the values accepted by the installation.
//!
//! Enums marked `#[non_exhaustive]` may gain variants in a minor version.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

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
