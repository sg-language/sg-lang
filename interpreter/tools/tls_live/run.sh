#!/usr/bin/env bash
# The client of TLS 1.3 and 1.2 of `std.tls` against servers of OpenSSL (`s_server`) and of Go
# (`crypto/tls`) on this machine (choices 3372, 3382 and 3383), interpreted and built. In each
# version: each suite, ECDHE over P-256, servers of P-256, P-384, RSA-2048 and Ed25519, a chain with
# its intermediate, ALPN, a certificate asked of the client; in 1.3 a request to try again, an
# address, ALPN refused, a wrong name, a wrong root, and a server of 1.2 to a client of 1.3 alone;
# in 1.2 PKCS #1 v1.5, and the refusals of a server without the extended master secret and of one
# that signs with SHA-1 alone; 1 MiB each way through Go in each version. Each line is compared
# with what it should be; any other ends the run with 1.
#   bash tools/tls_live/run.sh [sg]       from interpreter/, with `sg` built (target/release/sg by default)
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
sg=$(cd "$(dirname "${1:-target/release/sg}")" && pwd)/$(basename "${1:-target/release/sg}")
work=$(mktemp -d)
pids=()
trap 'kill "${pids[@]}" 2>/dev/null || true; rm -rf "$work"' EXIT
cd "$work"

# A root of P-256, an intermediate of P-384 under it, signing with SHA-384, and servers for localhost
# and 127.0.0.1.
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
key() {
  case "$2" in
  p256) openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out "$1.key" ;;
  p384) openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-384 -out "$1.key" ;;
  ed25519) openssl genpkey -algorithm ED25519 -out "$1.key" ;;
  rsa) openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out "$1.key" ;;
  esac 2>/dev/null
}
key root p256
openssl req -x509 -new -key root.key -subj "/CN=root" -days 2 -config ext.cnf -extensions ca -out root.pem 2>/dev/null
key other p256
openssl req -x509 -new -key other.key -subj "/CN=other" -days 2 -config ext.cnf -extensions ca -out other.pem 2>/dev/null
key mid p384
openssl req -new -key mid.key -subj "/CN=mid" -config ext.cnf -out mid.csr 2>/dev/null
openssl x509 -req -in mid.csr -CA root.pem -CAkey root.key -set_serial 2 -days 2 -extfile ext.cnf -extensions ca -out mid.pem 2>/dev/null
serial=10
for kind in p256 p384 rsa ed25519; do
  key "$kind" "$kind"
  openssl req -new -key "$kind.key" -subj "/CN=$kind" -config ext.cnf -out "$kind.csr" 2>/dev/null
  openssl x509 -req -in "$kind.csr" -CA root.pem -CAkey root.key -set_serial $((serial += 1)) -days 2 -extfile ext.cnf -extensions server -out "$kind.pem" 2>/dev/null
done
key leaf p256
openssl req -new -key leaf.key -subj "/CN=leaf" -config ext.cnf -out leaf.csr 2>/dev/null
openssl x509 -req -in leaf.csr -CA mid.pem -CAkey mid.key -sha384 -set_serial 20 -days 2 -extfile ext.cnf -extensions server -out leaf.pem 2>/dev/null

cp "$here/client.sg" "$here/echo.go" "$here/go.mod" .
"$sg" build --release client.sg -o client-built >/dev/null
go build -o echo-server . 2>&1

