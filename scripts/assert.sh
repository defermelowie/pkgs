# Checks shared by the integration test scripts (POSIX sh, sourced rather than executed).
#
# Each `check` prints `ok` or `FAIL`; `finish` exits with 1 if any check failed. The
# checks only assert facts that stay stable across image updates (presence, exit codes),
# not exact output such as versions.

failures=0

# check DESCRIPTION COMMAND...: runs COMMAND and reports whether it succeeded.
check() {
    description=$1
    shift
    if "$@"; then
        echo "ok   $description"
    else
        echo "FAIL $description"
        failures=$((failures + 1))
    fi
}

# finish: prints a summary and exits with 1 if any check failed.
finish() {
    if [ "$failures" -gt 0 ]; then
        echo "$failures check(s) failed"
        exit 1
    fi
    echo "all checks passed"
}

# The helpers below only use shell builtins, as images may lack tools like awk.

# row MANAGER PACKAGE [MIN_COLUMNS]: stdin has a table row for PACKAGE of MANAGER.
# Exits with 0 if found and 1 if not.
row() {
    while read -r manager package rest; do
        if [ "$manager" = "$1" ] && [ "$package" = "$2" ]; then
            if [ "${3:-2}" -lt 3 ] || [ -n "$rest" ]; then
                return 0
            fi
        fi
    done
    return 1
}

# detected MANAGER: `pkgs managers` marks MANAGER as found.
detected() {
    pkgs managers | (
        while read -r mark manager rest; do
            if [ "$mark" = "●" ] && [ "$manager" = "$1" ]; then
                exit 0
            fi
        done
        exit 1
    )
}

# listed MANAGER PACKAGE: `pkgs list` shows PACKAGE with a version.
listed() {
    pkgs -m "$1" list | row "$1" "$2" 3
}

# unlisted MANAGER PACKAGE: `pkgs list` succeeds without showing PACKAGE.
unlisted() {
    out=$(pkgs -m "$1" list) || return 1
    printf '%s\n' "$out" | row "$1" "$2"
    [ $? -eq 1 ]
}

# found MANAGER PACKAGE: `pkgs search PACKAGE` returns PACKAGE.
found() {
    pkgs -m "$1" search "$2" | row "$1" "$2"
}

# nothing MANAGER QUERY: `pkgs search QUERY` succeeds without any output.
nothing() {
    out=$(pkgs -m "$1" search "$2") && [ -z "$out" ]
}
