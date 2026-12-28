# List the available development commands.
default:
    @just --list

alias check := fast

# Run the pinned runner and the repository's authoritative fast gate.
fast:
    nix develop --no-write-lock-file -c bash scripts/runner fast

# Check working-tree Rust with Bazel: rustfmt, Clippy and all tests, incrementally.
rust:
    nix develop --no-write-lock-file -c bazel test //...

# Inspect the fast plan without running checks.
plan:
    nix develop --no-write-lock-file -c bash scripts/runner fast --plan

# Refresh the Bazel lockfiles after a change to Cargo.lock or MODULE.bazel.
repin:
    nix develop --no-write-lock-file -c env CARGO_BAZEL_REPIN=1 bazel build --lockfile_mode=update //...

# Format only owned Rust, Nix, helper and recipe sources.
fmt:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo fmt --all
    mapfile -d '' -t nix_files < <(git ls-files --cached --others --exclude-standard -z -- '*.nix')
    nix fmt --no-write-lock-file -- "${nix_files[@]}"
    ruff format --no-cache scripts/check-semgrep-tests.py
    just --fmt

# Check Rust formatting only.
rust-fmt-check:
    cargo fmt --all -- --check

# Check formatting without changing source files.
fmt-check: rust-fmt-check
    #!/usr/bin/env bash
    set -euo pipefail
    mapfile -d '' -t nix_files < <(git ls-files --cached --others --exclude-standard -z -- '*.nix')
    nix fmt --no-write-lock-file -- --check "${nix_files[@]}"
    ruff format --check --no-cache scripts/check-semgrep-tests.py
    just --fmt --check

# Run Rust linting with warnings denied.
lint:
    cargo clippy --locked --all-targets -- -D warnings

# Run the native unit and integration contracts.
test:
    cargo test --locked

# Build both packaged binaries without creating result links or installing them.
build:
    nix build --no-link --max-jobs 1 --cores 2 --no-write-lock-file .#project-check .#project-docs
