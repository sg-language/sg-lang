# The first corpus of `http` compiled: requests, alone and one after another, each after five first
# bytes (choice 3007): the defaults (0), the small limits (1), a byte at a read, async, answers from the
# second form (0x1a), the small limits, 7 bytes at a read, async, answers from the third form, writes
# failing past 50 bytes (0xad), and 64 bytes at a read, answers from the fourth form, writes failing at
# once (0x76).  bash seeds.sh <repository> <corpus>
set -euo pipefail
i=0
for request in \
  'GET / HTTP/1.1\r\nHost: a\r\n\r\n' \
  'POST /a HTTP/1.1\r\nHost: a\r\nContent-Length: 3\r\n\r\nabcGET /b HTTP/1.1\r\nHost: a\r\n\r\n' \
  'POST /c HTTP/1.1\r\nHost: a\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n0\r\n\r\n' \
  'GET /d HTTP/1.0\r\n\r\n' \
  'HEAD /e HTTP/1.1\r\nHost: a\r\nConnection: close\r\nX-Many: 1\r\nX-Many: 2\r\n\r\n' \
  'POST /f HTTP/1.1\r\nHost: a\r\nExpect: 100-continue\r\nContent-Length: 2\r\n\r\nok' \
  'GET http://a/g?x=1 HTTP/1.1\r\nHost: a\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n'; do
  for how in '\0000' '\0001' '\0032' '\0255' '\0166'; do
    i=$((i + 1)); printf "%b%b" "$how" "$request" > "$2/seed-$i"
  done
done
