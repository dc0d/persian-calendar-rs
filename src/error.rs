//! The error of a date or of a Persian year.

use core::fmt;

use crate::borkowski::{FIRST_YEAR, LAST_YEAR};
use crate::{YearMonthDay, gregorian, persian};

/// The kind of an [`Error`]: what a caller can act on.
///
/// A later version can add a kind. So a `match` on a kind outside this
/// crate needs a wildcard arm:
///
/// ```
/// use persian_calendar_rs::ErrorKind;
///
/// fn advice(kind: ErrorKind) -> &'static str {
///     match kind {
///         ErrorKind::DoesNotExist => "check the month and the day",
///         ErrorKind::OutOfRange => "use a date of the range",
///         _ => "read the message of the error",
///     }
/// }
/// assert_eq!(advice(ErrorKind::OutOfRange), "use a date of the range");
/// ```
///
/// Without the wildcard arm, the `match` does not compile:
///
/// ```compile_fail
/// use persian_calendar_rs::ErrorKind;
///
/// fn advice(kind: ErrorKind) -> &'static str {
///     match kind {
///         ErrorKind::DoesNotExist => "check the month and the day",
///         ErrorKind::OutOfRange => "use a date of the range",
///     }
/// }
/// assert_eq!(advice(ErrorKind::OutOfRange), "use a date of the range");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// The year, the month, and the day name no day of their calendar, such as
    /// the Persian date 1400-12-30 or the Gregorian date 2023-02-29.
    DoesNotExist,
    /// The date, or the Persian year, is outside the supported range: the
    /// Persian years -61 to 3177, which are the Gregorian dates 0560-03-20 to
    /// 3799-03-19.
    OutOfRange,
}

/// An error of a date or of a Persian year. Its message names the input, and
/// [`Error::kind`] tells what is wrong with it.
///
/// An error is not `Copy`. To use an error again after a move, clone it:
///
/// ```
/// let error = persian_calendar_rs::PersianDate::new(1400, 12, 30).unwrap_err();
/// let other = error.clone();
/// assert_eq!(error, other);
/// ```
///
/// A use after a move does not compile:
///
/// ```compile_fail
/// let error = persian_calendar_rs::PersianDate::new(1400, 12, 30).unwrap_err();
/// let other = error;
/// assert_eq!(error, other);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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
                write!(f, "the Persian date {}", YearMonthDay((year, month, day)))?;
            }
            Input::Gregorian { year, month, day } => {
                write!(f, "the Gregorian date {}", YearMonthDay((year, month, day)))?;
            }
            Input::PersianYear(year) => write!(f, "the Persian year {year}")?,
        }
        match self.kind {
            ErrorKind::DoesNotExist => f.write_str(" does not exist"),
            ErrorKind::OutOfRange => {
                f.write_str(" is outside the supported range, ")?;
                match self.input {
                    Input::Persian { .. } => {
                        write!(
                            f,
                            "{} to {}",
                            YearMonthDay(persian::FIRST),
                            YearMonthDay(persian::LAST)
                        )
                    }
                    Input::Gregorian { .. } => {
                        write!(
                            f,
                            "{} to {}",
                            YearMonthDay(gregorian::FIRST),
                            YearMonthDay(gregorian::LAST)
                        )
                    }
                    Input::PersianYear(_) => write!(f, "{FIRST_YEAR} to {LAST_YEAR}"),
                }
            }
        }
    }
}

impl core::error::Error for Error {}

/// The input of an error, for its message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Input {
    Persian { year: i32, month: u8, day: u8 },
    Gregorian { year: i32, month: u8, day: u8 },
    PersianYear(i32),
}
