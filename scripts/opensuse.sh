#!/usr/bin/env bash
# Tests pkgs against zypper in a clean Tumbleweed image.
#
# Usage (from the repository root):
#   cargo build
#   podman run --rm \
#     -v ./target/debug/pkgs:/usr/local/bin/pkgs:ro,z \
#     -v ./scripts:/scripts:ro,z \
#     registry.opensuse.org/opensuse/tumbleweed:latest /scripts/opensuse.sh
set -euo pipefail
. "$(dirname "$0")/assert.sh"

echo "### setup"
zypper --non-interactive --quiet install ripgrep >/dev/null

echo "### checks"
check "zypper is detected" detected zypper
check "zypper lists ripgrep" listed zypper ripgrep
check "zypper does not list dependencies" unlisted zypper libpcre2-8-0
check "zypper finds ripgrep" found zypper ripgrep
check "zypper search without matches is empty" nothing zypper zzz-no-such-package
finish
