# The first corpus of `proxy` compiled: headers of version 1 (TCP4, TCP6, UNKNOWN) and of version 2
# (TCP over IPv4 and IPv6, with TLVs, LOCAL, UNSPEC), each followed by a request, after four first
# bytes (choices 3638 and 3646): all at a read (0); 1 byte at a read (2); 7 bytes at a read with
# HTTP/2 beside (0x0c); 64 bytes at a read with a link in front (0x16).  bash seeds.sh <repository> <corpus>
set -euo pipefail
request='GET / HTTP/1.1\r\nHost: a\r\n\r\nGET /b HTTP/1.1\r\nHost: a\r\nConnection: close\r\n\r\n'
signature='\r\n\r\n\0000\r\nQUIT\n'
i=0
for header in \
  'PROXY TCP4 203.0.113.7 10.0.0.1 40000 443\r\n' \
  'PROXY TCP6 2001:db8::7 2001:db8::1 40000 443\r\n' \
  'PROXY UNKNOWN 1.2.3.4 whatever\r\n' \
  "$signature"'\x21\x11\x00\x0c\xcb\x00\x71\x07\x0a\x00\x00\x01\x9c\x40\x01\xbb' \
  "$signature"'\x21\x21\x00\x24\x20\x01\x0d\xb8\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x07\x20\x01\x0d\xb8\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x9c\x40\x01\xbb' \
  "$signature"'\x21\x11\x00\x13\xcb\x00\x71\x07\x0a\x00\x00\x01\x9c\x40\x01\xbb\x04\x00\x04abcd' \
  "$signature"'\x20\x00\x00\x00' \
  "$signature"'\x21\x00\x00\x00'; do
  for how in '\0000' '\0002' '\0014' '\0026'; do
    i=$((i + 1)); printf "%b%b%b" "$how" "$header" "$request" > "$2/seed-$i"
  done
done
