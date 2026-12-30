# CI sets this for every job. A local gate that does not deny warnings cannot
# reproduce a CI failure.
export RUSTFLAGS := "-D warnings"

default: ci

# Everything CI gates on, runnable locally.
ci: test lint purity deny parity report-test desk-test site

# Check the tools the recipes need.
doctor:
    #!/usr/bin/env bash
    set -uo pipefail
    for tool in cargo rustup just cargo-deny node npm zola uv; do
        if command -v "$tool" >/dev/null; then echo "ok       $tool"; else echo "missing  $tool"; fi
    done
    rustup toolchain list | grep -q '^1.88.0' && echo "ok       rust 1.88.0 (MSRV)" || echo "missing  rustup toolchain install 1.88.0"
    rustup target list --installed | grep -q wasm32-unknown-unknown && echo "ok       wasm32-unknown-unknown" || echo "missing  rustup target add wasm32-unknown-unknown"

test:
    cargo test --workspace --locked
    cargo +1.88.0 test --workspace --locked

lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --locked --all-targets -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked

fmt:
    cargo fmt --all

# The module inside a report, built anew. Commit it with the change that made it necessary.
wasm:
    RUSTFLAGS="-D warnings -C target-feature=+simd128" cargo build -p gridplan-wasm --locked --profile wasm --target wasm32-unknown-unknown
    cp target/wasm32-unknown-unknown/wasm/gridplan_wasm.wasm crates/gridplan/report/gridplan.wasm

# Write the reports the browser tests open.
[private]
reports:
    cargo build -p gridplan --release --locked
    node web/report/make.mjs "$PWD/target/release/gridplan"

# The module in the repository judges as the program does.
parity: reports
    node tools/gridplan-wasm/parity.mjs crates/gridplan/report/gridplan.wasm web/report/reports web/report/reports/outcome.json web/report/reports/asked.json

# The report in a browser: offline, accessible, the same numbers.
report-test: reports
    cd web/report && npm ci --silent && npm run check && npx playwright test report.spec area.spec

# The desk of gridpland, built anew. Commit it with the change that made it necessary.
desk:
    cd web/desk && npm ci --silent && npm run generate && npm run check && npm run build

# The desk in a browser, against the real service. The committed build must be the one of the source.
desk-test: reports desk
    git diff --exit-code --stat -- web/desk/dist web/desk/src/schema.ts
    test -z "$(git ls-files --others --exclude-standard web/desk/dist)" || echo "note: web/desk/dist is not committed yet"
    cargo build -p gridpland --release --locked
    cd web/desk && npm test

# The pictures of README and site, after a change to a page.
shots: reports
    cargo build -p gridpland --release --locked
    node web/report/shots.mjs "$PWD/site" "$PWD/target/release/gridpland"

# Peaks of measured homes, the yardstick of the tests in home.rs. Downloads 1.4 GB once; not part of the gate.
homes folder="target/wpuq":
    uv run --script tools/checks/homes.py {{folder}}

# The six low-voltage grids of SimBench, answered from their tables and from pandapower's file. Needs the network once; not part of the gate.
grids folder="target/simbench":
    cargo build -p gridplan --release --locked
    uv run --script tools/checks/grids.py "$PWD/target/release/gridplan" {{folder}}

# The core opens no file, reads no clock and no environment.
purity:
    #!/usr/bin/env bash
    set -uo pipefail
    if grep -rnE 'SystemTime|Instant::now|std::(fs|env|net|process)' crates/gridplan-core/src; then
        echo "the core reached for the outside world" >&2; exit 1
    fi

# Licences, advisories, sources (deny.toml).
deny:
    cargo deny check

# The demonstration's report and area, and the schemas, put into the site.
[private]
site-files: reports
    cp web/report/reports/study.html site/static/demo.html
    rm -rf site/static/area && mkdir site/static/area && cp web/report/reports/Musterstadt/*.html site/static/area/
    rm -rf site/static/schemas && mkdir -p site/static/schemas/events && cp -R crates/gridplan-events/schemas/v1 site/static/schemas/events/v1

# The documentation built and checked: its links, size and accessibility.
site: site-files
    cd site && zola check --skip-external-links && zola build
    cd web/report && npm ci --silent && npx playwright test site

# The documentation on this machine, opened in the browser and rebuilt on every change. Ctrl-C stops it.
serve port="1111": site-files
    cd site && zola serve --open --port {{port}}
