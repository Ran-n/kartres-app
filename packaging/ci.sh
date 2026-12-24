#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/23 07:49:44.644817
#+ Revised: 	2026/12/24 03:21:15.872746
# ------------------------------------------------------------------------------

# Every check CI runs, runnable on this PC: `bash packaging/ci.sh` for all, or one part: scripts, rust, web.
set -euo pipefail
cd "$(dirname "$0")/.."

rust() {
  cargo fmt --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo clippy -p kartres --features desktop -- -D warnings
  cargo clippy -p kartres --features web --target wasm32-unknown-unknown -- -D warnings
  cargo test --workspace
  cargo audit  # known vulnerabilities in Cargo.lock; cargo install cargo-audit --version 0.22.2 --locked
}

scripts() {
  uvx ruff@0.14.9 check packaging tests
  uvx ruff@0.14.9 format --check packaging tests
}

web() {
  (cd crates/app/kartres && dx build --platform web)
  # Playwright's own browser: starting the installed Edge from a script crashes Windows 10
  uv run --no-project --with playwright playwright install --only-shell chromium
  uv run --no-project --with playwright python -I tests/web/flow.py target/dx/kartres/debug/web/public "$@"
}

case "${1:-all}" in
  all) scripts; rust; web ;;
  scripts) scripts ;;
  rust) rust ;;
  web) shift; web "$@" ;;
  *) echo "unknown part: $1 (scripts, rust, web)" >&2; exit 2 ;;
esac
