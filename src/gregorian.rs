//! The date of the proleptic Gregorian calendar.

use core::fmt;

use crate::error::{Error, ErrorKind, Input};
use crate::{PersianDate, YearMonthDay, borkowski, month_or_day};

/// The first day of the range: 1 Farvardin of the Persian year -61.
pub(crate) const FIRST: (i32, u8, u8) = (560, 3, 20);

/// The last day of the range: 29 Esfand of the Persian year 3177.
pub(crate) const LAST: (i32, u8, u8) = (3799, 3, 19);

/// A date of the proleptic Gregorian calendar, from 0560-03-20 to 3799-03-19.
///
/// The leap rule of the Gregorian calendar also applies before 15 October
/// 1582: a year is a leap year when it is a multiple of 4, but not of 100,
/// unless it is a multiple of 400.
///
/// The fields of a date are private, and each public way to get a date
/// gives a day of the range: [`GregorianDate::new`] checks its input,
/// and [`GregorianDate::FIRST`], [`GregorianDate::LAST`],
/// [`PersianDate::to_gregorian`], and `From<PersianDate>` give days of
/// the range. A date cannot be written with its fields:
///
/// ```compile_fail
/// let date = persian_calendar_rs::GregorianDate { year: 2023, month: 2, day: 29 };
/// ```
///
/// Dates compare in the order of time: an earlier date is less than a
/// later date. `Display` writes a date as `<year>-<month>-<day>`, with
/// the year in four digits and the month and the day in two digits. So the
/// text of the dates sorts in the order of time. A width and an alignment
/// of a format string apply to the whole text:
///
/// ```
/// use persian_calendar_rs::GregorianDate;
///
/// let date = GregorianDate::new(2020, 5, 29)?;
/// assert_eq!(date.to_string(), "2020-05-29");
/// assert_eq!(format!("{date:>12}"), "  2020-05-29");
/// assert_eq!(GregorianDate::FIRST.to_string(), "0560-03-20");
/// assert!(GregorianDate::FIRST < date && date < GregorianDate::LAST);
/// assert!(GregorianDate::FIRST.to_string() < date.to_string());
/// # Ok::<(), persian_calendar_rs::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GregorianDate {
    // The derived `PartialOrd` and `Ord` compare the fields in this order:
    // the year, then the month, then the day. So they compare two dates in
    // the order of time. Keep this order.
    year: i32,
    month: u8,
    day: u8,
}

impl GregorianDate {
    // A bare FIRST or LAST is the constant of the module: an associated
    // constant is always written Self::FIRST.

    /// The first day of the range: 0560-03-20, which is the Persian date
    /// -0061-01-01.
    pub const FIRST: GregorianDate = GregorianDate {
        year: FIRST.0,
        month: FIRST.1,
        day: FIRST.2,
    };

    /// The last day of the range: 3799-03-19, which is the Persian date
    /// 3177-12-29.
    pub const LAST: GregorianDate = GregorianDate {
        year: LAST.0,
        month: LAST.1,
        day: LAST.2,
    };

    /// The Gregorian date of the year, the month (1 to 12), and the day (1 to
    /// 31).
    ///
    /// It gives [`ErrorKind::DoesNotExist`] when the date does not exist, such
    /// as 2021-02-30 or 2023-02-29, and [`ErrorKind::OutOfRange`] when it is
    /// outside 0560-03-20 to 3799-03-19.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, Error> {
        check(year, month, day)
            .map_err(|kind| Error::new(kind, Input::Gregorian { year, month, day }))?;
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

    /// The month, from 1 (January) to 12 (December).
    #[must_use]
    pub fn month(self) -> u8 {
        self.month
    }

    /// The day of the month, from 1 to 31.
    #[must_use]
    pub fn day(self) -> u8 {
        self.day
    }

    /// The same day in the Persian calendar.
    #[must_use]
    pub fn to_persian(self) -> PersianDate {
        let jdn =
            borkowski::jdn_of_gregorian(self.year, i32::from(self.month), i32::from(self.day));
        PersianDate::from_algorithm(borkowski::persian_of_jdn(jdn))
    }
}

impl From<GregorianDate> for PersianDate {
    /// The same day in the Persian calendar, as
    /// [`GregorianDate::to_persian`] gives it.
    fn from(date: GregorianDate) -> Self {
        date.to_persian()
    }
}

impl fmt::Display for GregorianDate {
    /// Writes the date as `<year>-<month>-<day>`, such as `2020-05-29`. A
    /// width, a fill, an alignment, and a precision of a format string apply
    /// to the whole text, as for a `str`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&YearMonthDay((self.year, self.month, self.day)), f)
    }
}

/// The checks of [`GregorianDate::new`], in their order: the kind of the error
/// of the year, the month, and the day, or `Ok` for a date of the range.
///
/// They are not in `new` because cargo-mutants makes no mutant of a function
/// named `new`.
fn check(year: i32, month: u8, day: u8) -> Result<(), ErrorKind> {
    let longest = match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    if !(1..=longest).contains(&day) {
        return Err(ErrorKind::DoesNotExist);
    }
    if !(FIRST..=LAST).contains(&(year, month, day)) {
        return Err(ErrorKind::OutOfRange);
    }
    Ok(())
}

/// Whether the year has 29 February.
fn is_leap(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
