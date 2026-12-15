#!/bin/sh
# Writes ok_tls_server.in: the certificates and keys of ok_tls_client.in, which `server.sh` made,
# then those of `names`, a root of its own, of P-256, and three servers it signs, valid from 2026 to
# 2036: `other` for other.example.com, `wild` for *.example.net and `exact` for www.example.net,
# for the choice of a certificate by the name a client asks for. Made by OpenSSL 3.4 or later; the
# keys are for this test alone, their label written `TESTING KEY` as in `server.sh`.
#
#   sh tests/std/tls/names.sh > tests/std/tls/ok_tls_server.in
#   sh tests/std/tls/p384.sh > tests/std/tls/ok_tls12_server.in
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

from=20260101000000Z
until=20360101000000Z

cat > ext.cnf <<'CNF'
[ca]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
[other]
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth
subjectAltName=DNS:other.example.com
[wild]
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth
subjectAltName=DNS:*.example.net
[exact]
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth
subjectAltName=DNS:www.example.net
CNF

openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out namesRoot.key 2>/dev/null
openssl req -x509 -new -key namesRoot.key -subj "/CN=names root" -not_before $from -not_after $until \
    -config ext.cnf -extensions ca -out namesRoot.pem 2>/dev/null

serial=10
for name in other wild exact; do
    openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out "$name.key" 2>/dev/null
    openssl req -new -key "$name.key" -subj "/CN=$name" -config ext.cnf -out "$name.csr" 2>/dev/null
    openssl x509 -req -in "$name.csr" -CA namesRoot.pem -CAkey namesRoot.key -set_serial $serial \
        -not_before $from -not_after $until -extfile ext.cnf -extensions "$name" -out "$name.pem" 2>/dev/null
    serial=$((serial + 1))
done

cat "$here/ok_tls_client.in"
for name in namesRoot other wild exact; do
    echo "== $name"
    cat "$name.pem"
done
for name in other wild exact; do
    echo "== $name key"
    sed 's/PRIVATE KEY/TESTING KEY/' "$name.key"
done
