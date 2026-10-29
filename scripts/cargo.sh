#!/usr/bin/env bash
# Tests pkgs against cargo. Runs directly on a host where cargo is installed, such as GitHub's
# ubuntu-latest runner, as it installs packages globally. Do not run it on a machine you care
# about.
#
# Usage (from the repository root, with pkgs on PATH):
#   cargo build
#   PATH="$PWD/target/debug:$PATH" scripts/cargo.sh
set -euo pipefail
export PATH="$HOME/.local/bin:$PATH"
. "$(dirname "$0")/assert.sh"

echo "### setup"
# A local crate, so no crates.io download or compilation of dependencies is needed.
crate="$(mktemp -d)/pkgs-test-crate"
cargo new --quiet --bin "$crate"
cargo install --quiet --path "$crate"

echo "### checks"
check "cargo is detected" detected cargo
check "cargo lists an installed crate" listed cargo pkgs-test-crate
check "cargo finds serde" found cargo serde
check "cargo search without matches is empty" nothing cargo zzz-no-such-crate-xyz
finish
