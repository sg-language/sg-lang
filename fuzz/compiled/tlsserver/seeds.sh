# The first corpus of `tlsserver` compiled: what a client sends before its keys, after a first byte
# that chooses how it is read (see harness.sg): a client's hello with a share of X25519, one with a
# share of P-256, one with no share (which the server asks to try again) followed by a second hello,
# one that names a server, offers protocols and passes a value of GREASE, one with early data, one of
# TLS 1.2 alone, and an alert; each hello followed by a change of cipher spec and a record that does
# not open. With a ticket of the server (111 bytes `T`, which the harness writes one over): shown alone, after one
# of nobody's, to a hello the server asks to have again, and with no mode. Then hellos of TLS 1.2 without `supported_versions`, which the server answers in the
# clear: one with the extended master secret, its share of X25519 and the change of cipher spec
# after it, one that also names a server and offers protocols, one with the signal of safe
# renegotiation in its suites, and one with the signal of a fallback.
#   bash seeds.sh <repository> <corpus>
set -euo pipefail
repeat() { local out=""; for _ in $(seq 1 "$2"); do out="$out$1"; done; printf '%s' "$out"; }
ext() { printf '%04x%04x%s' "$1" $((${#2} / 2)) "$2"; }
# A record of the client's hello: its extensions in hex.
hello() {
  local body="0303$(repeat 03 32)20$(repeat 09 32)000613011302130301""00$(printf '%04x' $((${#1} / 2)))$1"
  local message="01$(printf '%06x' $((${#body} / 2)))$body"
  printf '160301%04x%s' $((${#message} / 2)) "$message"
}
versions=$(ext 43 0403040303)
groups=$(ext 10 0006001d00170018)
schemes=$(ext 13 00080403080708040503)
x25519=$(ext 51 "0024001d0020$(repeat 09 32)")
p256=$(ext 51 "004500170041$(repeat 04 1)$(repeat 0a 64)")
none=$(ext 51 0000)
name=$(ext 0 "000c0000096c6f63616c686f7374")
alpn=$(ext 16 "000c02683208687474702f312e31")
grease=$(ext $((0x0a0a)) "")
early=$(ext 42 "")
modes=$(ext 45 020100)
ticket="006f$(repeat 54 111)00000005"
other="0028$(repeat aa 40)00000005"
binder="20$(repeat bb 32)"
shown=$(ext 41 "0075${ticket}0021$binder")
after="140303000101170303002$(printf '%x' 1)$(repeat ab 33)"
retry="$(hello "$versions$groups$schemes$none")$(hello "$versions$groups$schemes$x25519")"
# A record of a client's hello of TLS 1.2: its suites and its extensions in hex.
hello12() {
  local body="0303$(repeat 03 32)00$(printf '%04x' $((${#1} / 2)))$1""0100$(printf '%04x' $((${#2} / 2)))$2"
  local message="01$(printf '%06x' $((${#body} / 2)))$body"
  printf '160301%04x%s' $((${#message} / 2)) "$message"
}
suites12=c02bc02fcca9c02c
master=$(ext 23 "")
renegotiation=$(ext $((0xff01)) 00)
points=$(ext 11 0100)
exchange="16030300251000002120$(repeat 09 32)"
again="$(hello "$name$versions$groups$schemes$none$modes$shown")$(hello "$name$versions$groups$schemes$x25519$modes$shown")"
i=0
for how in 00 01 02 03 07 0c 10 13 1c; do
  for record in "$(hello "$versions$groups$schemes$x25519")$after" "$(hello "$versions$groups$schemes$p256")$after" \
      "$(hello "$name$versions$groups$schemes$x25519$modes$shown")$after" "$again$after" \
      "$(hello "$name$versions$groups$schemes$x25519$modes$(ext 41 "00a3$other${ticket}0042$binder$binder")")$after" \
      "$(hello "$name$versions$groups$schemes$x25519$shown")$after" \
      "$retry$after" "$(hello "$name$versions$groups$schemes$x25519$alpn$grease")$after" \
      "$(hello "$versions$groups$schemes$x25519$early")" "$(hello "$(ext 43 020303)$groups$schemes$x25519")" 15030300020228 \
      "$(hello12 $suites12 "$master$renegotiation$points$groups$schemes")$exchange$after" \
      "$(hello12 $suites12 "$name$master$renegotiation$points$groups$schemes$alpn")$exchange$after" \
      "$(hello12 "${suites12}00ff" "$master$points$groups$schemes")$exchange$after" \
      "$(hello12 "${suites12}5600" "$master$renegotiation$points$groups$schemes")"; do
    i=$((i + 1))
    printf '%s%s' "$how" "$record" | perl -ne 'print pack("H*", $_)' > "$2/seed-$i"
  done
done
