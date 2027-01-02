#!/usr/bin/env bash
# The client of TLS 1.3 and 1.2 of `std.tls` against servers of OpenSSL (`s_server`) and of Go
# (`crypto/tls`) on this machine (choices 3372, 3382 and 3383), interpreted and built. In each
# version: each suite, ECDHE over P-256, servers of P-256, P-384, RSA-2048 and Ed25519, a chain with
# its intermediate, ALPN, a certificate asked of the client; in 1.3 a request to try again, an
# address, ALPN refused, a wrong name, a wrong root, and a server of 1.2 to a client of 1.3 alone;
# in 1.2 PKCS #1 v1.5, and the refusals of a server without the extended master secret and of one
# that signs with SHA-1 alone; in 1.3 a certificate whose key may not sign; the system's roots,
# and on Linux those of `SSL_CERT_FILE` and `SSL_CERT_DIR`, read again when the file changes, and
# none found; 1 MiB each way through Go in each version; coming back by a ticket (choice 4713) to servers
# of OpenSSL and Go, with each hash, asked to try again, to one that gives none, to one of 1.2, and never past
# the end of the certificate the first connection showed; 4 MiB from a client that only writes and closes
# (choice 4725), every byte of which OpenSSL has to read. Each line is compared
# with what it should be; any other ends the run with 1.
#   bash tools/tls_live/run.sh [sg] [--system]
# from interpreter/, with `sg` built (target/release/sg by default). With `--system`, only the
# system's cases, and on macOS and Windows the root of these servers is put in the system's trust
# for connections the system takes and refuses, then taken out: that asks for an administrator
# (sudo on macOS, an elevated shell on Windows), as the `tls` workflow is on GitHub's machines. Go
# is not needed then.
set -euo pipefail
# Git's bash on Windows takes an argument that starts with `/` for a path and rewrites it; a subject
# is not one.
export MSYS2_ARG_CONV_EXCL="/CN="
here=$(cd "$(dirname "$0")" && pwd)
sg=$(cd "$(dirname "${1:-target/release/sg}")" && pwd)/$(basename "${1:-target/release/sg}")
only_system=false
if [ "${2:-}" = --system ]; then only_system=true; fi
work=$(mktemp -d)
pids=()
# A program run for at most $1 seconds, by perl, which every system here has (GitHub's macOS has no
# `timeout`); past them it is stopped by SIGALRM.
within() {
  local seconds=$1; shift
  perl -e 'alarm shift @ARGV; exec @ARGV or die "cannot run $ARGV[0]: $!\n"' "$seconds" "$@"
}
trusted=""
untrust() {
  case "$trusted" in
  macos) within 60 sudo security delete-certificate -c "$root_name" -t /Library/Keychains/System.keychain >/dev/null 2>&1 || true ;;
  windows) within 60 certutil -delstore Root "$root_name" >/dev/null 2>&1 || true ;;
  esac
  trusted=""
}
trap 'kill "${pids[@]}" 2>/dev/null || true; untrust; rm -rf "$work"' EXIT
cd "$work"
# A name of the root no other root has, for the system's trust it may be put in and taken out of.
root_name="sg-lang test root $(date +%s)-$RANDOM"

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
[no_signing]
basicConstraints=critical,CA:FALSE
keyUsage=critical,keyEncipherment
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
openssl req -x509 -new -key root.key -subj "/CN=$root_name" -days 2 -config ext.cnf -extensions ca -out root.pem 2>/dev/null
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
key noSigning p256
openssl req -new -key noSigning.key -subj "/CN=noSigning" -config ext.cnf -out noSigning.csr 2>/dev/null
openssl x509 -req -in noSigning.csr -CA root.pem -CAkey root.key -set_serial 30 -days 2 -extfile ext.cnf -extensions no_signing -out noSigning.pem 2>/dev/null
key leaf p256
openssl req -new -key leaf.key -subj "/CN=leaf" -config ext.cnf -out leaf.csr 2>/dev/null
openssl x509 -req -in leaf.csr -CA mid.pem -CAkey mid.key -sha384 -set_serial 20 -days 2 -extfile ext.cnf -extensions server -out leaf.pem 2>/dev/null

cp "$here/client.sg" "$here/echo.go" "$here/go.mod" .
"$sg" build --release client.sg -o client-built >/dev/null
if ! $only_system; then go build -o echo-server . 2>&1; fi

