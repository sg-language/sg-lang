#!/usr/bin/env bash
# The forms and the parts of `std.http`'s `HttpServer` against what Go's `url.Values` and
# `mime/multipart` write, over net/http on this machine (choice 3443): a form with a name twice and
# text to escape, and bodies of parts with a random boundary and one of every character RFC 2046
# gives a boundary, a file of 20 MB, names of files with a quote and a backslash escaped, a path, a
# device of Windows and a character that turns text around, each body starting with the delimiter
# but for its last byte; each sent with a length and in chunks, to the server interpreted and built.
# What the server read is held to what was sent; any other ends the run with 1.
#   bash tools/forms_live/run.sh [sg]
# from interpreter/, with `sg` built (target/release/sg by default) and Go.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
sg=$(cd "$(dirname "${1:-target/release/sg}")" && pwd)/$(basename "${1:-target/release/sg}")
work=$(mktemp -d)
pid=
trap '[ -n "$pid" ] && kill "$pid" 2>/dev/null; rm -rf "$work"' EXIT
cd "$work"
cp "$here/server.sg" "$here/client.go" "$here/go.mod" .
"$sg" build --release server.sg -o server-built >/dev/null
go build -o client . 2>&1

failed=0
for how in interpreted built; do
  port=$((20000 + RANDOM % 20000))
  if [ $how = interpreted ]; then
    "$sg" server.sg "127.0.0.1:$port" > server.log 2>&1 &
  else
    ./server-built "127.0.0.1:$port" > server.log 2>&1 &
  fi
  pid=$!
  for _ in $(seq 100); do nc -z 127.0.0.1 "$port" 2>/dev/null && break; sleep 0.1; done
  if perl -e 'alarm 300; exec @ARGV' ./client "http://127.0.0.1:$port" > client.log 2>&1 && ! grep -q '^FAIL' client.log; then
    sed "s/^ok /ok    ($how) /" client.log
  else
    echo "FAIL  ($how):"
    cat client.log server.log
    failed=1
  fi
  kill -TERM "$pid" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
  pid=
done
exit $failed
