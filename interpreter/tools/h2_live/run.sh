#!/usr/bin/env bash
# The server of HTTP/2 of `std.http` (choices 3509 to 3518) against the clients of others on this
# machine, interpreted and built: Go's net/http (`client.go`) by prior knowledge and over TLS, curl
# by prior knowledge, over TLS and asking to upgrade (which the server does not, answering in
# HTTP/1.1), nghttp, h2load with 10 connections of 10 streams each, and h2spec on the listener of
# HTTP/2 alone and over TLS. Then its client (choice 3517), interpreted and built, against the
# servers of others: Go's net/http (`goserver/`) by prior knowledge and over TLS, and nghttp2's
# nghttpd, a server of files, both ways. The output is compared with what it should be; any other
# ends the run with 1.
#   bash tools/h2_live/run.sh [sg]
# from interpreter/, with `sg` built (target/release/sg by default), Go 1.24 or later, OpenSSL 3,
# curl with HTTP/2, nghttp2's nghttp, h2load and nghttpd, and h2spec built with a Go of 1.21 or later (one
# older asks for TLS 1.2 without the extended master secret, which the server refuses).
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
# Waits for a server to write `ready` to its log, 10 s at most. One that does not, which could not
# listen or has ended, ends the run with its log, so that what failed is seen.
ready() {
  local log=$1 name=$2
  for _ in $(seq 100); do grep -q ready "$log" 2>/dev/null && return 0; sleep 0.1; done
  echo "FAIL  $name did not say it was ready within 10 s:"
  cat "$log"
  exit 1
}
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
openssl req -x509 -new -key root.key -subj "/CN=sg-lang h2 test root" -days 2 -config ext.cnf -extensions ca -out root.pem 2>/dev/null
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out server.key 2>/dev/null
openssl req -new -key server.key -subj "/CN=server" -config ext.cnf -out server.csr 2>/dev/null
openssl x509 -req -in server.csr -CA root.pem -CAkey root.key -set_serial 12 -days 2 -extfile ext.cnf -extensions server -out server.pem 2>/dev/null

cp -r "$here/server.sg" "$here/client.go" "$here/go.mod" "$here/client.sg" "$here/goserver" .
"$sg" build --release server.sg -o server-built >/dev/null
"$sg" build --release client.sg -o client-built >/dev/null
go build -o client . 2>&1
go build -o goserver-built ./goserver 2>&1
# The files nghttpd serves. Its file is smaller than Go's answer: OpenSSL prefers AES-GCM, which
# an interpreted program does in `aes.sg` off x86-64, slowly; Go's server fills the windows.
mkdir files
printf nghttpd > files/who
head -c 300000 /dev/zero | tr '\0' x > files/big

expected_go='prior knowledge, HTTP/2 alone:
  who: HTTP/2.0, HTTP/2.0 GET /who
  echo of 1,000,000 bytes: true
  big: 3000000 bytes
  trailers: "part\n", grpc-status "0"
  50 at once: 50 answered
prior knowledge, both:
  who: HTTP/2.0, HTTP/2.0 GET /who
  echo of 1,000,000 bytes: true
  big: 3000000 bytes
  trailers: "part\n", grpc-status "0"
  50 at once: 50 answered
TLS with ALPN:
  who: HTTP/2.0, HTTP/2.0 GET /who
  echo of 1,000,000 bytes: true
  big: 3000000 bytes
  trailers: "part\n", grpc-status "0"
  50 at once: 50 answered'

failed=0
check() {
  local what=$1 expected=$2 got=$3
  if [ "$got" = "$expected" ]; then
    echo "ok    $what"
  else
    echo "FAIL  $what:"
    diff <(echo "$expected") <(echo "$got") || true
    failed=1
  fi
}

