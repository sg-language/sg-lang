#!/bin/sh
# Writes ok_tls12_server.in: the certificates and keys of ok_tls_server.in, which `server.sh` and
# `names.sh` made, then `p384`, a server of P-384 for server.example.com and 127.0.0.1 that signs
# itself, valid from 2026 to 2036, for the signatures of TLS 1.2 whose scheme names a hash alone.
# Made by OpenSSL 3.4 or later; the key is for this test alone, its label written `TESTING KEY` as
# in `server.sh`.
#
#   sh tests/std/tls/p384.sh > tests/std/tls/ok_tls12_server.in
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

cat > ext.cnf <<'CNF'
[server]
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth
subjectAltName=DNS:server.example.com,IP:127.0.0.1
CNF

openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-384 -out p384.key 2>/dev/null
openssl req -x509 -new -key p384.key -subj "/CN=server" -not_before 20260101000000Z \
    -not_after 20360101000000Z -config ext.cnf -extensions server -out p384.pem 2>/dev/null

cat "$here/ok_tls_server.in"
echo "== p384"
cat p384.pem
echo "== p384 key"
sed 's/PRIVATE KEY/TESTING KEY/' p384.key
