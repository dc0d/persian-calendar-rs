# Shortcuts for the cargo commands in CLAUDE.md. Run `make` to list them.

CARGO ?= cargo
# Extra cargo flags, for example `make test CARGO_FLAGS=--locked`.
CARGO_FLAGS ?=
# `make coverage` fails when the total line coverage (percent) is lower.
COVERAGE_MIN ?= 90
# CARGO_FLAGS with one --locked. Cargo rejects `--locked --locked`.
LOCKED_FLAGS = $(filter-out --locked,$(CARGO_FLAGS)) --locked
# LOCKED_FLAGS with one --quiet, or with no --quiet when CARGO_FLAGS asks for verbose output. Cargo rejects
# `--quiet --quiet`, and --quiet together with --verbose.
CI_FLAGS = $(filter-out --quiet -q,$(LOCKED_FLAGS)) $(if $(filter --verbose -v -vv,$(CARGO_FLAGS)),,--quiet)
# The checks of `make ci`, in order. Each one is a target of this Makefile; `make ci CI_CHECKS=lint` runs only lint.
CI_CHECKS = rust-version format-check lint wasm doc doctest coverage
# The targets of `make wasm`. rust-toolchain.toml installs the same targets, and `make wasm` fails when its list
# `targets` does not have them in the same order. wasm32v1-none has no std, so its build fails when the library uses
# std.
WASM_TARGETS = wasm32-unknown-unknown wasm32-wasip2 wasm32v1-none
# rust-version in Cargo.toml, the Rust version in README.md, and the channel in rust-toolchain.toml, each with only its
# major and minor version, such as 1.99 for 1.99.1. Each one is empty when its file has no line of this form.
RUST_VERSION = $(shell sed -nE 's/^rust-version = "([0-9]+\.[0-9]+)(\.[0-9]+)?"$$/\1/p' Cargo.toml)
README_RUST_VERSION = $(shell sed -nE 's/^The crate needs Rust ([0-9]+\.[0-9]+) or newer\..*$$/\1/p' README.md)
TOOLCHAIN_VERSION = $(shell sed -nE 's/^channel = "([0-9]+\.[0-9]+)(\.[0-9]+)?"$$/\1/p' rust-toolchain.toml)
# The directory of the output of each check of `make ci`. It is not in target: cargo keeps target out of the
# backups of macOS only when cargo makes that directory itself.
CI_LOGS = .ci-logs
# The make of each check. The recipe of ci does not name $(MAKE): make runs a line with that word also in a dry run
# (`make -n ci`), which would print `ok` for checks that did not run.
CI_MAKE = $(MAKE)
# The lines of the tests that pass, which `make ci` cuts from the output of the check that fails.
CI_PASSED = ^running [0-9]+ tests?$$|^[.i]+( [0-9]+/[0-9]+)?$$|^test result: ok

.DEFAULT_GOAL := help

.PHONY: help hooks build check test doctest snapshots mutants rust-version lint wasm format format-check doc doc-open coverage coverage-html ci clean

help: ## List the targets
	@awk 'BEGIN { FS = ":.*## " } /^[a-z][a-z-]*:.*## / { printf "  %-14s %s\n", $$1, $$2 }' $(MAKEFILE_LIST)

hooks: ## Enable the pre-commit hook in .githooks (once per clone)
	git config core.hooksPath .githooks

build: ## Build the crate (debug)
	$(CARGO) build $(CARGO_FLAGS)

check: ## Type-check the crate and its tests
	$(CARGO) check --all-targets $(CARGO_FLAGS)

test: ## Run all the tests, with the full output
	$(CARGO) test $(CARGO_FLAGS)

doctest: ## Run the doctests, the compile_fail ones and those of README.md included (cargo llvm-cov skips them)
	$(CARGO) test --doc $(CARGO_FLAGS)

# INSTA_FORCE_UPDATE also writes a snapshot whose table did not change, so its header is current too.
snapshots: ## Accept the current table of the approval test as its snapshot; review it with git diff
	INSTA_UPDATE=always INSTA_FORCE_UPDATE=1 $(CARGO) test --test approval $(CARGO_FLAGS)

# cargo-mutants copies the repository to a temporary directory, without target/ and, with --gitignore=true, without
# the files that git ignores. It tests each mutant (a change of the code) in that copy, and writes its report to
# mutants.out/ (missed.txt lists the missed mutants). It exits with 2 when a mutant is missed, and with 3 when a
# test times out, so make fails in both cases.
mutants: ## Run the mutation testing, and fail on a missed mutant (make ci does not run this; needs cargo-mutants 27.1.0)
	$(CARGO) mutants --gitignore=true

