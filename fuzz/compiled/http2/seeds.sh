# The first corpus of `http2` compiled: connections of HTTP/2 by prior knowledge, each after the
# preface and an empty `SETTINGS`, and a request of HTTP/1.1, each after six first bytes (choices
# 3509 to 3518): the defaults, bodies by 4096 bytes, an answer of 20 bytes (0); the small limits, a
# byte at a read (3); 9 bytes at a read, bodies by 1 byte, a large answer (0x2c); the small limits,
# 64 bytes at a read, bodies as forms, trailers (0x55); bodies not read, a large answer with
# trailers (0x78); and HTTP/1.1 beside HTTP/2 (0x80).  bash seeds.sh <repository> <corpus>
set -euo pipefail

# A frame: its kind, its flags, its stream and its payload, each in hexadecimal.
frame() {
  local payload=$4
  printf '%06x%02x%02x%08x%s' $((${#payload} / 2)) "$1" "$2" "$3" "$payload"
}
hex() { printf '%s' "$1" | od -An -v -tx1 | tr -d ' \n'; }

preface=$(hex 'PRI * HTTP/2.0')0d0a0d0a$(hex 'SM')0d0a0d0a$(frame 4 0 0 '')
# GET / with `:authority a`, and POST /echo of a form.
get=8286844101$(hex a)
post=838644$(printf '%02x' 5)$(hex /echo)4101$(hex a)5f$(printf '%02x' 33)$(hex application/x-www-form-urlencoded)
form=$(hex 'a=1&b=h%C3%A9+x')

i=0
for connection in \
  "$preface$(frame 1 5 1 "$get")" \
  "$preface$(frame 1 4 1 "$post")$(frame 0 0 1 "$form")$(frame 0 1 1 "")$(frame 1 5 3 "$get")" \
  "$preface$(frame 4 0 0 000300000001000400000010)$(frame 1 5 1 "$get")$(frame 8 0 0 00010000)$(frame 8 0 1 00010000)$(frame 6 0 0 0102030405060708)" \
  "$preface$(frame 1 1 1 "${get:0:6}")$(frame 9 0 1 "${get:6}")$(frame 9 4 1 '')$(frame 3 0 1 00000008)" \
  "$preface$(frame 1 5 1 "$get")$(frame 3 0 1 00000008)$(frame 1 5 3 "$get")$(frame 3 0 3 00000008)$(frame 1 5 5 "$get")$(frame 7 0 0 0000000000000000)" \
  "$preface$(frame 1 4 1 "$post")$(frame 0 8 1 03${form}000000)$(frame 1 5 1 $(hex x))$(frame 2 0 1 0000000010)"; do
  for how in 00 03 2c 55 78 80; do
    i=$((i + 1)); printf '%s%s' "$how" "$connection" | xxd -r -p > "$2/seed-$i"
  done
done
for how in 80 81 9a; do
  i=$((i + 1))
  { printf '%s' "$how" | xxd -r -p; printf '%b' 'POST / HTTP/1.1\r\nHost: a\r\nContent-Length: 3\r\n\r\nabcGET / HTTP/1.1\r\nHost: a\r\n\r\n'; } > "$2/seed-$i"
done
