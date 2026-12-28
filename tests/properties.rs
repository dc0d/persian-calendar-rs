//! The rules of the two calendars, checked on generated inputs, and a walk
//! over every day of the range.
//!
//! 1. A date converts to the other calendar and back to the same date.
//! 2. The day after a Persian date converts to the day after its Gregorian
//!    date.
//! 3. A Persian year is a leap year if and only if it has 366 days, that is,
//!    if its 30 Esfand exists.
//! 4. Each year, month, and day gives a date or an error, and never a panic.
//! 5. Two dates compare in the same order in both calendars: the order
//!    of time.
//! 6. The text of two Gregorian dates, and of two Persian dates of the
//!    years 0 and later, sorts in the order of time.
//!
//! The next day of a date comes only from `new`, as a caller would find
//! it. The walk over every day of the range also checks `From`, and that
//! each day is greater than the day before it in both calendars. So,
//! with the conversions of each day, it proves rule 5 for each two days
//! of the range.

#![forbid(unsafe_code)]

use persian_calendar_rs::{GregorianDate, PersianDate, is_leap_year};
use proptest::prelude::*;

/// The days of the range, in each calendar.
const DAYS: usize = 1_183_020;

/// The first and the last Persian year of the range.
const PERSIAN_YEARS: std::ops::RangeInclusive<i32> = -61..=3177;

/// The Gregorian years that have days of the range.
const GREGORIAN_YEARS: std::ops::RangeInclusive<i32> = 560..=3799;

fn persian(year: i32, month: u8, day: u8) -> PersianDate {
    PersianDate::new(year, month, day).unwrap()
}

fn gregorian(year: i32, month: u8, day: u8) -> GregorianDate {
    GregorianDate::new(year, month, day).unwrap()
}

/// The day after a Persian date, or `None` after the last day of the range.
fn next_persian(date: PersianDate) -> Option<PersianDate> {
    let (year, month, day) = (date.year(), date.month(), date.day());
    PersianDate::new(year, month, day + 1)
        .or_else(|_| PersianDate::new(year, month + 1, 1))
        .or_else(|_| PersianDate::new(year + 1, 1, 1))
        .ok()
}

/// The day after a Gregorian date, or `None` after the last day of the range.
fn next_gregorian(date: GregorianDate) -> Option<GregorianDate> {
    let (year, month, day) = (date.year(), date.month(), date.day());
    GregorianDate::new(year, month, day + 1)
        .or_else(|_| GregorianDate::new(year, month + 1, 1))
        .or_else(|_| GregorianDate::new(year + 1, 1, 1))
        .ok()
}

#[test]
fn each_day_of_the_range_converts_both_ways() {
    let mut p = persian(-61, 1, 1);
    let mut g = gregorian(560, 3, 20);
    for step in 1..=DAYS {
        assert_eq!(p.to_gregorian(), g, "{p:?}");
        assert_eq!(g.to_persian(), p, "{g:?}");
        assert_eq!(GregorianDate::from(p), g, "{p:?}");
        assert_eq!(PersianDate::from(g), p, "{g:?}");
        if step < DAYS {
            let (before_p, before_g) = (p, g);
            p = next_persian(p).unwrap_or_else(|| panic!("no day after {p:?}"));
            g = next_gregorian(g).unwrap_or_else(|| panic!("no day after {g:?}"));
            assert!(before_p < p, "{before_p:?} {p:?}");
            assert!(before_g < g, "{before_g:?} {g:?}");
        }
    }
    assert_eq!(p, persian(3177, 12, 29));
    assert_eq!(g, gregorian(3799, 3, 19));
    assert_eq!(next_persian(p), None);
    assert_eq!(next_gregorian(g), None);
}

/// A Persian date of the range: any date, the first or the last day of the
/// range, the last day of a month, 30 Esfand of a leap year, or 29 Esfand of a
/// common year.
fn persian_date() -> impl Strategy<Value = PersianDate> {
    prop_oneof![
        6 => (PERSIAN_YEARS, 1..=12u8, 1..=31u8)
            .prop_filter_map("not a date", |(y, m, d)| PersianDate::new(y, m, d).ok()),
        1 => Just(persian(-61, 1, 1)),
        1 => Just(persian(3177, 12, 29)),
        1 => (PERSIAN_YEARS, 1..=12u8).prop_map(|(y, m)| {
            (29..=31).rev().find_map(|d| PersianDate::new(y, m, d).ok()).unwrap()
        }),
        1 => PERSIAN_YEARS.prop_filter_map("a common year", |y| PersianDate::new(y, 12, 30).ok()),
        1 => PERSIAN_YEARS.prop_filter_map("a leap year", |y| {
            (!is_leap_year(y).unwrap()).then(|| persian(y, 12, 29))
        }),
    ]
}

