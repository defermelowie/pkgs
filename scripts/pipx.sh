#!/usr/bin/env bash
# Tests pkgs against pipx. Runs directly on a host where pipx is installed, such as GitHub's
# ubuntu-latest runner, as it installs packages globally. Do not run it on a machine you care
# about.
#
# Usage (from the repository root, with pkgs on PATH):
#   cargo build
#   PATH="$PWD/target/debug:$PATH" scripts/pipx.sh
set -euo pipefail
export PATH="$HOME/.local/bin:$PATH"
. "$(dirname "$0")/assert.sh"

echo "### setup"
pipx install --quiet pycowsay >/dev/null

echo "### checks"
check "pipx is detected" detected pipx
check "pipx lists pycowsay" listed pipx pycowsay
check "pipx search is skipped as unsupported" nothing pipx pycowsay
finish
