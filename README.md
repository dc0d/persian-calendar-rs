# persian-calendar-rs

`persian-calendar-rs` is a Rust library. It converts dates between the Persian calendar and the Gregorian calendar, and tells whether a Persian year is a leap year. It has no runtime dependencies and no unsafe code, and no input makes it panic. It is `no_std`: it uses only `core`, so it needs neither the standard library nor an allocator. It builds for the WebAssembly targets `wasm32-unknown-unknown`, `wasm32-wasip2`, and `wasm32v1-none`.

## Add the crate to a project

```sh
cargo add persian-calendar-rs
```

The crate needs Rust 1.99 or newer. Code imports it as `persian_calendar_rs`, as in the example below.

## Range

The range is the Persian years -61 to 3177: from the Persian date -0061-01-01 (Gregorian 0560-03-20) to the Persian date 3177-12-29 (Gregorian 3799-03-19). The constants `PersianDate::FIRST`, `PersianDate::LAST`, `GregorianDate::FIRST`, and `GregorianDate::LAST` are the ends of the range. The Gregorian calendar of the crate is proleptic: its leap rule also applies before 15 October 1582.

## Dates

The fields of a date are private, and each public way to get a date gives a date of the range: `new`, the constants `FIRST` and `LAST`, the conversions `to_gregorian` and `to_persian`, and `From`. So a conversion cannot fail. Dates compare in the order of time, so they sort, and they are keys of a `BTreeMap`. `Display` writes a date as `<year>-<month>-<day>`, with the year in at least four digits, such as `1403-01-01`, `0560-03-20`, or `-0061-01-01`. The text of the dates sorts in the order of time, except for two different negative years. A width of a format string pads the whole text, such as `{:>12}`. The dates, `Error`, and `ErrorKind` implement `Hash`, `Send`, and `Sync`.

## Errors

`PersianDate::new` and `GregorianDate::new` give an error for a date that does not exist, such as Persian 1400-12-30, and for a date outside the range, such as Persian 3178-01-01. `is_leap_year` gives an error for a year outside the range, such as -62. `Error::kind` tells the errors apart: `ErrorKind::DoesNotExist` or `ErrorKind::OutOfRange`. A later version can add a kind, so a `match` on `ErrorKind` needs a wildcard arm. The message of an error names the input, and writes a date in the format of `Display`. `Error` implements `core::error::Error`, which is the same trait as `std::error::Error`.

## Example

```rust
use persian_calendar_rs::{Error, ErrorKind, GregorianDate, PersianDate, is_leap_year};

fn main() -> Result<(), Error> {
    // The Persian date 1399-03-09 is the Gregorian date 2020-05-29.
    let persian = PersianDate::new(1399, 3, 9)?;
    let gregorian = persian.to_gregorian();
    assert_eq!(gregorian, GregorianDate::new(2020, 5, 29)?);
    assert_eq!(gregorian.to_persian(), persian);

    // Dates also convert with From, print with Display, and compare in the order of time.
    assert_eq!(GregorianDate::from(persian), gregorian);
    assert_eq!(persian.to_string(), "1399-03-09");
    assert!(persian < PersianDate::new(1399, 3, 10)?);

    // 1399 is a leap year. 1400 is not, so 1400-12-30 does not exist.
    assert!(is_leap_year(1399)?);
    assert!(!is_leap_year(1400)?);
    let error = PersianDate::new(1400, 12, 30).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::DoesNotExist);
    assert_eq!(error.to_string(), "the Persian date 1400-12-30 does not exist");

    // 3178 is outside the range.
    let error = PersianDate::new(3178, 1, 1).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::OutOfRange);
    Ok(())
}
```

The docs of the crate, in `src/lib.rs`, have more examples.

## Test

To run all the checks, run in the root of the repository:

```sh
make ci
```

[docs/development.md](docs/development.md) tells which tools to install and what each check does. The tests are these:

- `tests/examples.rs`: the examples of the conversions, of the leap years, of the ends of the range, and of the errors, with their kinds and their messages.
- `tests/fixtures.rs`: the fixtures of the Go module, a copy in `tests/data/test_cases`. For each Persian year from 1206 to 1498, they give the Gregorian date of 1 Farvardin and whether the year is a leap year.
- `tests/approval.rs`: an approval test, with the Gregorian date of 1 Farvardin and the leap year of each Persian year of the range in the snapshot `tests/snapshots/approval__years.snap`. The first version of the snapshot is identical to the same table from the Go module. When a change of the table is on purpose, run `make snapshots`, and review the snapshot with `git diff`.
- `tests/properties.rs`: property tests of the rules of the two calendars, on generated inputs, among them the order of two dates and of their text, and a walk over every day of the range in both calendars, which also checks `From` and the order of the days.
- `tests/traits.rs`: the standard traits of the public types: `Send` and `Sync`, the traits of an error, `Hash`, `Display`, `From`, and the order of the dates.
- The doctests: the examples of the docs of the crate and of this README.

The mutation testing changes the code one edit at a time, and checks that a test fails for each change:

```sh
make mutants
```

`make mutants` fails when no test catches a change; `mutants.out/missed.txt` lists them. `make ci` does not run it, because it builds and tests the crate once for each change. Run it after a change in `src/`.

## Sources

The algorithm is by K. M. Borkowski, "The Persian calendar for 3000 years", <http://www.astro.uni.torun.pl/~kb/Papers/EMP/PersianC-EMP.htm>.

The crate is a port of the Go module <https://github.com/dc0d/persian-calendar>, and gives its results for each day of the range. Unlike the Go module, it rejects a date that does not exist or that is outside the range, and it never panics.

The fixtures are those of that Go module. Its README says that some of them come from <https://github.com/persiancal/official-data>, from the calculations of the Geophysics Institute of the University of Tehran.

## License

MIT. See [LICENSE](LICENSE).
