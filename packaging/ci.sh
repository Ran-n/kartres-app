#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/23 07:49:44.644817
#+ Revised: 	2026/12/23 16:27:03.872310
# ------------------------------------------------------------------------------

# Every check CI runs, runnable on this PC: `bash packaging/ci.sh` for all, or one part: rust, web.
set -euo pipefail
cd "$(dirname "$0")/.."

rust() {
  cargo fmt --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo clippy -p kartres --features desktop -- -D warnings
  cargo clippy -p kartres --features web --target wasm32-unknown-unknown -- -D warnings
  cargo test --workspace
}

web() {
  (cd crates/app/kartres && dx build --platform web)
  # Playwright's own browser: starting the installed Edge from a script crashes Windows 10
  uv run --no-project --with playwright playwright install --only-shell chromium
  uv run --no-project --with playwright python -I tests/web/flow.py target/dx/kartres/debug/web/public "$@"
}

case "${1:-all}" in
  all) rust; web ;;
  rust) rust ;;
  web) shift; web "$@" ;;
  *) echo "unknown part: $1 (rust, web)" >&2; exit 2 ;;
esac
