#!/bin/sh
# The benchmarks of the generated code: each program of bench/programs/ in Koji and in Rust, built
# (kojic build; rustc -O), checked to print the same, and timed (the best of five runs). Prints each
# time and the ratio of Koji's to Rust's; the goal is 1.2 at most (doc/roadmap.md).
#
#     bench/run.sh [kojic] [program...]      (default: build/kojic, every program)
#
# The Rust programs are safe Rust with its standard library only, built by RUSTC (else rustc) as a
# release build is (-O: bounds checked, overflows of integers not). Rust fuses no multiply-add
# unless asked, so their floats are computed as Koji computes them.
set -eu

cd "$(dirname "$0")/.."
kojic=build/kojic

if [ $# -gt 0 ] && [ -x "$1" ] && [ ! -d "$1" ]; then
    kojic=$1
    shift
fi

rustc=${RUSTC:-rustc}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

if [ $# -gt 0 ]; then
    programs="$*"
else
    programs=$(for source in bench/programs/*.kj; do basename "$source" .kj; done)
fi

# The best time of five runs of a command, in seconds.
best() {
    fastest=""
    for _ in 1 2 3 4 5; do
        start=$(date +%s.%N)
        "$@" > /dev/null
        end=$(date +%s.%N)
        time=$(echo "$end - $start" | bc)
        if [ -z "$fastest" ] || [ "$(echo "$time < $fastest" | bc)" = 1 ]; then fastest=$time; fi
    done
    echo "$fastest"
}

printf '%-14s %9s %9s %7s\n' program koji rust ratio
status=0

for name in $programs; do
    "$kojic" build "bench/programs/$name.kj" -o "$work/$name"
    "$rustc" -O --edition 2021 -o "$work/$name-rust" "bench/programs/$name.rs"
    "$work/$name" > "$work/$name.koji"
    "$work/$name-rust" > "$work/$name.rust"

    if ! cmp -s "$work/$name.koji" "$work/$name.rust"; then
        echo "$name: Koji and Rust print different things" >&2
        diff "$work/$name.koji" "$work/$name.rust" >&2 || true
        status=1
        continue
    fi

    koji=$(best "$work/$name")
    rust=$(best "$work/$name-rust")
    printf '%-14s %8.3fs %8.3fs %6.2fx\n' "$name" "$koji" "$rust" "$(echo "$koji / $rust" | bc -l)"
done

exit $status
