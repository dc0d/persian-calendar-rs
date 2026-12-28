//! Conversion of dates between the Persian calendar and the
//! Gregorian calendar, and the leap years of the Persian calendar.
//!
//! The supported range is the Persian years -61 to 3177: from the Persian date
//! -0061-01-01, which is the Gregorian date 0560-03-20, to the Persian date
//! 3177-12-29, which is the Gregorian date 3799-03-19. The Gregorian calendar
//! of this crate is proleptic: its leap rule also applies before 15 October
//! 1582, when the Gregorian calendar started. [`PersianDate::FIRST`],
//! [`PersianDate::LAST`], [`GregorianDate::FIRST`], and
//! [`GregorianDate::LAST`] are the ends of the range.
//!
//! The fields of a [`PersianDate`] and of a [`GregorianDate`] are private,
//! and each public way to get a date gives a date of the range. `new` gives
//! an [`Error`] for a date that does not exist or that is outside the range.
//! The constants `FIRST` and `LAST`, the conversions
//! [`PersianDate::to_gregorian`] and [`GregorianDate::to_persian`], and
//! `From` give dates of the range. So a conversion cannot fail.
//! [`is_leap_year`] tells whether a Persian year of the range is a leap year:
//! a year of 366 days, whose last day is 30 Esfand.
//!
//! The dates compare in the order of time, so they sort, and they are keys
//! of a `BTreeMap`. `Display` writes a date as `<year>-<month>-<day>`, with
//! the year in at least four digits, such as `1403-01-01` or `-0061-01-01`,
//! and a width of a format string pads the whole text. The messages of the
//! errors write a date in the same format. The dates, [`Error`], and
//! [`ErrorKind`] implement `Hash`, `Send`, and `Sync`.
//!
//! The crate is `no_std`: it uses only `core`, so it needs neither the
//! standard library nor an allocator. It builds for the WebAssembly targets
//! `wasm32-unknown-unknown`, `wasm32-wasip2`, and `wasm32v1-none`. [`Error`]
//! implements `core::error::Error`, which is the same trait as
//! `std::error::Error`.
//!
//! [`Error::kind`] tells the errors apart. A later version can add a kind,
//! so a `match` on an [`ErrorKind`] needs a wildcard arm. The kinds are:
//!
//! - [`ErrorKind::DoesNotExist`]: the year, the month, and the day name no day
//!   of their calendar, for example the Persian date 1399-13-40, or 1400-12-30
//!   (1400 is not a leap year), or the Gregorian date 2023-02-29.
//! - [`ErrorKind::OutOfRange`]: the date, or the Persian year, is outside the
//!   supported range, for example the Persian date 3178-01-01, the Gregorian
//!   date 0560-03-19, or the Persian year -62.
//!
//! A month or a day that no year of the calendar has, such as the Persian month
//! 13, makes a date that does not exist, also in a year outside the range.
//!
//! # Examples
//!
//! The Persian date 1399-03-09 is the Gregorian date 2020-05-29:
//!
//! ```
//! use persian_calendar_rs::{GregorianDate, PersianDate};
//!
//! let gregorian = PersianDate::new(1399, 3, 9)?.to_gregorian();
//! assert_eq!(gregorian, GregorianDate::new(2020, 5, 29)?);
//! # Ok::<(), persian_calendar_rs::Error>(())
//! ```
//!
//! The Gregorian date 2020-05-29 is the Persian date 1399-03-09:
//!
//! ```
//! use persian_calendar_rs::{GregorianDate, PersianDate};
//!
//! let persian = GregorianDate::new(2020, 5, 29)?.to_persian();
//! assert_eq!(persian, PersianDate::new(1399, 3, 9)?);
//! # Ok::<(), persian_calendar_rs::Error>(())
//! ```
//!
//! A date converts with `From`, prints with `Display`, and compares in the
//! order of time:
//!
//! ```
//! use persian_calendar_rs::{GregorianDate, PersianDate};
//!
//! let persian = PersianDate::new(1399, 3, 9)?;
//! let gregorian = GregorianDate::from(persian);
//! assert_eq!(gregorian.to_string(), "2020-05-29");
//! assert_eq!(PersianDate::from(gregorian), persian);
//! assert!(PersianDate::FIRST < persian);
//! # Ok::<(), persian_calendar_rs::Error>(())
//! ```
//!
//! The Persian year 1399 is a leap year:
//!
//! ```
//! assert!(persian_calendar_rs::is_leap_year(1399)?);
//! # Ok::<(), persian_calendar_rs::Error>(())
//! ```
//!
//! # Sources
//!
//! The algorithm is by K. M. Borkowski, "The Persian calendar for 3000 years",
//! <http://www.astro.uni.torun.pl/~kb/Papers/EMP/PersianC-EMP.htm>. It uses the
//! times of the spring equinox from AD 622 to AD 3800, from the analytical
//! theory of the motion of the Earth around the Sun.
//!
//! This crate is a port of the Go module
//! <https://github.com/dc0d/persian-calendar>, and gives its results for each
//! day of the range. Unlike the Go module, it rejects a date that does not
//! exist or that is outside the range, and it never panics.
//!
//! The tests use the fixtures of that Go module: the Gregorian date of 1
//! Farvardin and the leap year of each Persian year from 1206 to 1498. The
//! README of the Go module says that some of them come from
//! <https://github.com/persiancal/official-data>, from the calculations of the
//! Geophysics Institute of the University of Tehran.

