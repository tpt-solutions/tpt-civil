# Task runner for tpt-civil. Install just (https://just.systems), then run `just` to list tasks.
# Every recipe is also a plain command; the README and CONTRIBUTING.md give them.

default:
    @just --list

# The checks CI runs: format, lint, tests, and every bundled profile.
check:
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    just profiles

# Build everything: the libraries, the apps, the helper tool, the server, the MCP server.
build:
    cargo build --workspace

# Every bundled profile must pass `civil profile check`.
profiles:
    #!/usr/bin/env bash
    set -euo pipefail
    for app in retaining-wall road bridge drainage water-supply dam-culvert tunnel airfield port; do
      cargo run -q -p tpt-civil -- profile check "apps/tpt-civil-$app/data/reference-nz.toml" --app "$app"
      cargo run -q -p tpt-civil -- profile check "apps/tpt-civil-$app/data/generic-si.toml" --app "$app"
    done

# Regenerate the golden outputs (only when a change is intended; say why in the issue).
golden:
    TPT_UPDATE_GOLDEN=1 cargo test --workspace

# Regenerate every report in examples/output/.
examples:
    tools/regenerate-examples.sh

# Build the release binaries and the tarball the release workflow would make, for this platform.
release-dry-run:
    cargo test --workspace
    cargo build --release --workspace --bins
    rm -rf dist && mkdir -p dist/local
    cp target/release/* dist/local/ 2>/dev/null || true
    cp README.md dist/local/ && cp -r examples dist/local/
    cd dist && tar -czf tpt-civil-local.tar.gz local
    @echo "wrote dist/tpt-civil-local.tar.gz"

# The static web page with the WebAssembly model, in dist/pages/.
pages:
    tools/build-pages.sh
