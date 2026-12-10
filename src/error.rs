//! The error of a date or of a Persian year.

use std::fmt;

use crate::borkowski::{FIRST_YEAR, LAST_YEAR};
use crate::{gregorian, persian};

/// The kind of an [`Error`]: what a caller can act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// The year, the month, and the day name no day of their calendar, such as
    /// the Persian date 1400-12-30 or the Gregorian date 2023-02-29.
    DoesNotExist,
    /// The date, or the Persian year, is outside the supported range: the
    /// Persian years -61 to 3177, which are the Gregorian dates 560-03-20 to
    /// 3799-03-19.
    OutOfRange,
}

/// An error of a date or of a Persian year. Its message names the input, and
/// [`Error::kind`] tells what is wrong with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error {
    kind: ErrorKind,
    input: Input,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, input: Input) -> Self {
        Self { kind, input }
    }

    /// The kind of the error.
    #[must_use]
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.input {
            Input::Persian { year, month, day } => {
                write!(f, "the Persian date {}", Date((year, month, day)))?;
            }
            Input::Gregorian { year, month, day } => {
                write!(f, "the Gregorian date {}", Date((year, month, day)))?;
            }
            Input::PersianYear(year) => write!(f, "the Persian year {year}")?,
        }
        match self.kind {
            ErrorKind::DoesNotExist => f.write_str(" does not exist"),
            ErrorKind::OutOfRange => {
                f.write_str(" is outside the supported range, ")?;
                match self.input {
                    Input::Persian { .. } => {
                        write!(f, "{} to {}", Date(persian::FIRST), Date(persian::LAST))
                    }
                    Input::Gregorian { .. } => {
                        write!(f, "{} to {}", Date(gregorian::FIRST), Date(gregorian::LAST))
                    }
                    Input::PersianYear(_) => write!(f, "{FIRST_YEAR} to {LAST_YEAR}"),
                }
            }
        }
    }
}

impl std::error::Error for Error {}

/// The input of an error, for its message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Input {
    Persian { year: i32, month: u8, day: u8 },
    Gregorian { year: i32, month: u8, day: u8 },
    PersianYear(i32),
}

/// A year, a month, and a day in a message: `<year>-<month>-<day>`, with the
/// month and the day in at least two digits.
struct Date((i32, u8, u8));

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = self.0;
        write!(f, "{year}-{month:02}-{day:02}")
    }
}
