#!/bin/sh
# Writes ok_tls_client.in, which ok_tls12_client.in and `tests/std/http/ok_https.in` copy: the
# certificates and keys of the servers `ok_tls_client.sg`, `ok_tls12_client.sg` and `ok_https.sg` play,
# made by
# OpenSSL 3.4 or later, each a line `== name` and its PEM. A root of P-256 signs three servers for
# `server.example.com` and 127.0.0.1, of P-256, RSA-2048 and Ed25519, valid from 2026 to 2036, and a
# fourth of P-256 whose key usage does not allow it to sign (`noSigning`). The
# keys are for this test alone; their label is written `TESTING KEY`, as Go's tests write theirs,
# so that a scanner of secrets does not take them for keys.
#
#   sh tests/std/tls/server.sh > tests/std/tls/ok_tls_client.in
#   cp tests/std/tls/ok_tls_client.in tests/std/tls/ok_tls12_client.in
#   cp tests/std/tls/ok_tls_client.in tests/std/http/ok_https.in
set -eu
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

from=20260101000000Z
until=20360101000000Z

cat > ext.cnf <<'EOF'
[ca]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
[server]
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth
subjectAltName=DNS:server.example.com,IP:127.0.0.1
[no_signing]
basicConstraints=critical,CA:FALSE
keyUsage=critical,keyEncipherment
extendedKeyUsage=serverAuth
subjectAltName=DNS:server.example.com,IP:127.0.0.1
EOF

openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out root.key 2>/dev/null
openssl req -x509 -new -key root.key -subj "/CN=root" -not_before $from -not_after $until \
    -config ext.cnf -extensions ca -out root.pem 2>/dev/null

server() {
    openssl req -new -key "$1.key" -subj "/CN=server" -config ext.cnf -out "$1.csr" 2>/dev/null
    openssl x509 -req -in "$1.csr" -CA root.pem -CAkey root.key -set_serial "$2" \
        -not_before $from -not_after $until -extfile ext.cnf -extensions "${3:-server}" -out "$1.pem" 2>/dev/null
}

openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out p256.key 2>/dev/null
openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out rsa.key 2>/dev/null
openssl genpkey -algorithm Ed25519 -out ed25519.key 2>/dev/null
server p256 2
server rsa 3
server ed25519 4
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out noSigning.key 2>/dev/null
server noSigning 5 no_signing

for name in root p256 rsa ed25519 noSigning; do
    echo "== $name"
    cat "$name.pem"
done
for name in p256 rsa ed25519 noSigning; do
    echo "== $name key"
    sed 's/PRIVATE KEY/TESTING KEY/' "$name.key"
done
