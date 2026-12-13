#!/bin/sh
# The boot order exists twice on purpose: C++ is what runs, Kotlin is the fallback used when the
# native library cannot load (an APK built without the core, an unsupported ABI). A silent drift
# between the two would make the fallback boot differently from the real thing, which is worse than
# having no fallback at all, so CI compares them.
set -eu

root=$(dirname "$0")/..
cpp="$root/native/rustcore/cpp/initplan.cpp"
kt="$root/app/src/main/java/app/aemu/core/InitPlan.kt"

# name|alts|wait_socket|delay_ms|restart|min_api, one line per step, in table order.
from_cpp() {
    awk '
        /const Rule kOrder\[\]/ { inb = 1; next }
        inb && /^};/           { inb = 0 }
        inb && /^[[:space:]]*\{/ {
            line = $0
            sub(/^[[:space:]]*\{/, "", line)
            sub(/\}[[:space:]]*,?[[:space:]]*$/, "", line)
            n = split(line, f, /,[[:space:]]*/)
            for (i = 1; i <= n; i++) gsub(/^"|"$/, "", f[i])
            printf "%s|%s|%s|%s|%s|%s\n", f[1], f[2], f[3], f[4], f[5], f[6]
        }
    ' "$cpp"
}

from_kotlin() {
    awk '
        /private val ORDER = listOf\(/ { inb = 1; next }
        inb && /^[[:space:]]*\)/      { inb = 0 }
        inb && /Rule\("/ {
            line = $0
            name = ""; alt = ""; ws = ""; delay = "0"; restart = "0"; minapi = "0"
            if (match(line, /Rule\("[^"]*"/)) {
                name = substr(line, RSTART + 6, RLENGTH - 7)
            }
            if (match(line, /alt = listOf\([^)]*\)/)) {
                alt = substr(line, RSTART + 13, RLENGTH - 14)
                gsub(/"/, "", alt)
                gsub(/,[[:space:]]*/, ",", alt)
            }
            if (match(line, /waitSocket = "[^"]*"/)) {
                ws = substr(line, RSTART + 14, RLENGTH - 15)
            }
            if (match(line, /delayMs = [0-9]+/)) {
                delay = substr(line, RSTART + 10, RLENGTH - 10)
            }
            if (index(line, "restart = true")) restart = "1"
            if (match(line, /minApi = [0-9]+/)) {
                minapi = substr(line, RSTART + 9, RLENGTH - 9)
            }
            printf "%s|%s|%s|%s|%s|%s\n", name, alt, ws, delay, restart, minapi
        }
    ' "$kt"
}

cpp_table=$(from_cpp)
kt_table=$(from_kotlin)

if [ -z "$cpp_table" ] || [ -z "$kt_table" ]; then
    echo "boot plan: could not read one of the tables" >&2
    echo "  cpp: $(printf '%s' "$cpp_table" | wc -l) rows" >&2
    echo "  kt:  $(printf '%s' "$kt_table" | wc -l) rows" >&2
    exit 1
fi

cpp_file=$(mktemp)
trap 'rm -f "$cpp_file"' EXIT
printf '%s\n' "$cpp_table" > "$cpp_file"

if ! diff=$(printf '%s\n' "$kt_table" | diff -u "$cpp_file" -); then
    echo "boot plan tables disagree (< C++, > Kotlin):" >&2
    printf '%s\n' "$diff" >&2
    exit 1
fi

echo "boot plan: $(printf '%s\n' "$cpp_table" | wc -l) steps, C++ and Kotlin agree"
