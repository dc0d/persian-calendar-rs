//! The algorithm of K. M. Borkowski, as the Go module `dc0d/persian-calendar`
//! has it, through the Julian Day Number: a count of days, where each day has
//! one integer and the next day has the next integer.
//!
//! No function here checks its arguments. Each one states the arguments that
//! it accepts, and the public constructors of the dates check them. Integer
//! division and remainder truncate toward zero, as in Go.

/// The Persian years where the pattern of leap years in cycles of 33 years
/// changes. The first is the first year of the range, and the last is the year
/// after the range.
const BREAKS: [i32; 20] = [
    -61, 9, 38, 199, 426, 686, 756, 818, 1111, 1181, 1210, 1635, 2060, 2097, 2192, 2262, 2324,
    2394, 2456, 3178,
];

/// The first Persian year of the range.
pub(crate) const FIRST_YEAR: i32 = BREAKS[0];

/// The last Persian year of the range.
pub(crate) const LAST_YEAR: i32 = BREAKS[BREAKS.len() - 1] - 1;

/// The Gregorian year and the day of March of 1 Farvardin of the Persian year
/// `year`, from -61 to 3178. 3178 is the year after the range: its 1 Farvardin
/// is the day after the last day of the range.
fn farvardin_1(year: i32) -> (i32, i32) {
    let gregorian_year = year + 621;
    let mut leap_persian = -14;
    let mut previous = BREAKS[0];
    let mut jump = 0;
    for &next in &BREAKS[1..] {
        jump = next - previous;
        if year < next {
            break;
        }
        leap_persian += jump / 33 * 8 + jump % 33 / 4;
        previous = next;
    }
    let n = year - previous;
    leap_persian += n / 33 * 8 + (n % 33 + 3) / 4;
    if jump % 33 == 4 && jump - n == 4 {
        leap_persian += 1;
    }
    let leap_gregorian = gregorian_year / 4 - (gregorian_year / 100 + 1) * 3 / 4 - 150;
    (gregorian_year, 20 + leap_persian - leap_gregorian)
}

/// The Julian Day Number of a date of the proleptic Gregorian calendar, from
/// the year 560 to 3799.
pub(crate) fn jdn_of_gregorian(year: i32, month: i32, day: i32) -> i32 {
    let jdn =
        (year + (month - 8) / 6 + 100_100) * 1461 / 4 + (153 * ((month + 9) % 12) + 2) / 5 + day
            - 34_840_408;
    jdn - (year + 100_100 + (month - 8) / 6) / 100 * 3 / 4 + 752
}

/// The date of the proleptic Gregorian calendar of a Julian Day Number of the
/// range, as (year, month, day).
pub(crate) fn gregorian_of_jdn(jdn: i32) -> (i32, i32, i32) {
    let j = 4 * jdn + 139_361_631;
    let j = j + (4 * jdn + 183_187_720) / 146_097 * 3 / 4 * 4 - 3908;
    let i = j % 1461 / 4 * 5 + 308;
    let day = i % 153 / 5 + 1;
    let month = i / 153 % 12 + 1;
    let year = j / 1461 - 100_100 + (8 - month) / 6;
    (year, month, day)
}

/// The Julian Day Number of 1 Farvardin of the Persian year `year`, from -61
/// to 3178.
fn jdn_of_farvardin_1(year: i32) -> i32 {
    let (gregorian_year, march) = farvardin_1(year);
    jdn_of_gregorian(gregorian_year, 3, march)
}

/// The Julian Day Number of a Persian date of the range.
pub(crate) fn jdn_of_persian(year: i32, month: i32, day: i32) -> i32 {
    let before = if month <= 6 {
        31 * (month - 1)
    } else {
        186 + 30 * (month - 7)
    };
    jdn_of_farvardin_1(year) + before + day - 1
}

/// The Persian date of a Julian Day Number of the range, as (year, month,
/// day).
pub(crate) fn persian_of_jdn(jdn: i32) -> (i32, i32, i32) {
    let (gregorian_year, _, _) = gregorian_of_jdn(jdn);
    let mut year = gregorian_year - 621;
    if jdn < jdn_of_farvardin_1(year) {
        year -= 1;
    }
    let k = jdn - jdn_of_farvardin_1(year);
    if k <= 185 {
        (year, 1 + k / 31, 1 + k % 31)
    } else {
        let k = k - 186;
        (year, 7 + k / 30, 1 + k % 30)
    }
}

/// Whether the Persian year `year`, from -61 to 3177, has 366 days.
pub(crate) fn is_leap(year: i32) -> bool {
    jdn_of_farvardin_1(year + 1) - jdn_of_farvardin_1(year) == 366
}
