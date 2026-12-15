#!/usr/bin/env bash
# BoGo, BoringSSL's tests of TLS, against the client and the server of `std.tls` (choices 3375
# and 3508): the runner of BoringSSL at a pinned commit, `shim.sg` built as its shim, `config.json`
# for the tests SG answers otherwise on purpose, each with its reason. The runner's certificates
# that name no subject get their alternative names marked critical (`certs.patch`), as RFC 5280
# section 4.1.2.6 requires and SG checks. A test the shim cannot run (DTLS, QUIC, a certificate of
# a client, a flag of BoringSSL's own) ends it with 89 and is skipped; an error is taken whatever its text says
# (`-loose-errors`), as SG's errors are not BoringSSL's. Any test that fails ends the run with 1.
# Linux and macOS, with Go, git and what `sg build` needs.
#   bash tools/bogo/run.sh [sg]       from interpreter/, with `sg` built (target/release/sg by default)
set -euo pipefail
commit=32e34941919374448d6e1d25a30267f400abe75e
here=$(cd "$(dirname "$0")" && pwd)
sg=$(cd "$(dirname "${1:-target/release/sg}")" && pwd)/$(basename "${1:-target/release/sg}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

git -C "$work" init -q boringssl
cd "$work/boringssl"
git remote add origin https://boringssl.googlesource.com/boringssl
git config core.sparseCheckout true
printf '%s\n' /go.mod /go.sum /ssl/test/runner/ /util/testresult/ > .git/info/sparse-checkout
git fetch -q --depth 1 --filter=blob:none origin "$commit"
git checkout -q FETCH_HEAD
git apply "$here/certs.patch"
go test -c -o "$work/runner" ./ssl/test/runner

"$sg" build "$here/shim.sg" -o "$work/shim"

cd ssl/test/runner
status=0
# Each test has 15 seconds; the whole run, 20 minutes.
timeout 1200 "$work/runner" -shim-path "$work/shim" -shim-config "$here/config.json" \
  -allow-unimplemented -loose-errors -idle-timeout 15s -pipe -json-output "$work/results.json" \
  > "$work/runner.log" 2>&1 || status=$?
python3 - "$work/results.json" <<'PY' || status=1
import collections, json, sys
tests = json.load(open(sys.argv[1]))["tests"]
counts = collections.Counter(test["actual"] for test in tests.values())
print(f"{counts['PASS']} passed, {counts['SKIP']} skipped, {counts['FAIL']} failed")
for name, test in sorted(tests.items()):
    if test["actual"] == "FAIL":
        print(f"FAIL  {name}")
sys.exit(1 if counts["FAIL"] or not counts["PASS"] else 0)
PY
if [ "$status" -ne 0 ]; then
  grep -A12 '^FAILED' "$work/runner.log" | head -200 || true
  echo "BoGo ended with $status"
fi
exit "$status"
