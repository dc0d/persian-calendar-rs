# Development

This guide tells a contributor which tools to install, how to run each check, how to make a change, and how to make a release.

## Tools

| Tool | Version | How to install |
| --- | --- | --- |
| git and make | any recent version | On macOS: `xcode-select --install`. |
| rustup | 1.29.3 or newer | See <https://rustup.rs>. |
| Rust | 1.99.1, with rustfmt, clippy, llvm-tools, and rust-analyzer, and the targets `wasm32-unknown-unknown`, `wasm32-wasip2`, and `wasm32v1-none` | `rust-toolchain.toml` pins it. On the first `cargo` command in the clone, rustup installs it, with its components and its targets. If `make wasm` says that a target may not be installed, run `rustup target add <target>` in the clone. |
| cargo-llvm-cov | 0.9.1 | `cargo install cargo-llvm-cov --version 0.9.1 --locked` |
| cargo-mutants | 27.1.0 | `cargo install cargo-mutants --version 27.1.0 --locked` |

Then enable the pre-commit hook, once per clone: `make hooks`. The hook runs `make ci` before each commit, and stops the commit when a check fails.

## Checks

`make ci` runs these checks, in this order. Each check is also a target of its own.

| Target | Command | Fails when |
| --- | --- | --- |
| `make rust-version` | `sed` reads `rust-version` in `Cargo.toml`, the sentence `The crate needs Rust <version> or newer.` in `README.md`, and `channel` in `rust-toolchain.toml` | One of the three has a different major or minor version, such as `1.98` and `1.99.1`, or a file has no such line. Only the major and the minor version count: `1.99` and `1.99.1` pass. `README.md` must have only these two numbers, such as `1.99`. When you change the toolchain, change `rust-version` and `README.md` too. |
| `make format-check` | `cargo fmt --all --check` | The code is not formatted. `make format` formats it. |
| `make lint` | `cargo clippy --all-targets -- -D warnings` | Clippy gives a warning, also from its `pedantic` group. |
| `make wasm` | `cargo build --lib`, with a `--target` for each of `wasm32-unknown-unknown`, `wasm32-wasip2`, and `wasm32v1-none`, after a `grep` for `extern crate` in `src/` and a comparison of `WASM_TARGETS` in the `Makefile` with `targets` in `rust-toolchain.toml` | The library does not build for one of the targets, for example because it uses `std`: `wasm32v1-none` has no `std`. Or a file of `src/` has `extern crate`, for example to use `alloc`. Or the two lists of targets do not have the same targets in the same order. |
| `make doc` | `cargo doc --no-deps --document-private-items`, with `RUSTDOCFLAGS="-D warnings"` | Rustdoc gives a warning, for example for a broken link. The docs of the private items are built too. |
| `make doctest` | `cargo test --doc` | An example of the docs or of `README.md` fails, or a `compile_fail` example compiles. |
| `make coverage` | `cargo llvm-cov --fail-under-lines 90` | A test fails, or the tests cover less than 90% of the lines. |

`make ci` passes `--locked` to cargo, so it fails when `Cargo.lock` is not current. It prints `ok   <check>` for each check that passes. At the first check that fails, it prints the output of that check, without the lines of the tests that pass, then `FAIL <check> (full output: .ci-logs/<check>.log)`, and stops with an error. `make ci CI_CHECKS=<check>` runs only that check, for example `make ci CI_CHECKS=coverage`. `cargo llvm-cov` does not run the doctests, so `make ci` runs them in `make doctest`, and each test runs once.

Two checks are not in `make ci`:

- `make mutants` runs the mutation testing. It changes the code one edit at a time, runs the tests on each change (a mutant), and fails when no test catches a mutant. `mutants.out/missed.txt` lists the missed mutants. It takes about 12 minutes. Run it after a change in `src/`.
- `make snapshots` accepts the current table of the approval test as its snapshot. Run it only when a change of the table is on purpose, and review the snapshot with `git diff`.

`make test` runs all the tests with the full output. `make coverage-html` writes an HTML report of the coverage. `make doc-open` opens the docs in a browser.

## CI

`.github/workflows/ci.yml` runs `make ci` on each pull request, on the latest Ubuntu runner of GitHub. It installs the toolchain of `rust-toolchain.toml`, with its components and its targets, and cargo-llvm-cov 0.9.1. It does not run `make mutants`. `.github/workflows/release.yml` also runs `make ci`, before it publishes a version: see [Make a release](#make-a-release).

## Make a change

1. Write an issue in `dc0d/persian-calendar-rs`, with the change and its acceptance criteria.
2. Make a branch from `main`: `feature/<short-name>` for new behavior of the crate, `fix/<short-name>` for the fix of a bug, or `chore/<short-name>` for any other change, such as the setup, the docs, or the CI.
3. Make the change, with its tests.
4. Make sure that `make ci` passes. The pre-commit hook runs it on each commit.
5. After a change in `src/`, run `make mutants`.
6. When a change of the approval table is on purpose, run `make snapshots`, and review `git diff`.
7. Open a pull request. The CI workflow must pass.
8. The owner reviews and merges the pull request.

## Make a release

Only the workflow `.github/workflows/release.yml` publishes the crate on crates.io, and only the owner starts it. Do not run `cargo publish` on your own machine, except with `--dry-run`. A published version is permanent: nobody can overwrite it.

1. Change `version` in `Cargo.toml`, and run `make check`, which writes the new version to `Cargo.lock`. Merge the change with a pull request.
2. On GitHub, open Actions, then Release, then "Run workflow". Keep the branch `main`, type the version, and start the run. The command `gh workflow run release.yml --ref main -f version=<version>` does the same.
3. Wait until the run passes.

The job "Check" fails when the run is not on `main`, when the typed version is not the version in `Cargo.toml`, when `make ci` fails, or when the dry run of `cargo publish` fails. Then the workflow publishes nothing. The job "Publish, tag, and release" publishes the version, pushes the tag `v<version>` on the published commit, and creates the GitHub release of the tag. When the tag `v<version>` is already on another commit, the job fails before it publishes.

The job "Publish, tag, and release" logs in to crates.io with [trusted publishing](https://crates.io/docs/trusted-publishing): crates.io checks the identity of the run, and gives it a token that is valid for 30 minutes. The workflow reads no stored token. In the settings of the crate on crates.io, the trusted publisher names this repository, the file `release.yml`, and the GitHub environment `release`, which only `main` can use. When you rename one of these, the login fails until the owner changes the trusted publisher. Each run logs in, also when crates.io already has the version, so such a run tests the login.

When a run fails, correct the cause, and start the workflow again with the same version. When crates.io already has the version, the workflow publishes nothing, and makes only the tag or the GitHub release that is missing. When `Cargo.toml` on `main` already has a newer version, use "Re-run failed jobs" on the failed run instead.

GitHub refuses the tag when `main` has changed a file of `.github/workflows/` since the publish. Then the error of the run gives the command that pushes the tag. Run it in your clone, and start the workflow again.

## Make variables

Set a make variable on the command line, for example `make ci CI_CHECKS=lint`.

| Variable | Default | Purpose |
| --- | --- | --- |
| `COVERAGE_MIN` | `90` | The minimum percent of lines that the tests cover. |
| `CI_CHECKS` | the seven checks | The checks that `make ci` runs. |
| `CARGO_FLAGS` | empty | More cargo flags, for example `--locked`. |
