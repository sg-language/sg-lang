#!/bin/sh
# `k6` 2.4.0, which does what the customers of the shop do (choice 4522), as its people built it for Linux, held to its SHA-256
# before it is opened. The image of `../Containerfile` runs it, and so does a machine of GitHub's:
#
#     sh trials/server/load/k6.sh FOLDER          the program goes into FOLDER/bin
set -eu
case "$(uname -m)" in
    aarch64) arch=arm64 sum=7bb415f59d81ad649a86f6da6b3e1bd2e4e64e84909deef13e9bca70608abccb ;;
    x86_64) arch=amd64 sum=5a5ecf23529ccf93135bc7e5b0c1cd5126ecf5f2672e22eed1556a0ab74abb87 ;;
    *) echo "k6.sh: no k6 for $(uname -m)" >&2; exit 1 ;;
esac
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
url="https://github.com/grafana/k6/releases/download/v2.4.0/k6-v2.4.0-linux-$arch.tar.gz"
curl -fsSL --retry 3 -o "$work/k6.tar.gz" "$url"
echo "$sum  $work/k6.tar.gz" | sha256sum -c - >/dev/null || { echo "k6.sh: $url is not what it was" >&2; exit 1; }
tar -xzf "$work/k6.tar.gz" -C "$work"
mkdir -p "$1/bin"
cp "$work/k6-v2.4.0-linux-$arch/k6" "$1/bin/k6"
"$1/bin/k6" version
