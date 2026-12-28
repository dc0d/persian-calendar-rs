//! The approval test of the range: for each Persian year from -61 to 3177, the
//! Gregorian date of its 1 Farvardin and whether it is a leap year, one line
//! for each year, as `<year> <Gregorian year>-<MM>-<DD> <leap|common>`.
//!
//! The first version of the snapshot `tests/snapshots/approval__years.snap` is
//! identical to the same table from the Go module `dc0d/persian-calendar`,
//! which this crate ports. A change in any line fails the test. `make
//! snapshots` accepts the current table; `git diff` shows what changed.

#![forbid(unsafe_code)]

use persian_calendar_rs::{Error, PersianDate, is_leap_year};

#[test]
fn years() -> Result<(), Error> {
    let mut lines = Vec::new();
    for year in -61..=3177 {
        let g = PersianDate::new(year, 1, 1)?.to_gregorian();
        let kind = if is_leap_year(year)? {
            "leap"
        } else {
            "common"
        };
        lines.push(format!(
            "{year} {}-{:02}-{:02} {kind}",
            g.year(),
            g.month(),
            g.day()
        ));
    }
    let table = lines.join("\n");
    insta::with_settings!({ omit_expression => true }, {
        insta::assert_snapshot!("years", table);
    });
    Ok(())
}
