#!/usr/bin/env bash
# Tests pkgs against snap. Runs directly on a host where snapd runs (it needs systemd, so not in
# a container), such as GitHub's ubuntu-latest runner, as it installs packages globally. Do not
# run it on a machine you care about.
#
# Usage (from the repository root, with pkgs on PATH):
#   cargo build
#   PATH="$PWD/target/debug:$PATH" scripts/snap.sh
set -euo pipefail
export PATH="$HOME/.local/bin:$PATH"
. "$(dirname "$0")/assert.sh"

echo "### setup"
# hello-world is tiny, and pulls in the `core` base snap, which should not be listed.
sudo snap install hello-world >/dev/null

echo "### checks"
check "snap is detected" detected snap
check "snap lists hello-world" listed snap hello-world
check "snap does not list system snaps" unlisted snap core
check "snap finds hello-world" found snap hello-world
check "snap search without matches is empty" nothing snap zzz-no-such-snap
finish
