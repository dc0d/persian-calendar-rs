//! The examples of the conversions, of the leap years, of the ends of the
//! range, and of the errors, with their kinds and their messages.

#![forbid(unsafe_code)]

use persian_calendar_rs::{Error, ErrorKind, GregorianDate, PersianDate, is_leap_year};

fn persian(year: i32, month: u8, day: u8) -> PersianDate {
    PersianDate::new(year, month, day).unwrap()
}

fn gregorian(year: i32, month: u8, day: u8) -> GregorianDate {
    GregorianDate::new(year, month, day).unwrap()
}

fn persian_error(year: i32, month: u8, day: u8) -> Error {
    PersianDate::new(year, month, day).unwrap_err()
}

fn gregorian_error(year: i32, month: u8, day: u8) -> Error {
    GregorianDate::new(year, month, day).unwrap_err()
}

#[test]
fn persian_1399_03_09_is_gregorian_2020_05_29() {
    assert_eq!(persian(1399, 3, 9).to_gregorian(), gregorian(2020, 5, 29));
    assert_eq!(gregorian(2020, 5, 29).to_persian(), persian(1399, 3, 9));
}

#[test]
fn leap_years() {
    assert_eq!(is_leap_year(1399), Ok(true));
    assert_eq!(is_leap_year(1400), Ok(false));
}

#[test]
fn the_first_day_of_the_range_converts_both_ways() {
    assert_eq!(persian(-61, 1, 1).to_gregorian(), gregorian(560, 3, 20));
    assert_eq!(gregorian(560, 3, 20).to_persian(), persian(-61, 1, 1));
}

#[test]
fn the_last_day_of_the_range_converts_both_ways() {
    assert_eq!(persian(3177, 12, 29).to_gregorian(), gregorian(3799, 3, 19));
    assert_eq!(gregorian(3799, 3, 19).to_persian(), persian(3177, 12, 29));
}

#[test]
fn the_ends_of_the_range_are_constants() {
    assert_eq!(PersianDate::FIRST, persian(-61, 1, 1));
    assert_eq!(PersianDate::LAST, persian(3177, 12, 29));
    assert_eq!(GregorianDate::FIRST, gregorian(560, 3, 20));
    assert_eq!(GregorianDate::LAST, gregorian(3799, 3, 19));
    assert_eq!(PersianDate::FIRST.to_gregorian(), GregorianDate::FIRST);
    assert_eq!(PersianDate::LAST.to_gregorian(), GregorianDate::LAST);
}

#[test]
fn the_first_and_the_last_year_of_the_range_have_a_leap_year() {
    assert_eq!(is_leap_year(-61), Ok(true));
    assert_eq!(is_leap_year(3177), Ok(false));
}

#[test]
fn persian_dates_that_do_not_exist() {
    for (year, month, day) in [
        (1399, 13, 40),
        (1399, 0, 1),
        (1399, 1, 0),
        (1400, 12, 30),
        (1399, 1, 32),
        (1399, 7, 31),
    ] {
        let error = persian_error(year, month, day);
        assert_eq!(
            error.kind(),
            ErrorKind::DoesNotExist,
            "{year}-{month}-{day}"
        );
    }
}

#[test]
fn a_persian_month_that_no_year_has_does_not_exist_outside_the_range() {
    assert_eq!(persian_error(3178, 13, 1).kind(), ErrorKind::DoesNotExist);
    assert_eq!(persian_error(-62, 1, 32).kind(), ErrorKind::DoesNotExist);
}

#[test]
fn gregorian_dates_that_do_not_exist() {
    for (year, month, day) in [
        (2021, 2, 30),
        (2021, 13, 1),
        (2021, 0, 1),
        (2021, 1, 0),
        (2021, 4, 31),
        (2023, 2, 29),
        (1900, 2, 29),
    ] {
        let error = gregorian_error(year, month, day);
        assert_eq!(
            error.kind(),
            ErrorKind::DoesNotExist,
            "{year}-{month}-{day}"
        );
    }
}

#[test]
fn a_gregorian_date_that_does_not_exist_outside_the_range() {
    assert_eq!(gregorian_error(3800, 2, 29).kind(), ErrorKind::DoesNotExist);
}

#[test]
fn dates_at_the_end_of_a_month() {
    assert_eq!(persian(1399, 12, 30).day(), 30);
    assert_eq!(gregorian(2024, 2, 29).day(), 29);
    assert_eq!(gregorian(2000, 2, 29).day(), 29);
}

#[test]
fn dates_outside_the_range() {
    assert_eq!(persian_error(-62, 12, 29).kind(), ErrorKind::OutOfRange);
    assert_eq!(persian_error(3178, 1, 1).kind(), ErrorKind::OutOfRange);
    assert_eq!(gregorian_error(560, 3, 19).kind(), ErrorKind::OutOfRange);
    assert_eq!(gregorian_error(3799, 3, 20).kind(), ErrorKind::OutOfRange);
}

#[test]
fn leap_years_outside_the_range() {
    assert_eq!(is_leap_year(-62).unwrap_err().kind(), ErrorKind::OutOfRange);
    assert_eq!(
        is_leap_year(3178).unwrap_err().kind(),
        ErrorKind::OutOfRange
    );
}

#[test]
fn getters() {
    let date = persian(1399, 3, 9);
    assert_eq!((date.year(), date.month(), date.day()), (1399, 3, 9));
    let date = gregorian(2020, 5, 29);
    assert_eq!((date.year(), date.month(), date.day()), (2020, 5, 29));
}

#[test]
fn messages() {
    assert_eq!(
        persian_error(1400, 12, 30).to_string(),
        "the Persian date 1400-12-30 does not exist"
    );
    assert_eq!(
        gregorian_error(2023, 2, 29).to_string(),
        "the Gregorian date 2023-02-29 does not exist"
    );
    assert_eq!(
        persian_error(3178, 1, 1).to_string(),
        "the Persian date 3178-01-01 is outside the supported range, -0061-01-01 to 3177-12-29"
    );
    assert_eq!(
        gregorian_error(560, 3, 19).to_string(),
        "the Gregorian date 0560-03-19 is outside the supported range, 0560-03-20 to 3799-03-19"
    );
    assert_eq!(
        is_leap_year(3178).unwrap_err().to_string(),
        "the Persian year 3178 is outside the supported range, -61 to 3177"
    );
}

#[test]
fn messages_name_the_input_as_it_is() {
    assert_eq!(
        persian_error(1399, 13, 140).to_string(),
        "the Persian date 1399-13-140 does not exist"
    );
    assert_eq!(
        gregorian_error(-5, 0, 1).to_string(),
        "the Gregorian date -0005-00-01 does not exist"
    );
    assert_eq!(
        persian_error(i32::MIN, u8::MAX, u8::MAX).to_string(),
        "the Persian date -2147483648-255-255 does not exist"
    );
}

#[test]
fn an_error_is_a_std_error() {
    let error: Box<dyn std::error::Error> = Box::new(persian_error(1400, 12, 30));
    assert_eq!(
        error.to_string(),
        "the Persian date 1400-12-30 does not exist"
    );
}
