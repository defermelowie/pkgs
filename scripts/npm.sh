#!/usr/bin/env bash
# Tests pkgs against npm. Runs directly on a host where npm is installed, such as GitHub's
# ubuntu-latest runner, as it installs packages globally. Do not run it on a machine you care
# about.
#
# Usage (from the repository root, with pkgs on PATH):
#   cargo build
#   PATH="$PWD/target/debug:$PATH" scripts/npm.sh
set -euo pipefail
export PATH="$HOME/.local/bin:$PATH"
. "$(dirname "$0")/assert.sh"

echo "### setup"
npm install --global --loglevel=error typescript @vue/cli-service >/dev/null

echo "### checks"
check "npm is detected" detected npm
check "npm lists typescript" listed npm typescript
check "npm lists a scoped package" listed npm @vue/cli-service
check "npm does not list the bundled npm" unlisted npm npm
check "npm finds typescript" found npm typescript
finish
