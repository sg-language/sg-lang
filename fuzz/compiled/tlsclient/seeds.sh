# The first corpus of `tlsclient` compiled: what a server sends before its keys, after a first byte
# that chooses how it is read (see harness.sg): a server's hello with a share of X25519, a request to
# try again with P-256 and one with a cookie, each followed by a change of cipher spec and a record
# that does not open; an alert; a hello without the version of TLS 1.3; and the whole first flight of
# a server of TLS 1.2, in the clear: its hello with the extended master secret, a certificate that
# holds the key the harness pins (its signature not checked, as a pinned key alone checks none), its
# share of X25519 signed by Ed25519 with a signature that does not check, and the end of its hellos. Then
# what a server answers to a ticket the client shows (choice 4713): it takes the first and only one, one the
# client did not show, one with a suite of another hash, and one after a request to try again.
#   bash seeds.sh <repository> <corpus>
set -euo pipefail
repeat() { local out=""; for _ in $(seq 1 "$2"); do out="$out$1"; done; printf '%s' "$out"; }
# A record of the server's hello: its random and its extensions, both in hex.
hello() {
  local body="0303$1""20$(repeat 00 32)${3:-1301}00$(printf '%04x' $((${#2} / 2)))$2"
  local message="02$(printf '%06x' $((${#body} / 2)))$body"
  printf '160303%04x%s' $((${#message} / 2)) "$message"
}
retry=cf21ad74e59a6111be1d8c021e65b891c2a211167abb8c5e079e09e2c8a8339c
random=$(repeat 07 32)
versions=002b00020304
share="00330024001d0020$(repeat 09 32)"
# TLS 1.2: a certificate of Ed25519 whose key is the one pinned, 32 bytes 0x09.
cert=3082010d3081c0a0030201020214211de81f38c711c63c3fb93a176270a093a248d9300506032b6570300c310a300806035504030c01663020170d3236313231323135333134315a180f32313236313131383135333134315a300c310a300806035504030c0166302a300506032b65700321000909090909090909090909090909090909090909090909090909090909090909a3323030301d0603551d0e04160414ded1d908d5f8515903d36c324b3d53b6c920edf7300f0603551d130101ff040530030101ff300506032b65700341007f8ad3bc17069ad8d3cf8cd1c8f3bf1107b64ba91ada1a6855e1eef7128547c6a34dc4b9502e65b1caa9d2be20fcb747a0bc1a347b8d01aff8cb1385de6d5c07
message() { printf '%s%06x%s' "$1" $((${#2} / 2)) "$2"; }
body12="0303$random""20$(repeat 00 32)c02b00000900170000ff01000100"
certificates="$(printf '%06x%s' $((${#cert} / 2)) "$cert")"
exchange="03001d20$(repeat 09 32)08070040$(repeat 5a 64)"
flight="$(message 02 "$body12")$(message 0b "$(printf '%06x%s' $((${#certificates} / 2)) "$certificates")")$(message 0c "$exchange")0e000000"
tls12="$(printf '160303%04x%s' $((${#flight} / 2)) "$flight")"
after="140303000101170303002$(printf '%x' 1)$(repeat ab 33)"
back=002900020000
# The generator of P-256, a point a client takes as a share.
generator=046b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c2964fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5
i=0
for how in 00 01 02 03 07 0c 10 13 1c; do
  for record in "$(hello "$random" "$versions$share")$after" "$(hello "$retry" "${versions}003300020017")$after" \
      "$(hello "$random" "$versions$share$back")$after" "$(hello "$random" "$versions${share}002900020001")$after" \
      "$(hello "$random" "$versions$share$back" 1302)$after" \
      "$(hello "$retry" "${versions}003300020017")$(hello "$random" "${versions}0033004500170041$generator$back")$after" \
      "$(hello "$retry" "${versions}002c000700056372756d62")$after" 15030300020228 "$(hello "$random" "$share")" "$tls12"; do
    i=$((i + 1))
    printf '%s%s' "$how" "$record" | perl -ne 'print pack("H*", $_)' > "$2/seed-$i"
  done
done
