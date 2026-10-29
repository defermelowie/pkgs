#!/bin/sh
# Tests pkgs against apk in a clean Alpine image.
#
# Usage (from the repository root):
#   cargo build
#   podman run --rm \
#     -v ./target/debug/pkgs:/usr/local/bin/pkgs:ro,z \
#     -v ./scripts:/scripts:ro,z \
#     alpine:latest /scripts/alpine.sh
#
# Alpine uses musl, so gcompat and libgcc are installed to run the glibc-built host binary.
set -eu
. "$(dirname "$0")/assert.sh"

echo "### setup"
apk add --quiet gcompat libgcc ripgrep

echo "### checks"
check "apk is detected" detected apk
check "apk lists ripgrep" listed apk ripgrep
check "apk does not list dependencies" unlisted apk pcre2
check "apk finds ripgrep" found apk ripgrep
check "apk search without matches is empty" nothing apk zzz-no-such-package
finish
