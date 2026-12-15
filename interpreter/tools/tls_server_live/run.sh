#!/usr/bin/env bash
# The server of TLS 1.3 of `std.tls`, as the listener of HTTPS of `HttpServer`, against clients of
# Go (`crypto/tls` and `net/http`), OpenSSL (`s_client`) and curl on this machine (choices 3496 to
# 3504), interpreted and built: each group, each suite, a request to try again, the certificate the
# name asked for chooses (P-256, RSA-2048, Ed25519), `http/1.1` chosen by ALPN, TLS 1.2 and `h2`
# alone refused, a connection kept, and 1 MiB each way. Each line is compared with what it should
# be; any other ends the run with 1.
#   bash tools/tls_server_live/run.sh [sg]
# from interpreter/, with `sg` built (target/release/sg by default), Go, OpenSSL 3 and curl.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
sg=$(cd "$(dirname "${1:-target/release/sg}")" && pwd)/$(basename "${1:-target/release/sg}")
work=$(mktemp -d)
server_pid=""
within() {
  local seconds=$1; shift
  perl -e 'alarm shift @ARGV; exec @ARGV or die "cannot run $ARGV[0]: $!\n"' "$seconds" "$@"
}
stop_server() {
  if [ -n "$server_pid" ]; then
    kill "$server_pid" 2>/dev/null || true
    wait "$server_pid" 2>/dev/null || true
    server_pid=""
  fi
}
trap 'stop_server; rm -rf "$work"' EXIT
cd "$work"

# A root of P-256 and servers under it: localhost and 127.0.0.1 of P-256 (the first, for a name
# none holds), rsa.test of RSA-2048, ed.test of Ed25519.
cat > ext.cnf <<'CNF'
[ca]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
[localhost]
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth
subjectAltName=DNS:localhost,IP:127.0.0.1
[rsa]
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth
subjectAltName=DNS:rsa.test
[ed]
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth
subjectAltName=DNS:ed.test
CNF
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out root.key 2>/dev/null
openssl req -x509 -new -key root.key -subj "/CN=sg-lang tls server test root" -days 2 -config ext.cnf -extensions ca -out root.pem 2>/dev/null
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out localhost.key 2>/dev/null
openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out rsa.key 2>/dev/null
openssl genpkey -algorithm Ed25519 -out ed.key 2>/dev/null
serial=20
for name in localhost rsa ed; do
  openssl req -new -key "$name.key" -subj "/CN=$name" -config ext.cnf -out "$name.csr" 2>/dev/null
  openssl x509 -req -in "$name.csr" -CA root.pem -CAkey root.key -set_serial $serial -days 2 -extfile ext.cnf -extensions "$name" -out "$name.pem" 2>/dev/null
  serial=$((serial + 1))
done
head -c 1048576 /dev/urandom > big.bin

cp "$here/server.sg" "$here/client.go" "$here/go.mod" .
"$sg" build --release server.sg -o server-built >/dev/null
go build -o client . 2>&1

failed=0
check() {
  local name=$1 expected=$2 got=$3
  # shellcheck disable=SC2053
  if [[ $got == $expected ]]; then
    echo "ok    $name"
  else
    echo "FAIL  $name: $got"
    echo "      not $expected"
    failed=1
  fi
}

# `s_client` asks for /info and gives the answer's last line, or how the handshake ended.
ossl() {
  local out
  out=$(printf 'GET /info HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n' |
    within 20 openssl s_client -connect "127.0.0.1:$port" -CAfile root.pem -verify_return_error -quiet "$@" 2>&1 || true)
  if grep -q "alert protocol version" <<<"$out"; then echo "refused: protocol version"; return; fi
  if grep -q "no application protocol" <<<"$out"; then echo "refused: no application protocol"; return; fi
  tail -1 <<<"$out" | tr -d '\r'
}

