#!/usr/bin/env bash
# ------------------------------------------------------------------------------
#+ Authors: 	Ran# <ran.hash@proton.me>
#+ Created: 	2026/12/24 12:09:01.353953
#+ Revised: 	2026/12/24 12:09:01.353953
# ------------------------------------------------------------------------------

# Writes the licences of every crate and typeface inside the app, for About. Run it when a dependency changes; needs
# cargo-about (cargo install cargo-about --locked).
set -euo pipefail
cd "$(dirname "$0")/../.."

here=$PWD
out=$here/crates/ui/settings/assets/third-party-licences.txt
(cd crates/app/kartres && cargo about generate --features desktop,web,mobile -c "$here/packaging/licences/about.toml" \
  "$here/packaging/licences/about.hbs" -o "$out")
for font in Grenze Spectral; do
  printf 'The %s typeface\n\n' "$font"
  cat "crates/ui/shared/assets/fonts/OFL-$font.txt"
  printf '\n%.0s-' {1..1}
  printf -- '-%.0s' {1..79}
  echo
done >>"$out"
sed -i 's/\r$//' "$out"