failed=0
port=$((20000 + RANDOM % 20000))
# case <name> <expected> <server's arguments> -- <client's arguments>
case_() {
  local name=$1 expected=$2; shift 2
  local server=() client=()
  while [ "$1" != -- ]; do server+=("$1"); shift; done
  shift; client=("$@")
  local mode=get
  if [ "${client[0]}" = get13 ]; then mode=get13; client=("${client[@]:1}"); fi
  for how in interpreted built; do
    port=$((port + 1))
    openssl s_server -accept "127.0.0.1:$port" -www -naccept 1 "${server[@]}" > "server-$port.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 50); do grep -q ACCEPT "server-$port.log" 2>/dev/null && break; sleep 0.1; done
    local got
    if [ $how = interpreted ]; then
      got=$(timeout 60 "$sg" client.sg $mode "${client[0]}" "127.0.0.1:$port" "${client[@]:1}" 2>&1 || true)
    else
      got=$(timeout 60 ./client-built $mode "${client[0]}" "127.0.0.1:$port" "${client[@]:1}" 2>&1 || true)
    fi
    if [ "$got" = "$expected" ]; then
      echo "ok    $name ($how)"
    else
      echo "FAIL  $name ($how): $got, not $expected"
      failed=1
    fi
  done
}
# What the client says of a connection that answered: version, cipher, group, signature, protocol.
ok() { echo "connected ($1, $2, $3, $4), protocol ${5:-none}, 200, then the end"; }
case_ "AES-128-GCM" "$(ok Tls13 Aes128Gcm X25519 EcdsaP256Sha256)" -tls1_3 -cert p256.pem -key p256.key -ciphersuites TLS_AES_128_GCM_SHA256 -- root.pem localhost
case_ "AES-256-GCM" "$(ok Tls13 Aes256Gcm X25519 EcdsaP256Sha256)" -tls1_3 -cert p256.pem -key p256.key -ciphersuites TLS_AES_256_GCM_SHA384 -- root.pem localhost
case_ "ChaCha20-Poly1305" "$(ok Tls13 ChaCha20Poly1305 X25519 EcdsaP256Sha256)" -tls1_3 -cert p256.pem -key p256.key -ciphersuites TLS_CHACHA20_POLY1305_SHA256 -- root.pem localhost
case_ "tried again with P-256" "$(ok Tls13 Aes128Gcm P256 EcdsaP256Sha256)" -tls1_3 -cert p256.pem -key p256.key -groups P-256 -ciphersuites TLS_AES_128_GCM_SHA256 -- root.pem localhost
case_ "tried again with P-384" "$(ok Tls13 Aes128Gcm P384 EcdsaP256Sha256)" -tls1_3 -cert p256.pem -key p256.key -groups P-384 -ciphersuites TLS_AES_128_GCM_SHA256 -- root.pem localhost
case_ "a P-384 server" "$(ok Tls13 Aes128Gcm X25519 EcdsaP384Sha384)" -tls1_3 -cert p384.pem -key p384.key -ciphersuites TLS_AES_128_GCM_SHA256 -- root.pem localhost
case_ "an RSA-2048 server" "$(ok Tls13 Aes128Gcm X25519 RsaPssSha256)" -tls1_3 -cert rsa.pem -key rsa.key -ciphersuites TLS_AES_128_GCM_SHA256 -- root.pem localhost
case_ "an Ed25519 server" "$(ok Tls13 Aes128Gcm X25519 Ed25519)" -tls1_3 -cert ed25519.pem -key ed25519.key -ciphersuites TLS_AES_128_GCM_SHA256 -- root.pem localhost
case_ "a chain through P-384" "$(ok Tls13 Aes128Gcm X25519 EcdsaP256Sha256)" -tls1_3 -cert leaf.pem -key leaf.key -cert_chain mid.pem -ciphersuites TLS_AES_128_GCM_SHA256 -- root.pem localhost
case_ "reached by address" "$(ok Tls13 Aes128Gcm X25519 EcdsaP256Sha256)" -tls1_3 -cert p256.pem -key p256.key -ciphersuites TLS_AES_128_GCM_SHA256 -- root.pem 127.0.0.1
case_ "a protocol chosen" "$(ok Tls13 Aes128Gcm X25519 EcdsaP256Sha256 http/1.1)" -tls1_3 -cert p256.pem -key p256.key -alpn http/1.1 -ciphersuites TLS_AES_128_GCM_SHA256 -- root.pem localhost h2 http/1.1
case_ "a protocol refused" "refused: the other side sent the alert NoApplicationProtocol" -tls1_3 -cert p256.pem -key p256.key -alpn h2 -- root.pem localhost http/1.1
case_ "a certificate asked of the client" "$(ok Tls13 Aes128Gcm X25519 EcdsaP256Sha256)" -tls1_3 -cert p256.pem -key p256.key -verify 1 -ciphersuites TLS_AES_128_GCM_SHA256 -- root.pem localhost
case_ "another name" "refused: NotForName" -tls1_3 -cert p256.pem -key p256.key -- root.pem example.com
case_ "another root" "refused: NoPathToRoot" -tls1_3 -cert p256.pem -key p256.key -- other.pem localhost
case_ "TLS 1.2 to a client of 1.3 alone" "refused: the other side sent the alert ProtocolVersion" -tls1_2 -cert p256.pem -key p256.key -- get13 root.pem localhost

