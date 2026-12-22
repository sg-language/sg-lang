#!/bin/sh
# Writes ok_certificate_same_names.in: the certificates `ok_certificate_same_names.sg` checks, made
# by OpenSSL 3.4 or later (for -not_before and -not_after), each a line `== name` and its PEM. Every
# CA of them has the name `Same`; what is known of each is which key it holds and which signed it.
# The keys are made in a folder of the moment and thrown away. Each is valid from 2026 to 2036.
#
#   sh tests/std/tls/same_names.sh > tests/std/tls/ok_certificate_same_names.in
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
extendedKeyUsage=serverAuth
subjectAltName=DNS:api.example.com
[req]
distinguished_name=dn
[dn]
EOF

for key in root other a b c leaf; do
    openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out "$key.key" 2>/dev/null
done

# self name key: a root
self() {
    openssl req -x509 -new -key "$2.key" -subj "/CN=Same" -sha256 -not_before $from -not_after $until \
        -config ext.cnf -extensions ca -out "$1.pem" 2>/dev/null
}

# issue name key signer subject section: `signer` is a key, its certificate that of the root `Same`
issue() {
    self by "$3"
    openssl req -new -key "$2.key" -subj "/CN=$4" -out one.csr -config ext.cnf 2>/dev/null
    openssl x509 -req -in one.csr -CA by.pem -CAkey "$3.key" -set_serial 0x$(openssl rand -hex 8) -sha256 \
        -not_before $from -not_after $until -extfile ext.cnf -extensions "$5" -out "$1.pem" 2>/dev/null
}

self root root
issue leaf leaf a leaf server
issue a a b Same ca
issue b1 b c Same ca
issue b2 b c Same ca
issue b3 b root Same ca
issue c1 c other Same ca
issue c2 c other Same ca
issue c3 c a Same ca

for name in root leaf a b1 b2 b3 c1 c2 c3; do
    echo "== $name"
    openssl x509 -in "$name.pem"
done
