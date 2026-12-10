# CI sets this for every job. A local gate that does not deny warnings cannot
# reproduce a CI failure.
export RUSTFLAGS := "-D warnings"

default: ci

# Everything CI gates on, runnable locally.
ci: test lint deny

# Check the tools the recipes need.
doctor:
    #!/usr/bin/env bash
    set -uo pipefail
    for tool in cargo rustup just cargo-deny; do
        if command -v "$tool" >/dev/null; then echo "ok       $tool"; else echo "missing  $tool"; fi
    done
    rustup toolchain list | grep -q '^1.88.0' && echo "ok       rust 1.88.0 (MSRV)" || echo "missing  rustup toolchain install 1.88.0"

test:
    cargo test --workspace --locked
    cargo +1.88.0 test --workspace --locked

lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --locked --all-targets -- -D warnings

fmt:
    cargo fmt --all

# Licences, advisories, sources (deny.toml).
deny:
    cargo deny check
