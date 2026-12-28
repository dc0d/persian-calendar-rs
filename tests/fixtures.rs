//! The fixtures of the Go module `dc0d/persian-calendar`: for each Persian year
//! from 1206 to 1498, the Gregorian date of 1 Farvardin and whether the year is
//! a leap year. `tests/data/test_cases` is a copy of its
//! `test/fixtures/test_cases`, one JSON line for each year.

#![forbid(unsafe_code)]

use std::fs;

use persian_calendar_rs::{GregorianDate, PersianDate, is_leap_year};
use serde_json::Value;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/test_cases");

/// A year, a month, and a day of a fixture, from an object with the keys
/// `Year`, `Month`, and `Day`.
fn date(value: &Value) -> (i32, u8, u8) {
    let field = |name: &str| value[name].as_i64().unwrap();
    (
        i32::try_from(field("Year")).unwrap(),
        u8::try_from(field("Month")).unwrap(),
        u8::try_from(field("Day")).unwrap(),
    )
}

#[test]
fn each_fixture_converts_both_ways_with_its_leap_year() {
    let text = fs::read_to_string(FIXTURES).unwrap();
    let mut years = Vec::new();
    let mut leap_years = 0;
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let fixture: Value = serde_json::from_str(line).unwrap();
        let (year, month, day) = date(&fixture["persian_date"]);
        let (g_year, g_month, g_day) = date(&fixture["gregorian_date"]);
        let leap = fixture
            .get("is_persian_leap")
            .is_some_and(|value| value.as_bool().unwrap());

        let persian = PersianDate::new(year, month, day).unwrap();
        let gregorian = GregorianDate::new(g_year, g_month, g_day).unwrap();
        assert_eq!(persian.to_gregorian(), gregorian, "{line}");
        assert_eq!(gregorian.to_persian(), persian, "{line}");
        assert_eq!(is_leap_year(year), Ok(leap), "{line}");

        years.push(year);
        leap_years += usize::from(leap);
    }
    assert_eq!(years, (1206..=1498).collect::<Vec<_>>());
    assert_eq!(years.len(), 293);
    assert_eq!(leap_years, 71);
}
