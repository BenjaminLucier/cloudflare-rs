msrv := `sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml`

# List the recipes.
default:
    @just --list

# Everything CI checks, except semver-checks, which compares with the release on crates.io.
check: lint test
    cargo fmt --all --check
    cargo hack check --workspace --feature-powerset --locked
    cargo +{{ msrv }} check --all-features --locked
    RUSTDOCFLAGS="--cfg docsrs -D warnings" cargo +nightly doc --no-deps --all-features --locked
    cargo publish --dry-run --locked --allow-dirty
    cargo deny --locked check
    zizmor .github/workflows

# Format the code.
fmt:
    cargo fmt --all

# Lint and type-check.
lint:
    cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

# Run every offline test, doc tests included.
test:
    cargo nextest run --workspace --all-features --locked
    cargo test --doc --workspace --all-features --locked