info='Tls13 * http/1.1 localhost'
for how in interpreted built; do
  port=$((20000 + RANDOM % 20000))
  pairs=(localhost.pem:localhost.key rsa.pem:rsa.key ed.pem:ed.key)
  if [ $how = interpreted ]; then
    "$sg" server.sg "$port" "${pairs[@]}" > server.log 2>&1 &
  else
    ./server-built "$port" "${pairs[@]}" > server.log 2>&1 &
  fi
  server_pid=$!
  for _ in $(seq 100); do grep -q ready server.log 2>/dev/null && break; sleep 0.1; done
  echo "-- $how"

  # Go.
  expected='X25519: TLS 1.3 * ""
P-256: TLS 1.3 * ""
P-384: TLS 1.3 * ""
ALPN: TLS 1.3 * "http/1.1"
the RSA certificate: TLS 1.3 * ""
the Ed25519 certificate: TLS 1.3 * ""
TLS 1.2 alone: remote error: tls: protocol version not supported
h2 alone: remote error: tls: no application protocol
net/http 1: HTTP/1.1 Tls13 * none localhost
net/http 2: HTTP/1.1 Tls13 * none localhost
net/http, 1 MiB each way: 1048576 bytes back, the same: true'
  got=$(within 120 ./client "127.0.0.1:$port" root.pem 2>&1 || true)
  check "Go ($how)" "$expected" "$got"

  # OpenSSL.
  base=(-servername localhost -verify_hostname localhost -alpn http/1.1)
  check "s_client AES-128-GCM ($how)" 'Tls13 Aes128Gcm http/1.1 localhost' "$(ossl "${base[@]}" -ciphersuites TLS_AES_128_GCM_SHA256)"
  check "s_client AES-256-GCM ($how)" 'Tls13 Aes256Gcm http/1.1 localhost' "$(ossl "${base[@]}" -ciphersuites TLS_AES_256_GCM_SHA384)"
  check "s_client ChaCha20-Poly1305 ($how)" 'Tls13 ChaCha20Poly1305 http/1.1 localhost' "$(ossl "${base[@]}" -ciphersuites TLS_CHACHA20_POLY1305_SHA256)"
  check "s_client X25519 ($how)" "$info" "$(ossl "${base[@]}" -groups X25519)"
  check "s_client P-256 ($how)" "$info" "$(ossl "${base[@]}" -groups P-256)"
  check "s_client P-384 ($how)" "$info" "$(ossl "${base[@]}" -groups P-384)"
  check "s_client tried again with P-256 ($how)" "$info" "$(ossl "${base[@]}" -groups ffdhe2048:P-256)"
  check "s_client rsa.test ($how)" 'Tls13 * http/1.1 rsa.test' "$(ossl -servername rsa.test -verify_hostname rsa.test -alpn http/1.1)"
  check "s_client ed.test ($how)" 'Tls13 * http/1.1 ed.test' "$(ossl -servername ed.test -verify_hostname ed.test -alpn http/1.1)"
  check "s_client by address, no name ($how)" 'Tls13 * http/1.1 none' "$(ossl -verify_ip 127.0.0.1 -alpn http/1.1)"
  check "s_client TLS 1.2 ($how)" 'refused: protocol version' "$(ossl "${base[@]}" -tls1_2)"
  check "s_client h2 alone ($how)" 'refused: no application protocol' "$(ossl -servername localhost -alpn h2)"

  # curl.
  url="https://localhost:$port"
  resolve=(--resolve "localhost:$port:127.0.0.1" --cacert root.pem -sS)
  check "curl ($how)" "$info" "$(within 20 curl "${resolve[@]}" "$url/info" 2>&1 || true)"
  check "curl, HTTP/1.1 ($how)" "$info" "$(within 20 curl "${resolve[@]}" --http1.1 "$url/info" 2>&1 || true)"
  check "curl, 1 MiB each way ($how)" "the same" "$(within 60 curl "${resolve[@]}" --data-binary @big.bin -H 'content-type: application/octet-stream' "$url/echo" | cmp -s - big.bin && echo "the same" || echo "not the same")"
  code=0
  within 20 curl "${resolve[@]}" --tlsv1.2 --tls-max 1.2 "$url/info" >/dev/null 2>&1 || code=$?
  check "curl, TLS 1.2 alone ($how)" "35" "$code"
  stop_server
done
exit $failed
