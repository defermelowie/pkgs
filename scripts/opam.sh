#!/usr/bin/env bash
# Tests pkgs against opam. Runs directly on a host where apt and sudo are available, such as
# GitHub's ubuntu-latest runner, as it installs packages globally. Do not run it on a machine
# you care about.
#
# Usage (from the repository root, with pkgs on PATH):
#   cargo build
#   PATH="$PWD/target/debug:$PATH" scripts/opam.sh
set -euo pipefail
export PATH="$HOME/.local/bin:$PATH"
. "$(dirname "$0")/assert.sh"

echo "### setup"
export OPAMYES=1
sudo apt-get update -qq
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends opam ocaml >/dev/null
# A switch using the system OCaml, so no compiler has to be built.
opam init --quiet --bare --disable-sandboxing --no-setup >/dev/null
opam switch create --quiet default ocaml-system >/dev/null
opam install --quiet seq >/dev/null

echo "### checks"
check "opam is detected" detected opam
check "opam lists seq" listed opam seq
check "opam does not list dependencies" unlisted opam ocaml-config
check "opam finds seq" found opam seq
check "opam search without matches is empty" nothing opam zzz-no-such-package
finish
