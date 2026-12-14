#!/usr/bin/env bash
# Give the installers their release names. cargo-packager names the NSIS .exe and the .deb after the
# main binary (mambocord-installer_<version>_x64-setup.exe, mambocord-installer_<version>_amd64.deb)
# and cargo-generate-rpm writes mambocord-<version>-1.x86_64.rpm; users get MamboCord_<version>_...
# like the .dmg, which already uses the product name. The updater looks for exactly these names
# (`mambocord_installer::update::asset_name`). Run after packaging; idempotent.
# Usage: bash scripts/package/name-files.sh [dir]   (default: target/packages)
set -euo pipefail
cd "${1:-target/packages}"
shopt -s nullglob
for f in mambocord-installer_*.exe mambocord-installer_*.dmg mambocord-installer_*.deb; do
  mv -f -- "$f" "MamboCord_${f#mambocord-installer_}"
  echo "MamboCord_${f#mambocord-installer_}"
done
for f in mambocord-*-*.x86_64.rpm; do
  v=${f#mambocord-}
  v=${v%-*.x86_64.rpm}
  mv -f -- "$f" "MamboCord_${v}_x86_64.rpm"
  echo "MamboCord_${v}_x86_64.rpm"
done
