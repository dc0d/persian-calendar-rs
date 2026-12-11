//! The standard traits of the public types: `Send` and `Sync`, the traits
//! of an error, `Hash`, `Display`, `From`, and the order of the dates.

#![forbid(unsafe_code)]

use std::collections::HashSet;
use std::fmt::{Debug, Display};
use std::hash::{BuildHasher, Hash, RandomState};

use persian_calendar::{Error, ErrorKind, GregorianDate, PersianDate};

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