#![no_std]
#![forbid(unsafe_code)]

use core::fmt::{self, Write as _};

mod borkowski;
mod error;
mod gregorian;
mod persian;

pub use error::{Error, ErrorKind};
pub use gregorian::GregorianDate;
pub use persian::{PersianDate, is_leap_year};

/// The examples of `README.md`, which `cargo test --doc` runs as doctests.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;

/// A year, a month, and a day as text: `<year>-<month>-<day>`, with the
/// year in at least four digits and the month and the day in at least two
/// digits, such as `1403-01-01` or `0560-03-20`. A negative year starts with
/// a minus sign before its four digits, such as `-0061-01-01`. The `Display`
/// of [`PersianDate`] and of [`GregorianDate`], and the messages of the
/// errors, write a date with it, so all of them write a date in one format.
/// The values need not name a day: an error writes its input as it is, such
/// as `1399-13-140`.
///
/// For the years 0 to 9999, the text sorts in the order of time. For two
/// different negative years it does not: `-0010-01-01` comes before
/// `-0061-01-01` as text.
///
/// A width, a fill, an alignment, and a precision of a format string apply
/// to the whole text, as for a `str`: `{:>12}` gives `  1403-01-01`. So
/// `fmt` first writes the text to a [`Text`], then calls
/// [`fmt::Formatter::pad`].
struct YearMonthDay((i32, u8, u8));

impl fmt::Display for YearMonthDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = self.0;
        // `{year:04}` counts the minus sign as one of the four places, and
        // writes -61 as `-061`. So the sign goes on its own before the four
        // digits.
        let sign = if year < 0 { "-" } else { "" };
        let digits = year.unsigned_abs();
        let mut text = Text::default();
        write!(text, "{sign}{digits:04}-{month:02}-{day:02}")?;
        f.pad(text.as_str()?)
    }
}

/// The text of a [`YearMonthDay`], in a buffer on the stack, so that its
/// `fmt` needs no `String`.
#[derive(Default)]
struct Text {
    bytes: [u8; TEXT_CAPACITY],
    len: usize,
}

/// The length of the longest text of a [`YearMonthDay`]: a minus sign and
/// ten digits of the year, two hyphens, and three digits each of the month
/// and the day, as in `-2147483648-255-255`.
const TEXT_CAPACITY: usize = 19;

impl Text {
    /// The text written so far.
    fn as_str(&self) -> Result<&str, fmt::Error> {
        core::str::from_utf8(&self.bytes[..self.len]).map_err(|_| fmt::Error)
    }
}

impl fmt::Write for Text {
    /// Adds `s` to the text, or gives an error when it does not fit.
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.len + s.len();
        self.bytes
            .get_mut(self.len..end)
            .ok_or(fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// A month or a day that the algorithm computed, as a `u8`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the algorithm gives a month from 1 to 12 and a day from 1 to 31"
)]
fn month_or_day(value: i32) -> u8 {
    value as u8
}
