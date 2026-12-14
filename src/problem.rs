//! What is wrong in a choices file.

use std::fmt;

use crate::catalogue::Row;
use crate::text::{Lang, Message};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProblemKind {
    InvalidValue,
    UnknownRow,
    UnknownPosition,
    UnknownEdition,
    Conflict { with: &'static Row },
    NoAdministrator,
    DuplicateAccount,
    SeveralAutologons,
    AutologonNotAdministrator,
    DuplicateScript,
    EmptyScript,
}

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

    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }

    #[must_use]
    pub fn kind(&self) -> ProblemKind {
        self.kind
    }

    #[must_use]
    pub fn row(&self) -> Option<&'static Row> {
        self.row
    }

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problems(Vec<Problem>);

impl Problems {
    pub(crate) fn new(problems: Vec<Problem>) -> Self {
        Self(problems)
    }

    #[allow(clippy::len_without_is_empty)]
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[must_use]
    pub fn as_slice(&self) -> &[Problem] {
        &self.0
    }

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
