# persian-calendar-rs

This repository holds the Rust library crate `persian-calendar-rs`. The crate converts dates between the Persian calendar and the proleptic Gregorian calendar for the Persian years -61 to 3177, and tells whether a Persian year is a leap year. `README.md` tells what the crate does, with an example.

## Layout

The crate is at the root of the repository. There is no workspace.

- `Cargo.toml`: the metadata of the crate, its dev-dependencies, its lints, and the files of its package (`include`).
- `src/lib.rs`: the docs of the crate, with its examples, and its five public items: `PersianDate`, `GregorianDate`, `is_leap_year`, `Error`, and `ErrorKind`. The modules are private. It also holds `YearMonthDay`, the one private writer of a date as text, which the `Display` of the dates and the messages of the errors share.
- `src/persian.rs`: `PersianDate` and `is_leap_year`.
- `src/gregorian.rs`: `GregorianDate`.
- `src/error.rs`: `Error`, `ErrorKind`, and the messages of the errors.
- `src/borkowski.rs`: the algorithm of K. M. Borkowski, through the Julian Day Number. Its functions check no argument; the constructors of the dates check them.
- `tests/`: the tests. `README.md` tells what each file checks. `tests/data/test_cases` holds the fixtures of the Go module, and `tests/snapshots/approval__years.snap` the approval snapshot.
- `Makefile`: the commands. `make` lists them.
- `rust-toolchain.toml`: the Rust toolchain, its components, and the WebAssembly targets of `make wasm`.
- `.githooks/pre-commit`: the pre-commit hook, which runs `make ci`.
- `.github/workflows/ci.yml`: the workflow that runs `make ci` on each pull request.
- `.github/workflows/release.yml`: the workflow that publishes a version on crates.io, pushes its tag, and creates its GitHub release. The owner starts it by hand.
- `docs/development.md`: the tools to install, the checks, the steps of a change, and the steps of a release.

## Commands

- All checks: `make ci`. It runs the check of `rust-version` (`make rust-version`), the format check (`make format-check`), clippy (`make lint`), the build for the WebAssembly targets (`make wasm`), the docs with the private items (`make doc`), the doctests (`make doctest`), and the other tests under coverage (`make coverage`). It prints `ok   <check>` for each check that passes. At the first check that fails, it prints the output of that check, without the lines of the tests that pass, then `FAIL <check> (full output: .ci-logs/<check>.log)`, and stops with an error. Read the log only when the printed output is not enough. `make ci CI_CHECKS=<check>` runs only that check.
- The tests, with the full output: `make test`.
- Format the code: `make format`.
- Accept the approval snapshot: `make snapshots`, then review it with `git diff`.
- The mutation testing: `make mutants`. It fails when no test catches a mutant (a change of the code); `mutants.out/missed.txt` lists the missed mutants. It takes about 12 minutes, so `make ci` does not run it. Run it after a change in `src/`.
- The docs in a browser: `make doc-open`. An HTML report of the coverage: `make coverage-html`.
- Enable the pre-commit hook, once per clone: `make hooks`.

Coverage needs `cargo-llvm-cov` 0.9.1, and the mutation testing needs `cargo-mutants` 27.1.0. `docs/development.md` tells how to install them. rustup installs the toolchain of `rust-toolchain.toml`, with its components and its targets, on the first `cargo` command.

## Rules

- Every change goes through a pull request. Do not commit to `main`.
- Name every branch `<type>/<short-name>`: `feature/` for new behavior of the crate, `fix/` for the fix of a bug, and `chore/` for any other change, such as the setup, the docs, or the CI. For example `fix/leap-year-message`.
- The crate has no runtime dependencies. Only `[dev-dependencies]` has crates.
- The library uses only `core`, not `std` or `alloc`: `#![no_std]` is in `src/lib.rs`, and no file of `src/` has `extern crate`. `make wasm` checks it. Its build for `wasm32v1-none`, which has no `std`, fails when the library uses `std`, and its `grep` fails on `extern crate`. `WASM_TARGETS` in the `Makefile` and `targets` in `rust-toolchain.toml` list the same targets, in the same order, and `make wasm` fails when they differ. So the categories `no-std` and `no-std::no-alloc` of `Cargo.toml` stay true.
- `#![forbid(unsafe_code)]` is in `src/lib.rs` and in each file of `tests/`.
- The lints are in `[lints]` of `Cargo.toml`: the `pedantic` group of clippy. `make lint` fails on any warning.
- The tests cover at least 90% of the lines. `COVERAGE_MIN` in the `Makefile` sets the limit.
- `make mutants` finds no missed mutant. cargo-mutants makes no mutant of a function named `new`, so the checks of `PersianDate::new` and `GregorianDate::new` are in a private function `check`.
- `ErrorKind` stays `#[non_exhaustive]`, and `Error` stays without `Copy`, so a later version can add a kind, or add to an error, without a break for callers. `Error` implements `Clone`, `PartialEq`, `Eq`, and `Hash`, and `tests/traits.rs` checks it, so what a later version adds to an error must implement them too. The fields of a date stay in the order `year`, `month`, `day`: the derived `PartialOrd` and `Ord` compare them in that order.
- The results of the conversions change only when an issue asks for it. The approval snapshot and the fixtures catch a change.
- Each action that a workflow uses from outside this repository is pinned to a full commit SHA, with its version in a comment.
- Only `.github/workflows/release.yml` publishes the crate, and only the owner starts it. Do not run `cargo publish` without `--dry-run`. The trusted publisher of the crate on crates.io names this file and the GitHub environment `release`, so do not rename them.
- The version of the crate is in `Cargo.toml`. Change it only when the owner asks.
- `rust-version` in `Cargo.toml` and the sentence `The crate needs Rust <version> or newer.` in `README.md` have the major and minor version of the channel in `rust-toolchain.toml`, such as `1.99` for `1.99.1`. A change of the toolchain changes all three. `make rust-version` checks it.
- Docs, doc comments, and messages use plain English: short sentences, simple tenses, and one word for one thing. An error message names the input.
- The title of a commit or of a pull request is one sentence in the imperative that tells what the change does.

## The approval snapshot

`tests/approval.rs` compares the Gregorian date of 1 Farvardin and the leap year of each Persian year from -61 to 3177 with `tests/snapshots/approval__years.snap`. The first version of the snapshot is identical to the same table from the Go module that the crate ports. A change of any line fails the test. To accept a change on purpose, run `make snapshots`, read `git diff`, and commit the snapshot in the pull request of the change.
