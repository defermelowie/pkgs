#!/usr/bin/env bash
# Tests pkgs against dnf in a clean Fedora image.
#
# Usage (from the repository root):
#   cargo build
#   podman run --rm \
#     -v ./target/debug/pkgs:/usr/local/bin/pkgs:ro,z \
#     -v ./scripts:/scripts:ro,z \
#     fedora:latest /scripts/fedora.sh
set -euo pipefail
. "$(dirname "$0")/assert.sh"

echo "### setup"
dnf install --assumeyes --quiet jq ripgrep >/dev/null

echo "### checks"
check "dnf is detected" detected dnf
check "dnf lists jq" listed dnf jq
check "dnf lists ripgrep" listed dnf ripgrep
check "dnf does not list dependencies" unlisted dnf oniguruma
check "dnf finds ripgrep" found dnf ripgrep
check "dnf search without matches is empty" nothing dnf zzz-no-such-package
finish
