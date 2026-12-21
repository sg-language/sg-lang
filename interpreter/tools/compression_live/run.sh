#!/usr/bin/env bash
# `std.http`'s HttpClient against bodies that Go's compress/gzip, compress/zlib and compress/flate
# write, over net/http on this machine (choices 3489, 3490 and 3493): gzip, deflate in zlib's format
# and bare, at the levels Go has (stored, fastest, best, Huffman only), in chunks as Go writes them
# and flushed every 64 KB, a body of 20 MB, an empty one and one of one byte, and two members of
# gzip; each read whole and as a stream, by the client interpreted and built. What each opened is
# held to the SHA-256 the server says; any other ends the run with 1.
#   bash tools/compression_live/run.sh [sg]
# from interpreter/, with `sg` built (target/release/sg by default) and Go.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
sg=$(cd "$(dirname "${1:-target/release/sg}")" && pwd)/$(basename "${1:-target/release/sg}")
work=$(mktemp -d)
pid=
trap '[ -n "$pid" ] && kill "$pid" 2>/dev/null; rm -rf "$work"' EXIT
cd "$work"
cp -R "$here/client.sg" "$here/go.mod" "$here/goserver" .
"$sg" build --release client.sg -o client-built >/dev/null
go build -o go-server ./goserver 2>&1

# A port below 32768, where Linux begins the ports it gives this machine's own connections, so that
# none of them holds the one chosen.
port=$((20000 + RANDOM % 12000))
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
exit $failed