# TLS 1.2.
case_ "1.2, ECDSA with AES-128-GCM" "$(ok Tls12 Aes128Gcm X25519 EcdsaP256Sha256)" -tls1_2 -cert p256.pem -key p256.key -cipher ECDHE-ECDSA-AES128-GCM-SHA256 -- root.pem localhost
case_ "1.2, ECDSA with AES-256-GCM" "$(ok Tls12 Aes256Gcm X25519 EcdsaP256Sha256)" -tls1_2 -cert p256.pem -key p256.key -cipher ECDHE-ECDSA-AES256-GCM-SHA384 -- root.pem localhost
case_ "1.2, ECDSA with ChaCha20-Poly1305" "$(ok Tls12 ChaCha20Poly1305 X25519 EcdsaP256Sha256)" -tls1_2 -cert p256.pem -key p256.key -cipher ECDHE-ECDSA-CHACHA20-POLY1305 -- root.pem localhost
case_ "1.2, RSA with AES-128-GCM" "$(ok Tls12 Aes128Gcm X25519 RsaPssSha256)" -tls1_2 -cert rsa.pem -key rsa.key -cipher ECDHE-RSA-AES128-GCM-SHA256 -- root.pem localhost
case_ "1.2, RSA with AES-256-GCM" "$(ok Tls12 Aes256Gcm X25519 RsaPssSha256)" -tls1_2 -cert rsa.pem -key rsa.key -cipher ECDHE-RSA-AES256-GCM-SHA384 -- root.pem localhost
case_ "1.2, RSA with ChaCha20-Poly1305" "$(ok Tls12 ChaCha20Poly1305 X25519 RsaPssSha256)" -tls1_2 -cert rsa.pem -key rsa.key -cipher ECDHE-RSA-CHACHA20-POLY1305 -- root.pem localhost
case_ "1.2, RSA with PKCS #1 v1.5" "$(ok Tls12 Aes128Gcm X25519 RsaPkcs1Sha256)" -tls1_2 -cert rsa.pem -key rsa.key -cipher ECDHE-RSA-AES128-GCM-SHA256 -sigalgs RSA+SHA256 -- root.pem localhost
case_ "1.2, ECDHE over P-256" "$(ok Tls12 Aes128Gcm P256 EcdsaP256Sha256)" -tls1_2 -cert p256.pem -key p256.key -groups P-256 -cipher ECDHE-ECDSA-AES128-GCM-SHA256 -- root.pem localhost
case_ "1.2, ECDHE over P-384" "$(ok Tls12 Aes128Gcm P384 EcdsaP256Sha256)" -tls1_2 -cert p256.pem -key p256.key -groups P-384 -cipher ECDHE-ECDSA-AES128-GCM-SHA256 -- root.pem localhost
case_ "1.2, a P-384 server, signing with SHA-256" "$(ok Tls12 Aes128Gcm X25519 EcdsaP384Sha256)" -tls1_2 -cert p384.pem -key p384.key -cipher ECDHE-ECDSA-AES128-GCM-SHA256 -- root.pem localhost
case_ "1.2, an Ed25519 server" "$(ok Tls12 Aes128Gcm X25519 Ed25519)" -tls1_2 -cert ed25519.pem -key ed25519.key -cipher ECDHE-ECDSA-AES128-GCM-SHA256 -- root.pem localhost
case_ "1.2, a chain through P-384" "$(ok Tls12 Aes128Gcm X25519 EcdsaP256Sha256)" -tls1_2 -cert leaf.pem -key leaf.key -cert_chain mid.pem -cipher ECDHE-ECDSA-AES128-GCM-SHA256 -- root.pem localhost
case_ "1.2, a protocol chosen" "$(ok Tls12 Aes128Gcm X25519 EcdsaP256Sha256 http/1.1)" -tls1_2 -cert p256.pem -key p256.key -alpn http/1.1 -cipher ECDHE-ECDSA-AES128-GCM-SHA256 -- root.pem localhost h2 http/1.1
case_ "1.2, a certificate asked of the client" "$(ok Tls12 Aes128Gcm X25519 EcdsaP256Sha256)" -tls1_2 -cert p256.pem -key p256.key -verify 1 -cipher ECDHE-ECDSA-AES128-GCM-SHA256 -- root.pem localhost
case_ "1.2 without the extended master secret" "refused: this side sent the alert HandshakeFailure" -tls1_2 -cert p256.pem -key p256.key -no_ems -- root.pem localhost
case_ "1.2, a server that signs with SHA-1 alone" "refused: the other side sent the alert HandshakeFailure" -tls1_2 -cert rsa.pem -key rsa.key -sigalgs RSA+SHA1 -- root.pem localhost

# Go's server, 1 MiB each way, in each version.
for version in 1.3 1.2; do
  port=$((port + 1))
  ./echo-server "127.0.0.1:$port" p256.pem p256.key $version > go.log 2>&1 &
  pids+=($!)
  for _ in $(seq 50); do grep -q ready go.log 2>/dev/null && break; sleep 0.1; done
  # The cipher is the client's choice: AES where it has the processor's instructions for it, else
  # ChaCha20-Poly1305 (always when interpreted).
  expected="connected (Tls${version/./}, *, X25519, EcdsaP256Sha256), protocol h2, 1048576 bytes back, the same"
  for how in interpreted built; do
    if [ $how = interpreted ]; then
      got=$(timeout 120 "$sg" client.sg echo root.pem "127.0.0.1:$port" localhost h2 http/1.1 2>&1 || true)
    else
      got=$(timeout 60 ./client-built echo root.pem "127.0.0.1:$port" localhost h2 http/1.1 2>&1 || true)
    fi
    # shellcheck disable=SC2053
    if [[ $got == $expected ]]; then
      echo "ok    Go $version, 1 MiB each way ($how)"
    else
      echo "FAIL  Go $version, 1 MiB each way ($how): $got, not $expected"
      failed=1
    fi
  done
done
exit $failed
