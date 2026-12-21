#!/usr/bin/env bash
# `HttpClient` of `std.http` over HTTPS against a server of Go's net/http on this machine (choice
# 3422), interpreted and built, speaking HTTP/1.1 alone: a connection kept alive, `http/1.1` chosen
# by ALPN, a body in chunks, a body that ends with the close with close_notify and without it (an
# error), a body of a length followed by a close without close_notify (no error, and the next call on
# a new connection), a connection the server let go when idle, and a call that waits on the thread.
# The output is compared with what it should be; any other ends the run with 1.
#   bash tools/https_live/run.sh [sg]
# from interpreter/, with `sg` built (target/release/sg by default), Go and OpenSSL 3.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
sg=$(cd "$(dirname "${1:-target/release/sg}")" && pwd)/$(basename "${1:-target/release/sg}")
work=$(mktemp -d)
pids=()
within() {
  local seconds=$1; shift
  perl -e 'alarm shift @ARGV; exec @ARGV or die "cannot run $ARGV[0]: $!\n"' "$seconds" "$@"
}
trap 'kill "${pids[@]}" 2>/dev/null || true; rm -rf "$work"' EXIT
cd "$work"

# A root of P-256 and a server for localhost and 127.0.0.1 under it.
cat > ext.cnf <<'CNF'
[ca]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
[server]
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth
subjectAltName=DNS:localhost,IP:127.0.0.1
CNF
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out root.key 2>/dev/null
openssl req -x509 -new -key root.key -subj "/CN=sg-lang https test root" -days 2 -config ext.cnf -extensions ca -out root.pem 2>/dev/null
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out server.key 2>/dev/null
openssl req -new -key server.key -subj "/CN=server" -config ext.cnf -out server.csr 2>/dev/null
openssl x509 -req -in server.csr -CA root.pem -CAkey root.key -set_serial 11 -days 2 -extfile ext.cnf -extensions server -out server.pem 2>/dev/null

cp "$here/client.sg" "$here/server.go" "$here/go.mod" .
"$sg" build --release client.sg -o client-built >/dev/null
go build -o server . 2>&1

# A port below 32768, where Linux begins the ports it gives this machine's own connections, so that
# none of them holds the one chosen.
port=$((20000 + RANDOM % 12000))
./server "127.0.0.1:$port" server.pem server.key > server.log 2>&1 &
pids+=($!)
for _ in $(seq 50); do grep -q ready server.log 2>/dev/null && break; sleep 0.1; done

expected='kept alive: true, HTTP/1.1 http/1.1
chunked: part 0;part 1;part 2;
until the close, with close_notify: all of the body
until the close, without it: failed: a read or a write failed: invalid data
a length, then a close without close_notify: all of the body
the next call, on a new connection: true
past the server'"'"'s idle time, on a new connection: true
waiting on the thread: part 0;part 1;part 2;'
failed=0
for how in interpreted built; do
  if [ $how = interpreted ]; then
    got=$(within 120 "$sg" client.sg root.pem "https://127.0.0.1:$port" 2>&1 || true)
  else
    got=$(within 60 ./client-built root.pem "https://127.0.0.1:$port" 2>&1 || true)
  fi
  if [ "$got" = "$expected" ]; then
    echo "ok    Go's net/http over HTTPS ($how)"
  else
    echo "FAIL  Go's net/http over HTTPS ($how):"
    diff <(echo "$expected") <(echo "$got") || true
    failed=1
  fi
done
exit $failed
