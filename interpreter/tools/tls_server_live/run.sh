#!/usr/bin/env bash
# The server of TLS 1.3 and 1.2 of `std.tls`, as the listener of HTTPS of `HttpServer`, against
# clients of Go (`crypto/tls` and `net/http`), OpenSSL (`s_client`) and curl on this machine
# (choices 3496 to 3508), interpreted and built: each group, each suite of both versions, a request
# to try again, the certificate the name asked for chooses (P-256, RSA-2048, Ed25519), `h2` chosen
# by ALPN before `http/1.1` and `http/1.1` when asked alone, a protocol the server does not speak
# refused, TLS 1.2 refused by a server of 1.3 alone, a connection kept, 1 MiB each way, and clients of Go and
# OpenSSL that come back by a ticket (choice 4711): with each hash, asked to try again, for another name, with a
# hash of another ticket. Each line is compared with what it should be; any other ends the run with 1.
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
  if grep -q "inappropriate fallback" <<<"$out"; then echo "refused: inappropriate fallback"; return; fi
  tail -1 <<<"$out" | tr -d '\r'
}

info='Tls13 * http/1.1 localhost'
for how in interpreted built; do
  # A port below 32768, where Linux begins the ports it gives this machine's own connections, so that
  # none of them holds the one chosen.
  port=$((20000 + RANDOM % 12000))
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
ALPN: TLS 1.3 * "h2"
the RSA certificate: TLS 1.3 * ""
the Ed25519 certificate: TLS 1.3 * ""
h2 alone: TLS 1.3 * "h2"
TLS 1.2, X25519: TLS 1.2 TLS_ECDHE_ECDSA_WITH_* ""
TLS 1.2, P-256: TLS 1.2 TLS_ECDHE_ECDSA_WITH_* ""
TLS 1.2, P-384: TLS 1.2 TLS_ECDHE_RSA_WITH_* ""
TLS 1.2, AES-256-GCM: TLS 1.2 TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384 ""
TLS 1.2, ChaCha20-Poly1305: TLS 1.2 TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256 ""
TLS 1.2, ALPN: TLS 1.2 TLS_ECDHE_ECDSA_WITH_* "h2"
TLS 1.2, the RSA certificate: TLS 1.2 TLS_ECDHE_RSA_WITH_* ""
TLS 1.2, the RSA certificate, ChaCha20-Poly1305: TLS 1.2 TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256 ""
TLS 1.2, the Ed25519 certificate: TLS 1.2 TLS_ECDHE_ECDSA_WITH_* ""
back by tickets: false true true
back by tickets, tried again: false true true
back by tickets, TLS 1.2: false false false
TLS 1.2 to a server of 1.3 alone: remote error: tls: protocol version not supported
TLS 1.3 to a server of 1.3 alone: TLS 1.3 * ""
net/http 1: HTTP/1.1 Tls13 * none localhost
net/http 2: HTTP/1.1 Tls13 * none localhost
net/http, TLS 1.2: HTTP/1.1 Tls12 * none localhost
net/http, 1 MiB each way: 1048576 bytes back, the same: true'
  got=$(within 120 ./client "127.0.0.1:$port" "127.0.0.1:$((port + 1))" root.pem 2>&1 || true)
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
  # Coming back by a ticket: the first connection keeps it in a file.
  for suite in TLS_AES_128_GCM_SHA256 TLS_AES_256_GCM_SHA384; do
    ossl "${base[@]}" -ciphersuites $suite -sess_out "$suite.ticket" >/dev/null
    check "s_client back by a ticket, $suite ($how)" "$info back" "$(ossl "${base[@]}" -ciphersuites $suite -sess_in "$suite.ticket")"
  done
  ticket=TLS_AES_128_GCM_SHA256.ticket
  check "s_client back by a ticket, tried again with P-256 ($how)" "$info back" "$(ossl "${base[@]}" -groups ffdhe2048:P-256 -sess_in $ticket)"
  check "s_client, a ticket of another hash ($how)" 'Tls13 Aes256Gcm http/1.1 localhost' "$(ossl "${base[@]}" -ciphersuites TLS_AES_256_GCM_SHA384 -sess_in $ticket)"
  check "s_client, a ticket of another name ($how)" 'Tls13 * http/1.1 rsa.test' "$(ossl -servername rsa.test -verify_hostname rsa.test -alpn http/1.1 -sess_in $ticket)"
  check "s_client TLS 1.2, ECDSA with AES-128-GCM ($how)" 'Tls12 Aes128Gcm http/1.1 localhost' "$(ossl "${base[@]}" -tls1_2 -cipher ECDHE-ECDSA-AES128-GCM-SHA256)"
  check "s_client TLS 1.2, ECDSA with AES-256-GCM ($how)" 'Tls12 Aes256Gcm http/1.1 localhost' "$(ossl "${base[@]}" -tls1_2 -cipher ECDHE-ECDSA-AES256-GCM-SHA384)"
  check "s_client TLS 1.2, ECDSA with ChaCha20-Poly1305 ($how)" 'Tls12 ChaCha20Poly1305 http/1.1 localhost' "$(ossl "${base[@]}" -tls1_2 -cipher ECDHE-ECDSA-CHACHA20-POLY1305)"
  # A certificate of ECDSA must be of a curve among the groups (RFC 8422): P-384 alone with RSA's.
  check "s_client TLS 1.2, P-384 ($how)" 'Tls12 * http/1.1 rsa.test' "$(ossl -servername rsa.test -verify_hostname rsa.test -alpn http/1.1 -tls1_2 -groups P-384)"
  check "s_client TLS 1.2, RSA with AES-256-GCM ($how)" 'Tls12 Aes256Gcm http/1.1 rsa.test' "$(ossl -servername rsa.test -verify_hostname rsa.test -alpn http/1.1 -tls1_2 -cipher ECDHE-RSA-AES256-GCM-SHA384)"
  check "s_client TLS 1.2, RSA with ChaCha20-Poly1305 ($how)" 'Tls12 ChaCha20Poly1305 http/1.1 rsa.test' "$(ossl -servername rsa.test -verify_hostname rsa.test -alpn http/1.1 -tls1_2 -cipher ECDHE-RSA-CHACHA20-POLY1305)"
  check "s_client TLS 1.2, ed.test ($how)" 'Tls12 * http/1.1 ed.test' "$(ossl -servername ed.test -verify_hostname ed.test -alpn http/1.1 -tls1_2)"
  check "s_client TLS 1.2, a fallback refused ($how)" 'refused: inappropriate fallback' "$(ossl "${base[@]}" -tls1_2 -fallback_scsv)"
  only=$port
  port=$((only + 1))
  check "s_client TLS 1.2 to a server of 1.3 alone ($how)" 'refused: protocol version' "$(ossl "${base[@]}" -tls1_2)"
  port=$only
  check "s_client h3 alone, not spoken ($how)" 'refused: no application protocol' "$(ossl -servername localhost -alpn h3)"

  # curl.
  url="https://localhost:$port"
  resolve=(--resolve "localhost:$port:127.0.0.1" --cacert root.pem -sS)
  check "curl, HTTP/2 ($how)" 'Tls13 * h2 localhost' "$(within 20 curl "${resolve[@]}" "$url/info" 2>&1 || true)"
  check "curl, HTTP/1.1 ($how)" "$info" "$(within 20 curl "${resolve[@]}" --http1.1 "$url/info" 2>&1 || true)"
  check "curl, 1 MiB each way ($how)" "the same" "$(within 60 curl "${resolve[@]}" --data-binary @big.bin -H 'content-type: application/octet-stream' "$url/echo" | cmp -s - big.bin && echo "the same" || echo "not the same")"
  if curl -V | grep -q LibreSSL; then
    # LibreSSL (macOS's curl) offers no extended master secret, which TLS 1.2 needs (choice 3120).
    code=0
    within 20 curl "${resolve[@]}" --tlsv1.2 --tls-max 1.2 "$url/info" >/dev/null 2>&1 || code=$?
    check "curl of LibreSSL, TLS 1.2 alone, refused ($how)" "35" "$code"
  else
    check "curl, TLS 1.2 alone ($how)" 'Tls12 * h2 localhost' "$(within 20 curl "${resolve[@]}" --tlsv1.2 --tls-max 1.2 "$url/info" 2>&1 || true)"
  fi
  code=0
  within 20 curl --resolve "localhost:$((port + 1)):127.0.0.1" --cacert root.pem -sS --tlsv1.2 --tls-max 1.2 "https://localhost:$((port + 1))/info" >/dev/null 2>&1 || code=$?
  check "curl, TLS 1.2 to a server of 1.3 alone ($how)" "35" "$code"
  stop_server
done
exit $failed
