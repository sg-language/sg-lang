#!/bin/sh
# Writes ok_certificate.in: the certificates `ok_certificate.sg` checks, made by OpenSSL 3.4 or later
# (for -not_before and -not_after), each a line `== name` and its PEM. Their keys are made in a
# folder of the moment and thrown away, so that no key is kept in the repository. Each is valid
# from 2026 to 2036 but those made to be out of their time, and the test checks them in 2027.
#
#   sh tests/std/tls/certificates.sh > tests/std/tls/ok_certificate.in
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
[ca0]
basicConstraints=critical,CA:TRUE,pathlen:0
keyUsage=critical,keyCertSign,cRLSign
[ca_constrained]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
nameConstraints=critical,permitted;DNS:example.com,excluded;DNS:bad.example.com,permitted;IP:192.0.2.0/255.255.255.0
[ca_mail]
basicConstraints=critical,CA:TRUE
keyUsage=critical,keyCertSign,cRLSign
nameConstraints=critical,permitted;email:example.com
[ca_no_sign]
basicConstraints=critical,CA:TRUE
keyUsage=critical,digitalSignature
[server]
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth
subjectAltName=DNS:api.example.com,DNS:*.example.org,DNS:Mixed.Example.NET,IP:192.0.2.1,IP:2001:db8::1
[client]
basicConstraints=critical,CA:FALSE
extendedKeyUsage=clientAuth
subjectAltName=DNS:api.example.com
[plain]
subjectAltName=DNS:api.example.com
[critical]
subjectAltName=DNS:api.example.com
1.3.6.1.4.1.99999.1=critical,ASN1:NULL
[inside]
subjectAltName=DNS:api.example.com,IP:192.0.2.7
[outside]
subjectAltName=DNS:api.example.org
[excluded]
subjectAltName=DNS:www.bad.example.com
[wild_excluded]
subjectAltName=DNS:*.example.com
[mail]
subjectAltName=DNS:api.example.com,email:a@example.com
[forever]
subjectAltName=DNS:forever.example.com
EOF

key() {
    case "$2" in
    p256) openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out "$1.key" ;;
    p384) openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-384 -out "$1.key" ;;
    ed25519) openssl genpkey -algorithm ED25519 -out "$1.key" ;;
    rsa) openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out "$1.key" ;;
    esac 2>/dev/null
}

# root name key-kind hash
root() {
    key "$1" "$2"
    openssl req -x509 -new -key "$1.key" -subj "/CN=$1" $3 -not_before $from -not_after $until \
        -config ext.cnf -extensions ca -out "$1.pem" 2>/dev/null
}

# issue name key-kind issuer section hash [not-before not-after]
issue() {
    key "$1" "$2"
    openssl req -new -key "$1.key" -subj "/CN=$1" -out "$1.csr" -config ext.cnf 2>/dev/null
    openssl x509 -req -in "$1.csr" -CA "$3.pem" -CAkey "$3.key" -set_serial 0x$(openssl rand -hex 8) $5 \
        -not_before "${6:-$from}" -not_after "${7:-$until}" -extfile ext.cnf -extensions "$4" -out "$1.pem" 2>/dev/null
}

root root p256 -sha256
issue mid p384 root ca -sha256
issue server rsa mid server -sha384
issue expired p256 mid server -sha384 20260101000000Z 20260601000000Z
issue future p256 mid server -sha384 20280101000000Z 20300101000000Z
issue client p256 mid client -sha384
issue noUses p256 mid plain -sha384
issue critical p256 mid critical -sha384
issue sha1 p256 mid plain -sha1
issue byServer p256 server plain -sha256
issue forever p256 mid forever -sha384 $from 99991231235959Z
issue noSign p256 root ca_no_sign -sha256
issue underNoSign p256 noSign plain -sha256
issue mid0 p256 root ca0 -sha256
issue below0 p256 mid0 ca -sha256
issue leafBelow0 p256 below0 plain -sha256
issue constrained p256 root ca_constrained -sha256
issue inside p256 constrained inside -sha256
issue outside p256 constrained outside -sha256
issue excluded p256 constrained excluded -sha256
issue wildExcluded p256 constrained wild_excluded -sha256
issue mailCa p256 root ca_mail -sha256
issue mailLeaf p256 mailCa mail -sha256
issue plainUnderMail p256 mailCa plain -sha256
root edRoot ed25519 ""
issue edLeaf ed25519 edRoot plain ""
root rsaRoot rsa -sha256
issue pss p256 rsaRoot plain "-sha256 -sigopt rsa_padding_mode:pss -sigopt rsa_pss_saltlen:digest"
issue pkcs1 p384 rsaRoot plain -sha512
root other p256 -sha256

for name in root mid server expired future client noUses critical sha1 byServer forever noSign underNoSign \
    mid0 below0 leafBelow0 constrained inside outside excluded wildExcluded mailCa mailLeaf plainUnderMail \
    edRoot edLeaf rsaRoot pss pkcs1 other; do
    echo "== $name"
    openssl x509 -in "$name.pem"
done
