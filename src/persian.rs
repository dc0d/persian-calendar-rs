//! The date of the Persian calendar, and its leap years.

use core::fmt;

use crate::borkowski::{self, FIRST_YEAR, LAST_YEAR};
use crate::error::{Error, ErrorKind, Input};
use crate::{GregorianDate, YearMonthDay, month_or_day};

/// The first day of the range.
pub(crate) const FIRST: (i32, u8, u8) = (FIRST_YEAR, 1, 1);

/// The last day of the range: 29 Esfand, because the last year of the range is
/// not a leap year.
pub(crate) const LAST: (i32, u8, u8) = (LAST_YEAR, 12, 29);

/// A date of the Persian calendar, from -0061-01-01 to 3177-12-29.
///
/// The months 1 to 6 (Farvardin to Shahrivar) have 31 days, the months 7 to
/// 11 (Mehr to Bahman) have 30 days, and the month 12 (Esfand) has 29 days, or
/// 30 days in a leap year.
///
/// The fields of a date are private, and each public way to get a date
/// gives a day of the range: [`PersianDate::new`] checks its input, and
/// [`PersianDate::FIRST`], [`PersianDate::LAST`],
/// [`GregorianDate::to_persian`], and `From<GregorianDate>` give days of
/// the range. A date cannot be written with its fields:
///
/// ```compile_fail
/// let date = persian_calendar_rs::PersianDate { year: 1400, month: 12, day: 30 };
/// ```
///
/// Dates compare in the order of time: an earlier date is less than a
/// later date. `Display` writes a date as `<year>-<month>-<day>`, with
/// the year in at least four digits and the month and the day in two
/// digits. A negative year starts with a minus sign before its four
/// digits. For the years 0 and later, the text of the dates sorts in the
/// order of time. For two different negative years, it does not. A width
/// and an alignment of a format string apply to the whole text:
///
/// ```
/// use persian_calendar_rs::PersianDate;
///
/// let date = PersianDate::new(1403, 1, 1)?;
/// assert_eq!(date.to_string(), "1403-01-01");
/// assert_eq!(format!("{date:>12}"), "  1403-01-01");
/// assert_eq!(PersianDate::FIRST.to_string(), "-0061-01-01");
/// assert!(PersianDate::FIRST < date && date < PersianDate::LAST);
///
/// let later = PersianDate::new(-10, 1, 1)?;
/// assert!(PersianDate::FIRST < later);
/// assert!(PersianDate::FIRST.to_string() > later.to_string());
/// # Ok::<(), persian_calendar_rs::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PersianDate {
    // The derived `PartialOrd` and `Ord` compare the fields in this order:
    // the year, then the month, then the day. So they compare two dates in
    // the order of time. Keep this order.
    year: i32,
    month: u8,
    day: u8,
}

impl PersianDate {
    // A bare FIRST or LAST is the constant of the module: an associated
    // constant is always written Self::FIRST.

    /// The first day of the range: -0061-01-01, which is the Gregorian date
    /// 0560-03-20.
    pub const FIRST: PersianDate = PersianDate {
        year: FIRST.0,
        month: FIRST.1,
        day: FIRST.2,
    };

    /// The last day of the range: 3177-12-29, which is the Gregorian date
    /// 3799-03-19.
    pub const LAST: PersianDate = PersianDate {
        year: LAST.0,
        month: LAST.1,
        day: LAST.2,
    };

    /// The Persian date of the year, the month (1 to 12), and the day (1 to 31).
    ///
    /// It gives [`ErrorKind::DoesNotExist`] when the month and the day name no
    /// day of any year, such as 1399-13-40 or 1399-07-31, or for 30 Esfand of a
    /// year that is not a leap year, such as 1400-12-30. It gives
    /// [`ErrorKind::OutOfRange`] when the year is outside -61 to 3177.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, Error> {
        check(year, month, day)
            .map_err(|kind| Error::new(kind, Input::Persian { year, month, day }))?;
        Ok(Self { year, month, day })
    }

    /// A date that the algorithm computed, with no checks.
    pub(crate) fn from_algorithm((year, month, day): (i32, i32, i32)) -> Self {
        Self {
            year,
            month: month_or_day(month),
            day: month_or_day(day),
        }
    }

    /// The year.
    #[must_use]
    pub fn year(self) -> i32 {
        self.year
    }

    /// The month, from 1 (Farvardin) to 12 (Esfand).
    #[must_use]
    pub fn month(self) -> u8 {
        self.month
    }

    /// The day of the month, from 1 to 31.
    #[must_use]
    pub fn day(self) -> u8 {
        self.day
    }

    /// The same day in the Gregorian calendar.
    #[must_use]
    pub fn to_gregorian(self) -> GregorianDate {
        let jdn = borkowski::jdn_of_persian(self.year, i32::from(self.month), i32::from(self.day));
        GregorianDate::from_algorithm(borkowski::gregorian_of_jdn(jdn))
    }
}

impl From<PersianDate> for GregorianDate {
    /// The same day in the Gregorian calendar, as
    /// [`PersianDate::to_gregorian`] gives it.
    fn from(date: PersianDate) -> Self {
        date.to_gregorian()
    }
}

impl fmt::Display for PersianDate {
    /// Writes the date as `<year>-<month>-<day>`, such as `1403-01-01`. A
    /// width, a fill, an alignment, and a precision of a format string apply
    /// to the whole text, as for a `str`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&YearMonthDay((self.year, self.month, self.day)), f)
    }
}

/// The checks of [`PersianDate::new`], in their order: the kind of the error
/// of the year, the month, and the day, or `Ok` for a date of the range.
///
/// They are not in `new` because cargo-mutants makes no mutant of a function
/// named `new`.
fn check(year: i32, month: u8, day: u8) -> Result<(), ErrorKind> {
    let longest = match month {
        1..=6 => 31,
        7..=12 => 30,
        _ => 0,
    };
    if !(1..=longest).contains(&day) {
        return Err(ErrorKind::DoesNotExist);
    }
    if !(FIRST_YEAR..=LAST_YEAR).contains(&year) {
        return Err(ErrorKind::OutOfRange);
    }
    if month == 12 && day == 30 && !borkowski::is_leap(year) {
        return Err(ErrorKind::DoesNotExist);
    }
    Ok(())
}

/// Whether the Persian year, from -61 to 3177, is a leap year: a year of 366
/// days, whose 30 Esfand exists.
///
/// It gives [`ErrorKind::OutOfRange`] for a year outside -61 to 3177.
pub fn is_leap_year(year: i32) -> Result<bool, Error> {
    if (FIRST_YEAR..=LAST_YEAR).contains(&year) {
        Ok(borkowski::is_leap(year))
    } else {
        Err(Error::new(ErrorKind::OutOfRange, Input::PersianYear(year)))
    }
}
