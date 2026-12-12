# The first corpus of `tlsclient` compiled: what a server sends before its keys, after a first byte
# that chooses how it is read (see harness.sg): a server's hello with a share of X25519, a request to
# try again with P-256 and one with a cookie, each followed by a change of cipher spec and a record
# that does not open; an alert; a hello without the version of TLS 1.3.
#   bash seeds.sh <repository> <corpus>
set -euo pipefail
repeat() { local out=""; for _ in $(seq 1 "$2"); do out="$out$1"; done; printf '%s' "$out"; }
# A record of the server's hello: its random and its extensions, both in hex.
hello() {
  local body="0303$1""20$(repeat 00 32)1301""00$(printf '%04x' $((${#2} / 2)))$2"
  local message="02$(printf '%06x' $((${#body} / 2)))$body"
  printf '160303%04x%s' $((${#message} / 2)) "$message"
}
retry=cf21ad74e59a6111be1d8c021e65b891c2a211167abb8c5e079e09e2c8a8339c
random=$(repeat 07 32)
versions=002b00020304
share="00330024001d0020$(repeat 09 32)"
after="140303000101170303002$(printf '%x' 1)$(repeat ab 33)"
i=0
for how in 00 01 02 03 07 0c; do
  for record in "$(hello "$random" "$versions$share")$after" "$(hello "$retry" "${versions}003300020017")$after" \
      "$(hello "$retry" "${versions}002c000700056372756d62")$after" 15030300020228 "$(hello "$random" "$share")"; do
    i=$((i + 1))
    printf '%s%s' "$how" "$record" | perl -ne 'print pack("H*", $_)' > "$2/seed-$i"
  done
done