/// A Gregorian date of the range: any date, the first or the last day of the
/// range, the last day of a month, or 29 February of a leap year.
fn gregorian_date() -> impl Strategy<Value = GregorianDate> {
    prop_oneof![
        6 => (GREGORIAN_YEARS, 1..=12u8, 1..=31u8)
            .prop_filter_map("not a date", |(y, m, d)| GregorianDate::new(y, m, d).ok()),
        1 => Just(gregorian(560, 3, 20)),
        1 => Just(gregorian(3799, 3, 19)),
        1 => (GREGORIAN_YEARS, 1..=12u8).prop_filter_map("outside the range", |(y, m)| {
            (28..=31).rev().find_map(|d| GregorianDate::new(y, m, d).ok())
        }),
        1 => GREGORIAN_YEARS
            .prop_filter_map("no 29 February in the range", |y| GregorianDate::new(y, 2, 29).ok()),
    ]
}

/// A year, a month, and a day that need not be a date: any values, 30 Esfand
/// or 29 February of any year of the range, a year near the range or at the
/// ends of `i32`, or a date just outside the range.
fn raw_input() -> impl Strategy<Value = (i32, u8, u8)> {
    let near = prop_oneof![
        -161..=-62i32,
        3178..=3277i32,
        460..=559i32,
        3800..=3899i32,
        Just(i32::MIN),
        Just(i32::MAX),
    ];
    prop_oneof![
        any::<(i32, u8, u8)>(),
        PERSIAN_YEARS.prop_map(|y| (y, 12, 30)),
        GREGORIAN_YEARS.prop_map(|y| (y, 2, 29)),
        (near, 0..=13u8, 0..=32u8),
        prop_oneof![
            Just((-62, 12, 29)),
            Just((3178, 1, 1)),
            Just((560, 3, 19)),
            Just((3799, 3, 20)),
        ],
    ]
}

proptest! {
    /// Rule 1, from the Persian calendar.
    #[test]
    fn a_persian_date_converts_back(p in persian_date()) {
        prop_assert_eq!(p.to_gregorian().to_persian(), p);
    }

    /// Rule 1, from the Gregorian calendar.
    #[test]
    fn a_gregorian_date_converts_back(g in gregorian_date()) {
        prop_assert_eq!(g.to_persian().to_gregorian(), g);
    }

    /// Rule 5, from the Persian calendar.
    #[test]
    fn two_persian_dates_compare_as_their_gregorian_dates(
        a in persian_date(),
        b in persian_date()
    ) {
        prop_assert_eq!(a.cmp(&b), a.to_gregorian().cmp(&b.to_gregorian()));
    }

    /// Rule 5, from the Gregorian calendar.
    #[test]
    fn two_gregorian_dates_compare_as_their_persian_dates(
        a in gregorian_date(),
        b in gregorian_date()
    ) {
        prop_assert_eq!(a.cmp(&b), a.to_persian().cmp(&b.to_persian()));
    }

    /// Rule 6, for the Gregorian calendar.
    #[test]
    fn the_text_of_two_gregorian_dates_sorts_in_the_order_of_time(
        a in gregorian_date(),
        b in gregorian_date()
    ) {
        prop_assert_eq!(a.to_string().cmp(&b.to_string()), a.cmp(&b));
    }

    /// Rule 6, for the Persian calendar.
    #[test]
    fn the_text_of_two_persian_dates_of_the_years_0_and_later_sorts_in_the_order_of_time(
        a in persian_date(),
        b in persian_date()
    ) {
        prop_assume!(a.year() >= 0 && b.year() >= 0);
        prop_assert_eq!(a.to_string().cmp(&b.to_string()), a.cmp(&b));
    }

    /// Rule 2. After the last day of the range, both sides are `None`.
    #[test]
    fn the_next_day_converts_to_the_next_day(p in persian_date()) {
        prop_assert_eq!(
            next_persian(p).map(PersianDate::to_gregorian),
            next_gregorian(p.to_gregorian())
        );
    }

    /// Rule 3. The second check counts the days of the year through the
    /// conversions: in a leap year, the day after 29 Esfand is 30 Esfand of
    /// the same year. For 3177, the day after 29 Esfand is outside the range.
    #[test]
    fn a_leap_year_has_366_days(
        year in prop_oneof![PERSIAN_YEARS, Just(-61), Just(3177)]
    ) {
        let leap = is_leap_year(year).unwrap();
        prop_assert_eq!(leap, PersianDate::new(year, 12, 30).is_ok());
        let after = next_gregorian(persian(year, 12, 29).to_gregorian())
            .map(GregorianDate::to_persian);
        prop_assert_eq!(
            leap,
            after.is_some_and(|p| p.year() == year && p.month() == 12 && p.day() == 30)
        );
    }

    /// Rule 4. A panic fails the property, so it also proves that no input
    /// panics.
    #[test]
    fn each_input_gives_a_date_or_an_error((year, month, day) in raw_input()) {
        if let Ok(date) = PersianDate::new(year, month, day) {
            prop_assert_eq!((date.year(), date.month(), date.day()), (year, month, day));
        }
        if let Ok(date) = GregorianDate::new(year, month, day) {
            prop_assert_eq!((date.year(), date.month(), date.day()), (year, month, day));
        }
        prop_assert_eq!(is_leap_year(year).is_ok(), PERSIAN_YEARS.contains(&year));
    }
}