failed=0
# A port below 32768, where Linux begins the ports it gives this machine's own connections, so that
# none of them holds the one chosen.
port=$((20000 + RANDOM % 12000))
# The variables of the environment the client of the next cases runs with.
with=()
# case <name> <expected> <server's arguments> -- <client's arguments>
case_() {
  local name=$1 expected=$2; shift 2
  local server=() client=()
  while [ "$1" != -- ]; do server+=("$1"); shift; done
  shift; client=("$@")
  local mode=get accepts=1
  if [ "${client[0]}" = get13 ]; then mode=get13; client=("${client[@]:1}"); fi
  if [ "${client[0]}" = reread ]; then mode=reread accepts=2; client=("${client[@]:1}"); fi
  if [ "${client[0]}" = back ]; then mode=back accepts=$(($# - 2)); client=("${client[@]:1}"); fi
  for how in ${modes:-interpreted built}; do
    port=$((port + 1))
    openssl s_server -accept "127.0.0.1:$port" -www -naccept $accepts "${server[@]}" > "server-$port.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 50); do grep -q ACCEPT "server-$port.log" 2>/dev/null && break; sleep 0.1; done
    local got
    if [ $how = interpreted ]; then
      got=$(within 60 env ${with[@]+"${with[@]}"} "$sg" client.sg $mode "${client[0]}" "127.0.0.1:$port" "${client[@]:1}" 2>&1 || true)
    else
      got=$(within 60 env ${with[@]+"${with[@]}"} ./client-built $mode "${client[0]}" "127.0.0.1:$port" "${client[@]:1}" 2>&1 || true)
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
if ! $only_system; then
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
case_ "a key that may not sign" "refused: NotForServers" -tls1_3 -cert noSigning.pem -key noSigning.key -- root.pem localhost
# Coming back by a ticket: one connection, then one after each wait of some milliseconds.
case_ "back by tickets" "first, back, back" -tls1_3 -cert p256.pem -key p256.key -- back root.pem localhost 0 0
case_ "back by tickets, SHA-384" "first, back, back" -tls1_3 -cert rsa.pem -key rsa.key -ciphersuites TLS_AES_256_GCM_SHA384 -- back root.pem localhost 0 0
case_ "back by tickets, tried again" "first, back, back" -tls1_3 -cert p256.pem -key p256.key -groups P-384 -- back root.pem localhost 0 0
case_ "a server that gives no tickets" "first, first" -tls1_3 -num_tickets 0 -cert p256.pem -key p256.key -- back root.pem localhost 0
case_ "1.2, where nobody comes back" "first, first" -tls1_2 -cert p256.pem -key p256.key -- back root.pem localhost 0
# A certificate that ends in some seconds, and a ticket it was shown for: `openssl ca` writes its end in every
# version of OpenSSL.
ending() {
  : > index.txt
  rm -f index.txt.attr
  openssl ca -batch -config ca.cnf -cert root.pem -keyfile root.key -in p256.csr -out ending.pem -notext \
    -startdate "$(date -u +%y%m%d)000000Z" -enddate "$(perl -MPOSIX -e 'print strftime("%y%m%d%H%M%SZ", gmtime(time + shift))' "$1")" -extfile ext.cnf -extensions server 2>/dev/null
}
cat > ca.cnf <<'CNF'
[ca]
default_ca=here
[here]
database=index.txt
new_certs_dir=.
default_md=sha256
policy=names
unique_subject=no
rand_serial=yes
[names]
commonName=supplied
CNF
# It is good through the whole of the second it names as its end, so the last connection waits for the one after.
for how in interpreted built; do
  ending 4
  modes=$how case_ "no ticket past the end of its certificate" "first, back, refused: Expired" -tls1_3 -cert ending.pem -key p256.key -- back root.pem localhost 0 5200
done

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
# A key that may not sign is not asked of 1.2 here: OpenSSL will not sign ECDHE with it and ends the
# handshake itself (`tests/std/tls/ok_tls12_client.sg` serves one).

fi
# The system's roots (choice 3388): on Linux the file `SSL_CERT_FILE` names, else the folders
# `SSL_CERT_DIR` names, else the system's own file, where the root of these servers is not.
case_ "the system's roots, which do not hold this root" "refused: NoPathToRoot" -tls1_3 -cert p256.pem -key p256.key -- - localhost
if [ "$(uname)" = Linux ]; then
  mkdir empty folder
  cp root.pem folder/root.pem
  with=(SSL_CERT_FILE="$work/root.pem")
  case_ "SSL_CERT_FILE" "$(ok Tls13 Aes128Gcm X25519 EcdsaP256Sha256)" -tls1_3 -cert p256.pem -key p256.key -ciphersuites TLS_AES_128_GCM_SHA256 -- - localhost
  with=(SSL_CERT_FILE="$work/other.pem")
  case_ "SSL_CERT_FILE of another root" "refused: NoPathToRoot" -tls1_3 -cert p256.pem -key p256.key -- - localhost
  with=(SSL_CERT_FILE="$work/missing.pem" SSL_CERT_DIR="$work/empty")
  case_ "no roots found" "refused: a read or a write failed: not found" -tls1_3 -cert p256.pem -key p256.key -- - localhost
  with=(SSL_CERT_FILE="$work/missing.pem" SSL_CERT_DIR="$work/empty:$work/folder")
  case_ "SSL_CERT_DIR" "$(ok Tls13 Aes128Gcm X25519 EcdsaP256Sha256)" -tls1_3 -cert p256.pem -key p256.key -ciphersuites TLS_AES_128_GCM_SHA256 -- - localhost
  with=(SSL_CERT_FILE="$work/changing.pem")
  case_ "SSL_CERT_FILE changed between two connections" "refused: NoPathToRoot
connected (Tls13)" -tls1_3 -cert p256.pem -key p256.key -- reread "$work/changing.pem" localhost other.pem root.pem
  with=()
fi
# The system's own check, on macOS and Windows, with the root in its trust (choice 3389).
if $only_system; then
  case "$(uname)" in
  Darwin)
    sudo security add-trusted-cert -d -r trustRoot -p ssl -k /Library/Keychains/System.keychain root.pem
    trusted=macos ;;
  MINGW* | MSYS* | CYGWIN*)
    certutil -addstore -f Root root.pem >/dev/null
    trusted=windows ;;
  esac
  if [ -n "$trusted" ]; then
    case_ "the system's trust, which holds this root" "$(ok Tls13 Aes128Gcm X25519 EcdsaP256Sha256)" -tls1_3 -cert p256.pem -key p256.key -ciphersuites TLS_AES_128_GCM_SHA256 -- - localhost
    case_ "the system's trust, 1.2" "$(ok Tls12 Aes128Gcm X25519 EcdsaP256Sha256)" -tls1_2 -cert p256.pem -key p256.key -cipher ECDHE-ECDSA-AES128-GCM-SHA256 -- - localhost
    case_ "the system's trust, through an intermediate" "$(ok Tls13 Aes128Gcm X25519 EcdsaP256Sha256)" -tls1_3 -cert leaf.pem -key leaf.key -cert_chain mid.pem -ciphersuites TLS_AES_128_GCM_SHA256 -- - localhost
    case_ "the system's trust, another name" "refused: NotForName" -tls1_3 -cert p256.pem -key p256.key -- - example.com
    case_ "the system's trust, the intermediate not sent" "refused: NoPathToRoot" -tls1_3 -cert leaf.pem -key leaf.key -- - localhost
    case_ "the system's trust, a key that may not sign" "refused: NotForServers" -tls1_3 -cert noSigning.pem -key noSigning.key -- - localhost
    untrust
  fi
  exit $failed
fi

# A client that writes and closes, reading nothing (choice 4725): OpenSSL sends its tickets after the handshake, and
# what was written last arrives all the same. The server prints what it reads, and ends once its input has.
mkfifo held
exec 9<>held
bytes=4194304
for how in interpreted built; do
  port=$((port + 1))
  openssl s_server -accept "127.0.0.1:$port" -naccept 1 -tls1_3 -cert p256.pem -key p256.key <&9 > "server-$port.log" 2>&1 &
  server=$!
  pids+=($server)
  for _ in $(seq 50); do grep -q ACCEPT "server-$port.log" 2>/dev/null && break; sleep 0.1; done
  if [ $how = interpreted ]; then
    got=$(within 60 "$sg" client.sg only root.pem "127.0.0.1:$port" localhost $bytes 2>&1 || true)
  else
    got=$(within 60 ./client-built only root.pem "127.0.0.1:$port" localhost $bytes 2>&1 || true)
  fi
  for _ in $(seq 100); do kill -0 $server 2>/dev/null || break; sleep 0.1; done
  arrived=$(LC_ALL=C tr -dc '\007' < "server-$port.log" | wc -c | tr -d ' ')
  if [ "$got" = "wrote and closed" ] && [ "$arrived" = $bytes ]; then
    echo "ok    a client that only writes ($how)"
  else
    echo "FAIL  a client that only writes ($how): $got, $arrived of $bytes bytes arrived"
    failed=1
  fi
done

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
      got=$(within 120 "$sg" client.sg echo root.pem "127.0.0.1:$port" localhost h2 http/1.1 2>&1 || true)
    else
      got=$(within 60 ./client-built echo root.pem "127.0.0.1:$port" localhost h2 http/1.1 2>&1 || true)
    fi
    # shellcheck disable=SC2053
    if [[ $got == $expected ]]; then
      echo "ok    Go $version, 1 MiB each way ($how)"
    else
      echo "FAIL  Go $version, 1 MiB each way ($how): $got, not $expected"
      failed=1
    fi
    expected_back="first, back, back"
    if [ $version = 1.2 ]; then expected_back="first, first, first"; fi
    if [ $how = interpreted ]; then
      got=$(within 60 "$sg" client.sg back root.pem "127.0.0.1:$port" localhost 0 0 2>&1 || true)
    else
      got=$(within 60 ./client-built back root.pem "127.0.0.1:$port" localhost 0 0 2>&1 || true)
    fi
    if [ "$got" = "$expected_back" ]; then
      echo "ok    Go $version, back by tickets ($how)"
    else
      echo "FAIL  Go $version, back by tickets ($how): $got, not $expected_back"
      failed=1
    fi
  done
done
exit $failed
