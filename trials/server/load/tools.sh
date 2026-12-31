#!/bin/sh
# The tools that give the servers of HTTP their load (choice 4409), built from their source at one version, each
# held to its SHA-256 before it is opened: `oha` 1.17.0, a fixed rate, and `h2load` of nghttp2 1.72.0, the most
# a server answers. The image of `../Containerfile` runs it, and so does a machine of GitHub's:
#
#     sh trials/server/load/tools.sh FOLDER          the programs go into FOLDER/bin
#
# It needs a C++ compiler with `<print>` (GCC 14 or later), cmake, pkg-config, the headers of libev, OpenSSL and zlib, and cargo.
# Ubuntu 24.04 calls GCC 13 `c++`: `g++-14`, a package of its own, is taken there.
set -eu
to="$1"
mkdir -p "$to/bin"
to="$(cd "$to" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

fetch() { # URL SHA256 FILE
    curl -fsSL --retry 3 -o "$work/$3" "$1"
    echo "$2  $work/$3" | sha256sum -c - >/dev/null || { echo "tools.sh: $1 is not what it was" >&2; exit 1; }
}

if [ ! -x "$to/bin/h2load" ]; then
    if [ -z "${CXX:-}" ] && ! echo '#include <print>' | c++ -std=c++23 -fsyntax-only -x c++ - 2>/dev/null; then
        export CXX=g++-14
    fi
    fetch https://github.com/nghttp2/nghttp2/releases/download/v1.72.0/nghttp2-1.72.0.tar.xz \
        19c0d906518f5bdd83d15a682380c5feada51af719ba80060d0d8b770ee7ef6e nghttp2.tar.xz
    tar -xJf "$work/nghttp2.tar.xz" -C "$work"
    cmake -S "$work/nghttp2-1.72.0" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DENABLE_APP=ON \
        -DENABLE_EXAMPLES=OFF -DENABLE_HPACK_TOOLS=OFF -DBUILD_SHARED_LIBS=OFF -DBUILD_STATIC_LIBS=ON >"$work/cmake.log" \
        || { cat "$work/cmake.log" >&2; exit 1; }
    cmake --build "$work/build" --target h2load -j "$(nproc)" >"$work/build.log" || { tail -30 "$work/build.log" >&2; exit 1; }
    cp "$work/build/src/h2load" "$to/bin/h2load"
fi

if [ ! -x "$to/bin/oha" ]; then
    fetch https://static.crates.io/crates/oha/oha-1.17.0.crate \
        1834b53cbc3892b98ecbe97ac0cfe4ed3f9d22285341f846f86002d76fdc2aa8 oha.tar.gz
    tar -xzf "$work/oha.tar.gz" -C "$work"
    cargo install --quiet --locked --path "$work/oha-1.17.0" --root "$to"
fi
"$to/bin/h2load" --version
"$to/bin/oha" --version
