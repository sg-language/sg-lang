# The first corpus of `http2client` compiled: what a server of HTTP/2 sends, each after five first
# bytes (choice 3517): its settings and an answer of a length on each of the client's five
# streams; answers without a body; a head continued by `CONTINUATION`; the first stream refused;
# a `GOAWAY` above the first; an answer of 100 before 200; trailers; a body in gzip; and settings
# that take one stream with a window of 16 bytes, a `PING` and windows opened. The first bytes:
# one request, the defaults (0); five, a byte at a read (0x1a); three, the small limits, 9 bytes
# at a read, opened (0x35); five, the first waiting on the thread (0x58); two, 64 bytes at a read,
# opened, waiting (0x6e).  bash seeds.sh <repository> <corpus>
set -euo pipefail

# A frame: its kind, its flags, its stream and its payload, each in hexadecimal.
frame() {
  local payload=$4
  printf '%06x%02x%02x%08x%s' $((${#payload} / 2)) "$1" "$2" "$3" "$payload"
}
hex() { printf '%s' "$1" | od -An -v -tx1 | tr -d ' \n'; }

settings="$(frame 4 0 0 '')$(frame 4 1 0 '')"
# `:status 200` with `content-length 5`, and `:status 200` alone.
head=885c01$(hex 5)
bare=88
# `:status 100`, written whole.
early=08$(printf '%02x' 3)$(hex 100)
# `grpc-status 0` as trailers.
trailer=0000$(printf '%02x' 11)$(hex grpc-status)01$(hex 0)
gzip=$(printf 'hello' | gzip -c -n | od -An -v -tx1 | tr -d ' \n')
packed=885a04$(hex gzip)

answers=""
for id in 1 3 5 7 9; do
  answers="$answers$(frame 1 4 $id "$head")$(frame 0 1 $id "$(hex hello)")"
done
bodiless=""
for id in 1 3 5 7 9; do
  bodiless="$bodiless$(frame 1 5 $id "$bare")"
done

i=0
for connection in \
  "$settings$answers" \
  "$settings$bodiless" \
  "$settings$(frame 1 0 1 "${head:0:2}")$(frame 9 4 1 "${head:2}")$(frame 0 1 1 "$(hex hello)")" \
  "$settings$(frame 3 0 1 00000007)$answers" \
  "$settings$(frame 7 0 0 0000000100000000)$answers" \
  "$settings$(frame 1 4 1 "$early")$(frame 1 4 1 "$head")$(frame 0 1 1 "$(hex hello)")" \
  "$settings$(frame 1 4 1 "$bare")$(frame 0 0 1 "$(hex hello)")$(frame 1 5 1 "$trailer")" \
  "$settings$(frame 1 4 1 "$packed")$(frame 0 1 1 "$gzip")" \
  "$(frame 4 0 0 000300000001000400000010)$(frame 4 1 0 '')$(frame 6 0 0 0102030405060708)$(frame 8 0 0 00100000)$(frame 8 0 1 00100000)$answers"; do
  for how in 00 1a 35 58 6e; do
    i=$((i + 1)); printf '%s%s' "$how" "$connection" | xxd -r -p > "$2/seed-$i"
  done
done
