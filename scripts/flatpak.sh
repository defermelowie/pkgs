#!/usr/bin/env bash
# Tests pkgs against flatpak. Runs directly on a host where apt and sudo are available, such as
# GitHub's ubuntu-latest runner, as it installs packages globally. Do not run it on a machine
# you care about.
#
# Usage (from the repository root, with pkgs on PATH):
#   cargo build
#   PATH="$PWD/target/debug:$PATH" scripts/flatpak.sh
set -euo pipefail
export PATH="$HOME/.local/bin:$PATH"
. "$(dirname "$0")/assert.sh"

echo "### setup"
sudo apt-get update -qq
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends flatpak >/dev/null
# No apps, as even a small one needs a runtime of hundreds of MB, but a remote so search has data.
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo

echo "### checks"
check "flatpak is detected" detected flatpak
check "flatpak list succeeds without apps" unlisted flatpak org.mozilla.firefox
check "flatpak finds firefox" found flatpak org.mozilla.firefox
check "flatpak search without matches is empty" nothing flatpak zzz-no-such-app
finish
