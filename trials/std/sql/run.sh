#!/bin/sh
# A million rows put into SQLite in one transaction and read back, three ways: through the contracts of
# the package `sql` with the driver of `interpreter/examples/sql`, through the module of
# `interpreter/examples/sqlite` called directly, and in C, without SQLite's own lock, as the driver opens its
# connection, and with it. Each program prints the sum it read and its two times. `sh trials/std/sql/run.sh [rows]`,
# with `sg` built for release in `interpreter/target/release` and SQLite where the C compiler looks.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
sg=${SG:-$root/interpreter/target/release/sg}
rows=${1:-1000000}
mkdir -p "$here/build" "$here/contract/sqlite" "$here/direct/sqlite"
cp "$root/interpreter/examples/sql/sqlite/sqlite.sg" "$here/contract/sqlite/sqlite.sg"
cp "$root/interpreter/examples/sqlite/sqlite/database.sg" "$root/interpreter/examples/sqlite/sqlite/statement.sg" "$here/direct/sqlite/"
"$sg" build --release "$here/contract" -o "$here/build/contract"
"$sg" build --release "$here/direct" -o "$here/build/direct"
cc -O2 -o "$here/build/c" "$here/c/rows.c" -lsqlite3
cc -O2 -DLOCKED -o "$here/build/c-locked" "$here/c/rows.c" -lsqlite3
for program in contract direct c c-locked; do
    for run in 1 2 3; do
        # A run that takes a minute has hung: a million rows take under a second.
        printf '%s: ' "$program"
        timeout 60 "$here/build/$program" "$rows" | tr '\n' ' '
        echo
    done
done
