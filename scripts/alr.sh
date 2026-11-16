#!/usr/bin/env bash
# Tests pkgs against alr (Alire). Runs directly on a host such as GitHub's ubuntu-latest runner,
# as it downloads alr, a GNAT toolchain and installs a crate globally. Do not run it on a machine
# you care about.
#
# Usage (from the repository root, with pkgs on PATH):
#   cargo build
#   PATH="$PWD/target/debug:$PATH" scripts/alr.sh
set -euo pipefail
. "$(dirname "$0")/assert.sh"

echo "### setup"
if ! command -v alr >/dev/null; then
    version=2.1.1
    dir="$(mktemp -d)"
    curl -fsSL -o "$dir/alr.zip" \
        "https://github.com/alire-project/alire/releases/download/v$version/alr-$version-bin-x86_64-linux.zip"
    unzip -q "$dir/alr.zip" -d "$dir"
    export PATH="$dir/bin:$PATH"
fi
alr -n toolchain --select gnat_native gprbuild
# A small crate with one dependency (libhello), which should not be listed.
alr -n install hello

echo "### checks"
check "alr is detected" detected alr
check "alr lists an installed crate" listed alr hello
check "alr does not list a dependency" unlisted alr libhello
check "alr finds hello" found alr hello
check "alr search without matches is empty" nothing alr zzz-no-such-crate-xyz
finish
