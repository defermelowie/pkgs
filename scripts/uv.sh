#!/usr/bin/env bash
# Tests pkgs against uv. Runs directly on a host where pipx is installed (uv is installed
# through it), such as GitHub's ubuntu-latest runner, as it installs packages globally. Do not
# run it on a machine you care about.
#
# Usage (from the repository root, with pkgs on PATH):
#   cargo build
#   PATH="$PWD/target/debug:$PATH" scripts/uv.sh
set -euo pipefail
export PATH="$HOME/.local/bin:$PATH"
. "$(dirname "$0")/assert.sh"

echo "### setup"
pipx install --quiet uv >/dev/null
uv tool install --quiet ruff >/dev/null

echo "### checks"
check "uv is detected" detected uv
check "uv lists ruff" listed uv ruff
check "uv search is skipped as unsupported" nothing uv ruff
finish
