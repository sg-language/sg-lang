# The first corpus of `httpclient` compiled: answers, alone and one after another, each after five first
# bytes: the defaults (0), the small limits (1), a byte at a read, async, requests from the second form
# (0x1a), the small limits, 7 bytes at a read, async, requests from the third form, writes failing past
# 50 bytes (0xad), and 64 bytes at a read, requests from the fourth form, writes failing at once (0x76).
#   bash seeds.sh <repository> <corpus>
set -euo pipefail
i=0
for answer in \
  'HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello' \
  'HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nokHTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n' \
  'HTTP/1.1 201 Created\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n0a;x=y\r\n0123456789\r\n0\r\nT: 1\r\n\r\n' \
  'HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 103 Early Hints\r\nLink: </a>\r\n\r\nHTTP/1.1 204 No Content\r\n\r\n' \
  'HTTP/1.0 200 OK\r\nConnection: keep-alive\r\nContent-Length: 1\r\n\r\nx' \
  'HTTP/1.1 304 Not Modified\r\nETag: "1"\r\n\r\nHTTP/1.1 200 OK\r\nConnection: close\r\n\r\nto the end' \
  'HTTP/1.1 404 Not Found\nContent-Type: text/plain\nContent-Length: 3\n\nno!'; do
  for how in '\0000' '\0001' '\0032' '\0255' '\0166'; do
    i=$((i + 1)); printf "%b%b" "$how" "$answer" > "$2/seed-$i"
  done
done
