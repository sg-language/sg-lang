#!/usr/bin/env bash
# `std.http`'s HttpClient against bodies that Go's compress/gzip, compress/zlib and compress/flate
# write, over net/http on this machine (choices 3489, 3490 and 3493): gzip, deflate in zlib's format
# and bare, at the levels Go has (stored, fastest, best, Huffman only), in chunks as Go writes them
# and flushed every 64 KB, a body of 20 MB, an empty one and one of one byte, and two members of
# gzip; each read whole and as a stream, by the client interpreted and built. Then the other way
# (choices 3491 and 3493): Go's client asks std.http's HttpServer, interpreted and built, which
# compresses its answers, for text of up to 20 MB (1 MB interpreted) whole, in parts, flushed and
# not, and of a length said first, and opens what comes, Go's own way and asking for gzip, deflate
# and neither itself. What each opened is held to the SHA-256 the server says; any other ends the
# run with 1.
#   bash tools/compression_live/run.sh [sg]
# from interpreter/, with `sg` built (target/release/sg by default) and Go.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
sg=$(cd "$(dirname "${1:-target/release/sg}")" && pwd)/$(basename "${1:-target/release/sg}")
work=$(mktemp -d)
pid=
trap '[ -n "$pid" ] && kill "$pid" 2>/dev/null; rm -rf "$work"' EXIT
cd "$work"
cp -R "$here/client.sg" "$here/server.sg" "$here/go.mod" "$here/goserver" "$here/goclient" .
"$sg" build --release client.sg -o client-built >/dev/null
"$sg" build --release server.sg -o server-built >/dev/null
go build -o go-server ./goserver 2>&1
go build -o go-client ./goclient 2>&1

port=$((20000 + RANDOM % 20000))
./go-server "127.0.0.1:$port" > server.log 2>&1 &
pid=$!
for _ in $(seq 100); do nc -z 127.0.0.1 "$port" 2>/dev/null && break; sleep 0.1; done
failed=0
for how in interpreted built; do
  if [ $how = interpreted ]; then
    run=("$sg" client.sg)
  else
    run=(./client-built)
  fi
  if perl -e 'alarm 600; exec @ARGV' "${run[@]}" "http://127.0.0.1:$port" > client.log 2>&1 && ! grep -q '^FAIL' client.log; then
    sed "s/^ok /ok    ($how, from Go) /" client.log
  else
    echo "FAIL  ($how, from Go):"
    cat client.log server.log
    failed=1
  fi
done
kill -TERM "$pid" 2>/dev/null || true
wait "$pid" 2>/dev/null || true
pid=

for how in interpreted built; do
  if [ $how = interpreted ]; then
    run=("$sg" server.sg)
    largest=1000000
  else
    run=(./server-built)
    largest=20000000
  fi
  port=$((20000 + RANDOM % 20000))
  "${run[@]}" "$port" > server.log 2>&1 &
  pid=$!
  for _ in $(seq 100); do nc -z 127.0.0.1 "$port" 2>/dev/null && break; sleep 0.1; done
  if perl -e 'alarm 600; exec @ARGV' ./go-client "http://127.0.0.1:$port" "$largest" > client.log 2>&1; then
    sed "s/^ok /ok    ($how, to Go) /" client.log
  else
    echo "FAIL  ($how, to Go):"
    cat client.log server.log
    failed=1
  fi
  kill -TERM "$pid" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
  pid=
done
exit $failed