rust-version: ## Check that Cargo.toml and README.md have the major and minor version of rust-toolchain.toml
	@if [ -n "$(TOOLCHAIN_VERSION)" ] && [ "$(RUST_VERSION)" = "$(TOOLCHAIN_VERSION)" ] \
		&& [ "$(README_RUST_VERSION)" = "$(TOOLCHAIN_VERSION)" ]; then \
		echo "Cargo.toml and README.md have $(TOOLCHAIN_VERSION), the major and minor version of the channel in rust-toolchain.toml"; \
	else \
		echo "rust-version in Cargo.toml and the Rust version in README.md must have the major and minor version of the channel in rust-toolchain.toml:"; \
		echo "  Cargo.toml:          $$(grep '^rust-version' Cargo.toml)"; \
		echo "  README.md:           $$(grep -o '^The crate needs Rust [^ ]*' README.md)"; \
		echo "  rust-toolchain.toml: $$(grep '^channel' rust-toolchain.toml)"; \
		echo 'This check reads only the lines rust-version = "X.Y[.Z]" and channel = "X.Y[.Z]", with single spaces and nothing after the closing quote.'; \
		echo 'In README.md, it reads only a line that starts with: The crate needs Rust X.Y or newer.'; \
		exit 1; \
	fi

lint: ## Run clippy and fail on any warning
	$(CARGO) clippy --all-targets $(CARGO_FLAGS) -- -D warnings

# The build for wasm32v1-none fails when the library uses std, but not when it uses alloc: a library needs no
# allocator. So the grep keeps `extern crate` out of src/, and the library uses only core. grep exits with 1 when it
# finds no line, and with 2 when it fails, so only 1 passes. Then the recipe writes the line `targets = [...]` from
# WASM_TARGETS and fails when rust-toolchain.toml does not have that exact line.
wasm: ## Build the library for the WebAssembly targets, and fail when it uses std or alloc
	@grep -rnE 'extern[[:space:]]+crate' src; status=$$?; \
	if [ $$status -eq 0 ]; then echo "src/ must not have extern crate: the library uses only core"; exit 1; fi; \
	if [ $$status -ne 1 ]; then echo "grep failed on src/ with status $$status"; exit 1; fi
	@line="targets = [$$(printf '"%s", ' $(WASM_TARGETS) | sed 's/, $$//')]"; \
	if ! grep -qFx "$$line" rust-toolchain.toml; then \
		echo "WASM_TARGETS in the Makefile and targets in rust-toolchain.toml must list the same targets, in the same order:"; \
		echo "  Makefile:            WASM_TARGETS = $(WASM_TARGETS)"; \
		echo "  rust-toolchain.toml: $$(grep '^targets' rust-toolchain.toml)"; \
		exit 1; \
	fi
	$(CARGO) build --lib $(addprefix --target ,$(WASM_TARGETS)) $(CARGO_FLAGS)

format: ## Format the code
	$(CARGO) fmt --all

format-check: ## Check the format, change no files
	$(CARGO) fmt --all --check

# Cargo cannot document integration tests, so their links are not checked.
doc: ## Build the docs, private items included, and fail on any rustdoc warning
	RUSTDOCFLAGS="-D warnings" $(CARGO) doc --no-deps --document-private-items $(CARGO_FLAGS)

doc-open: ## Build the docs, private items included, and open them in a browser
	RUSTDOCFLAGS="-D warnings" $(CARGO) doc --no-deps --document-private-items --open $(CARGO_FLAGS)

coverage: ## Show a coverage summary, fail below COVERAGE_MIN (needs cargo-llvm-cov 0.9.1)
	$(CARGO) llvm-cov --fail-under-lines $(COVERAGE_MIN) $(CARGO_FLAGS)

coverage-html: ## Write an HTML coverage report (cargo prints the path)
	$(CARGO) llvm-cov --html $(CARGO_FLAGS)

# Each check is a make of its own, with its output in a log. TERM=dumb keeps the terminal colors of rustfmt out of
# the log, and -a makes grep take the log as text, whatever bytes a test prints.
ci: ## Run all checks, each test once, and print one line for each, or the output of the check that fails; the pre-commit hook and the CI workflow run this
	@mkdir -p $(CI_LOGS)
	@for check in $(CI_CHECKS); do \
		log="$(CI_LOGS)/$$check.log"; \
		if TERM=dumb $(CI_MAKE) --no-print-directory $$check CARGO_FLAGS="$(CI_FLAGS)" >"$$log" 2>&1; then \
			echo "ok   $$check"; \
		else \
			grep -aEv '$(CI_PASSED)' "$$log" | cat -s; \
			echo "FAIL $$check (full output: $$log)"; \
			exit 1; \
		fi; \
	done

# Only this crate: the target directory can be shared with other projects.
clean: ## Remove the build output of this crate, and the logs of make ci
	$(CARGO) clean --workspace
	rm -rf $(CI_LOGS)