for how in interpreted built; do
  # A port below 32768, where Linux begins the ports it gives this machine's own connections, so that
  # none of them holds the one chosen.
  port=$((20000 + RANDOM % 12000))
  if [ $how = interpreted ]; then
    "$sg" server.sg "$port" server.pem server.key > server.log 2>&1 &
  else
    ./server-built "$port" server.pem server.key > server.log 2>&1 &
  fi
  server_pid=$!
  pids+=($server_pid)
  ready server.log "the server ($how)"
  plain=http://127.0.0.1:$port
  alone=http://127.0.0.1:$((port + 1))
  secure=https://localhost:$((port + 2))

  check "Go's net/http ($how)" "$expected_go" "$(within 120 ./client "$port" root.pem 2>&1 || true)"
  nl=$'\n'
  check "curl by prior knowledge ($how)" "HTTP/2.0 GET /who${nl}2" \
    "$(within 30 curl -sS --http2-prior-knowledge -w '\n%{http_version}' "$alone/who" 2>&1 || true)"
  check "curl over TLS ($how)" "HTTP/2.0 POST /who${nl}2" \
    "$(within 30 curl -sS --http2 --cacert root.pem -d x -w '\n%{http_version}' "$secure/who" 2>&1 || true)"
  check "curl asking to upgrade ($how)" "HTTP/1.1 GET /who${nl}1.1" \
    "$(within 30 curl -sS --http2 -w '\n%{http_version}' "$plain/who" 2>&1 || true)"
  check "nghttp ($how)" "HTTP/2.0 GET /who" "$(within 30 nghttp "$alone/who" 2>&1 || true)"
  load=$(within 120 h2load -n 2000 -c 10 -m 10 "$alone/who" 2>&1 || true)
  check "h2load, 2000 requests ($how)" "requests: 2000 total, 2000 started, 2000 done, 2000 succeeded, 0 failed, 0 errored, 0 timeout" \
    "$(grep '^requests:' <<<"$load")"
  for listener in alone tls; do
    if [ $listener = alone ]; then
      spec=$(within 300 h2spec -h 127.0.0.1 -p $((port + 1)) -o 3 2>&1 | tr -d "\\000" || true)
    else
      spec=$(within 300 h2spec -h 127.0.0.1 -p $((port + 2)) -t -k -o 3 2>&1 | tr -d "\\000" || true)
    fi
    summary=$(grep -E '^[0-9]+ tests, ' <<<"$spec" | tail -1 || true)
    check "h2spec, $listener ($how)" "146 tests, 146 passed, 0 skipped, 0 failed" "$summary"
    if [ -z "$summary" ]; then
      tail -n 20 <<<"$spec"
    elif [ "$summary" != "146 tests, 146 passed, 0 skipped, 0 failed" ]; then
      awk '/^Failures:/{f=1} f' <<<"$spec" | head -40
    fi
  done

  kill -TERM "$server_pid"
  if within 15 bash -c "while kill -0 $server_pid 2>/dev/null; do sleep 0.1; done"; then
    echo "ok    stopped by SIGTERM ($how)"
  else
    echo "FAIL  not stopped by SIGTERM ($how)"
    failed=1
  fi
  if grep -qE 'panic|error' server.log; then
    echo "FAIL  the server's output ($how):"
    cat server.log
    failed=1
  fi
done

expected_sg='Go, prior knowledge:
  who: HTTP/2.0 GET /who
  echo of 1,000,000 bytes: true
  big: 3000000 bytes
  trailers: part
  50 at once: 50 answered, on 1 connection(s)
Go, TLS with ALPN:
  who: HTTP/2.0 GET /who
  echo of 1,000,000 bytes: true
  big: 3000000 bytes
  trailers: part
  50 at once: 50 answered, on 1 connection(s)
file: nghttpd, prior knowledge:
  who: nghttpd
  big: 300000 bytes
file: nghttpd, TLS with ALPN:
  who: nghttpd
  big: 300000 bytes'
# A port below 32768, where Linux begins the ports it gives this machine's own connections, so that
# none of them holds the one chosen.
port=$((20000 + RANDOM % 12000))
./goserver-built "$port" server.pem server.key > goserver.log 2>&1 &
pids+=($!)
nghttpd --no-tls -d files $((port + 2)) > nghttpd.log 2>&1 &
pids+=($!)
nghttpd -d files $((port + 3)) server.key server.pem > nghttpd-tls.log 2>&1 &
pids+=($!)
ready goserver.log "Go's server"
sleep 0.5
servers=("Go, prior knowledge" "http://127.0.0.1:$port" "Go, TLS with ALPN" "https://localhost:$((port + 1))"
  "file: nghttpd, prior knowledge" "http://127.0.0.1:$((port + 2))" "file: nghttpd, TLS with ALPN" "https://localhost:$((port + 3))")
check "std.http's client (interpreted)" "$expected_sg" "$(within 180 "$sg" client.sg root.pem "${servers[@]}" 2>&1 || true)"
check "std.http's client (built)" "$expected_sg" "$(within 120 ./client-built root.pem "${servers[@]}" 2>&1 || true)"
exit $failed
