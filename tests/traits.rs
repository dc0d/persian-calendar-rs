//! The standard traits of the public types: `Send` and `Sync`, the traits
//! of an error, `Hash`, `Display`, `From`, and the order of the dates.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, HashSet};
use std::fmt::{Debug, Display};
use std::hash::{BuildHasher, Hash, RandomState};

use persian_calendar_rs::{Error, ErrorKind, GregorianDate, PersianDate};

fn persian(year: i32, month: u8, day: u8) -> PersianDate {
    PersianDate::new(year, month, day).unwrap()
}

fn gregorian(year: i32, month: u8, day: u8) -> GregorianDate {
    GregorianDate::new(year, month, day).unwrap()
}

/// Compiles only when `T` implements `Send` and `Sync`.
fn send_and_sync<T: Send + Sync>() {}

/// Compiles only when `T` implements the traits that an error keeps.
fn error_traits<T: Clone + Debug + PartialEq + Eq + Hash + Display + core::error::Error>() {}

#[test]
fn the_public_types_are_send_and_sync() {
    send_and_sync::<Error>();
    send_and_sync::<ErrorKind>();
    send_and_sync::<PersianDate>();
    send_and_sync::<GregorianDate>();
}

#[test]
fn an_error_has_the_traits_of_an_error() {
    error_traits::<Error>();
}

#[test]
fn equal_errors_have_the_same_hash() {
    let one = PersianDate::new(1400, 12, 30).unwrap_err();
    let other = PersianDate::new(1400, 12, 30).unwrap_err();
    assert_eq!(one, other);
    let state = RandomState::new();
    assert_eq!(state.hash_one(&one), state.hash_one(&other));
    let errors: HashSet<Error> = [one, other, PersianDate::new(3178, 1, 1).unwrap_err()]
        .into_iter()
        .collect();
    assert_eq!(errors.len(), 2);
}

#[test]
fn error_kinds_are_keys_of_a_hash_set() {
    let kinds: HashSet<ErrorKind> = [
        ErrorKind::DoesNotExist,
        ErrorKind::OutOfRange,
        ErrorKind::DoesNotExist,
    ]
    .into_iter()
    .collect();
    assert_eq!(kinds.len(), 2);
}

#[test]
fn display_writes_the_year_the_month_and_the_day() {
    assert_eq!(PersianDate::FIRST.to_string(), "-0061-01-01");
    assert_eq!(PersianDate::LAST.to_string(), "3177-12-29");
    assert_eq!(GregorianDate::FIRST.to_string(), "0560-03-20");
    assert_eq!(GregorianDate::LAST.to_string(), "3799-03-19");
    assert_eq!(persian(1403, 1, 1).to_string(), "1403-01-01");
    assert_eq!(gregorian(2020, 5, 29).to_string(), "2020-05-29");
    assert_eq!(persian(0, 1, 1).to_string(), "0000-01-01");
    assert_eq!(persian(-1, 1, 1).to_string(), "-0001-01-01");
}

#[test]
fn display_pads_the_whole_date() {
    let date = persian(1403, 1, 1);
    assert_eq!(format!("[{date:>12}]"), "[  1403-01-01]");
    assert_eq!(format!("[{date:<12}]"), "[1403-01-01  ]");
    assert_eq!(format!("[{date:12}]"), "[1403-01-01  ]");
    assert_eq!(format!("[{date:*^14}]"), "[**1403-01-01**]");
    assert_eq!(format!("[{date:4}]"), "[1403-01-01]");
    assert_eq!(format!("[{date:.4}]"), "[1403]");
    assert_eq!(format!("[{:>12}]", GregorianDate::LAST), "[  3799-03-19]");
    assert_eq!(format!("[{:>12}]", PersianDate::FIRST), "[ -0061-01-01]");
}

#[test]
fn a_message_writes_a_date_as_display_does() {
    assert_eq!(
        PersianDate::new(3178, 1, 1).unwrap_err().to_string(),
        format!(
            "the Persian date 3178-01-01 is outside the supported range, {} to {}",
            PersianDate::FIRST,
            PersianDate::LAST
        )
    );
    assert_eq!(
        GregorianDate::new(560, 3, 19).unwrap_err().to_string(),
        format!(
            "the Gregorian date 0560-03-19 is outside the supported range, {} to {}",
            GregorianDate::FIRST,
            GregorianDate::LAST
        )
    );
}

#[test]
fn from_converts_a_date_to_the_other_calendar() {
    assert_eq!(
        GregorianDate::from(persian(1399, 3, 9)),
        gregorian(2020, 5, 29)
    );
    assert_eq!(
        PersianDate::from(gregorian(2020, 5, 29)),
        persian(1399, 3, 9)
    );
    let into: GregorianDate = persian(1399, 3, 9).into();
    assert_eq!(into, gregorian(2020, 5, 29));
}

#[test]
fn dates_sort_in_the_order_of_time() {
    let mut dates = [
        PersianDate::LAST,
        persian(1403, 1, 1),
        PersianDate::FIRST,
        persian(1402, 12, 29),
    ];
    dates.sort();
    assert_eq!(
        dates,
        [
            PersianDate::FIRST,
            persian(1402, 12, 29),
            persian(1403, 1, 1),
            PersianDate::LAST
        ]
    );
    let mut dates = [
        GregorianDate::LAST,
        gregorian(2024, 3, 20),
        GregorianDate::FIRST,
        gregorian(2024, 3, 19),
    ];
    dates.sort();
    assert_eq!(
        dates,
        [
            GregorianDate::FIRST,
            gregorian(2024, 3, 19),
            gregorian(2024, 3, 20),
            GregorianDate::LAST
        ]
    );
}

#[test]
fn a_date_is_a_key_of_a_btree_map() {
    let mut names = BTreeMap::new();
    names.insert(persian(1403, 1, 1), "1403");
    names.insert(PersianDate::LAST, "last");
    names.insert(PersianDate::FIRST, "first");
    assert_eq!(
        names.into_values().collect::<Vec<_>>(),
        ["first", "1403", "last"]
    );
}
