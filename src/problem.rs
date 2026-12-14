//! What is wrong in a choices file.

use std::fmt;

use crate::catalogue::Row;
use crate::text::{Lang, Message};

/// The kind of a problem: what to react to in a program without reading the message.
///
/// ```
/// use autounattend::{Config, Draft, ProblemKind, position};
///
/// let mut draft = Draft::default();
/// draft.set("no-such-row", position::ON);
/// let problems = Config::try_from(&draft).unwrap_err();
/// assert_eq!(problems.as_slice()[0].kind(), ProblemKind::UnknownRow);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProblemKind {
    /// A value does not have the expected shape: language, keyboard, time zone, PC name, product key,
    /// account name, program or script name.
    InvalidValue,
    /// The id designates no catalogue row.
    UnknownRow,
    /// The row exists, but does not have this position.
    UnknownPosition,
    /// The id designates no Windows edition.
    UnknownEdition,
    /// Two chosen rows want two different states for the same thing.
    Conflict {
        /// The other row, which this one contradicts.
        with: &'static Row,
    },
    /// Local accounts are declared, but none is an administrator.
    NoAdministrator,
    /// Two accounts have the same name.
    DuplicateAccount,
    /// Several accounts ask for automatic logon.
    SeveralAutologons,
    /// The account logged on automatically has no administrator rights, while programs or scripts
    /// must run in its session.
    AutologonNotAdministrator,
    /// Two scripts have the same name and the same language.
    DuplicateScript,
    /// A script has no content.
    EmptyScript,
}

/// A problem: where it is in the choices, its kind, and what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    field: String,
    kind: ProblemKind,
    row: Option<&'static Row>,
    message: Message,
}

impl Problem {
    pub(crate) fn new(field: impl Into<String>, kind: ProblemKind, message: Message) -> Self {
        Self {
            field: field.into(),
            kind,
            row: None,
            message,
        }
    }

    pub(crate) fn about(mut self, row: &'static Row) -> Self {
        self.row = Some(row);
        self
    }

    /// The place in the choices concerned, such as `install.accounts[0].name` or `choices.paint`.
    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }

    /// The kind of the problem.
    #[must_use]
    pub fn kind(&self) -> ProblemKind {
        self.kind
    }

    /// The catalogue row the problem concerns, if it concerns one.
    ///
    /// ```
    /// use autounattend::{Config, Draft};
    ///
    /// let mut draft = Draft::default();
    /// draft.set("paint", "no-such-position");
    /// let problems = Config::try_from(&draft).unwrap_err();
    /// assert_eq!(problems.as_slice()[0].row().unwrap().id, "paint");
    /// ```
    #[must_use]
    pub fn row(&self) -> Option<&'static Row> {
        self.row
    }

    /// What is wrong, in plain words.
    #[must_use]
    pub fn message(&self, lang: Lang) -> &str {
        self.message.get(lang)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.message.get(Lang::En))
    }
}

/// All the problems of a choices file, returned at once.
///
/// This is the only error of the step from [`Draft`](crate::Draft) to [`Config`](crate::Config): once
/// the choices are accepted, nothing can fail anymore.
///
/// ```
/// use autounattend::{Config, Draft};
///
/// let mut draft = Draft::default();
/// draft.install.computer_name = "name too long for a PC".into();
/// draft.choices.insert("no-such-row".into(), "on".into());
///
/// let problems = Config::try_from(&draft).unwrap_err();
/// assert_eq!(problems.len(), 2);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problems(Vec<Problem>);

impl Problems {
    pub(crate) fn new(problems: Vec<Problem>) -> Self {
        Self(problems)
    }

    /// The number of problems; never zero.
    #[allow(clippy::len_without_is_empty)]
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// The problems, in the order of the choices.
    #[must_use]
    pub fn as_slice(&self) -> &[Problem] {
        &self.0
    }

    /// The problems, in the order of the choices.
    pub fn iter(&self) -> std::slice::Iter<'_, Problem> {
        self.0.iter()
    }
}

impl<'a> IntoIterator for &'a Problems {
    type Item = &'a Problem;
    type IntoIter = std::slice::Iter<'a, Problem>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl IntoIterator for Problems {
    type Item = Problem;
    type IntoIter = std::vec::IntoIter<Problem>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl fmt::Display for Problems {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (rank, problem) in self.0.iter().enumerate() {
            if rank > 0 {
                writeln!(f)?;
            }
            write!(f, "{problem}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Problem {}

impl std::error::Error for Problems {}
