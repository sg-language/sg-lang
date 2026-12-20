# The first corpus of `front` compiled: a header of the PROXY protocol that names the address the
# connection comes from, a proxy (10.0.0.1, 2001:db8::1) or not (203.0.113.9), and requests after it
# whose forwarded headers name clients, schemes, hosts and prefixes, good and not, each after five
# first bytes (choices 3807 to 3811): all at a read (0); the host, the prefix, a limit of 3 and the
# hosts (0xb1); 1 byte at a read, the hosts, the host and `Forwarded` (0x53); 7 bytes at a read with
# HTTP/2 beside and the prefix (0x2c); 64 bytes at a read, the host, `Forwarded` and a limit of 3 (0xd6);
# and five second bytes: none of the links once the endpoint is found (0), all of them (7), all of
# them with the log of requests, its routes and probes (0x0f), with CORS and the protection too
# (0x1f, choices 3823 to 3826), whose requests come from origins taken and not, with preflights, and
# with the limits on rate too (0x3f, choices 3827 and 3828), past which a client's third request is
# answered 429; and with the route that takes bodies sent compressed too (0x7f, choice 3829), whose
# requests send bodies in gzip, in deflate of zlib's format with a length and bare in chunks, of two
# codings, and in gzip of 40 bytes that opens to 5000, past the route's limit; and with the link of
# compression and the route of tags too (0xff, choices 3831 and 3832), whose requests carry the
# conditions of a tag and of a date, met and not, for an answer whole, in parts and in chunks, and
# the cache of answers that keeps them (choice 3833), asked again for the same key and for others,
# in other languages, with `authorization`; and requests of keys of an API, one taken, one not, two,
# an empty one and none, for the route that needs a user and another (slice 6).
# bash seeds.sh <repository> <corpus>
set -euo pipefail
xf='GET /shop/who HTTP/1.1\r\nHost: shop.example\r\nX-Forwarded-For: 198.51.100.4, 10.0.0.7\r\nX-Forwarded-Proto: https, http\r\nX-Forwarded-Host: a.shop.example:8443\r\nX-Forwarded-Prefix: /api\r\n\r\nGET /SHOP/%77ho HTTP/1.1\r\nHost: evil.example\r\nX-Forwarded-For: [2001:db8::9]:4711\r\nX-Forwarded-Proto: ftp\r\n\r\nGET /shopping HTTP/1.1\r\nHost: 10.0.0.2:80\r\nX-Forwarded-For: unknown\r\nX-Forwarded-Host: a b\r\nX-Forwarded-Prefix: /a/../b\r\nConnection: close\r\n\r\n'
standard='GET /shop/ HTTP/1.1\r\nHost: shop.example\r\nForwarded: for="[2001:db8::7]:4711";proto=https;host=b.shop.example, for=10.0.0.3\r\nForwarded: for=_hidden;by=10.0.0.1\r\n\r\nGET /shop HTTP/1.1\r\nHost: shop.example\r\nForwarded: for="198.51.100.1:_port", FOR=unknown;PROTO=HTTP\r\n\r\nGET / HTTP/1.1\r\nForwarded: for="1.2.3.4\r\nConnection: close\r\n\r\n'
logged='GET /shop/items/a%2Fb%22 HTTP/1.1\r\nHost: [2001:db8::2]\r\nUser-Agent: x "y" \\\\ z\r\nX-Note: \x01\x7f\r\n\r\nGET /shop/files/x/%C3%A7/../y HTTP/1.1\r\nHost: 10.0.0.2:8080\r\n\r\nGET /shop/health/ready HTTP/1.1\r\nHost: shop.example\r\n\r\nGET /shop/health/live?x HTTP/1.1\r\nHost: shop.example\r\n\r\nPOST /shop/nothing HTTP/1.1\r\nHost: shop.example\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc'
crossing='POST /shop/orders HTTP/1.1\r\nHost: shop.example\r\nOrigin: https://a.shop.example\r\nSec-Fetch-Site: same-site\r\nContent-Length: 2\r\n\r\nhiPOST /shop/orders HTTP/1.1\r\nHost: shop.example\r\nOrigin: https://evil.example/.shop.example\r\nSec-Fetch-Site: cross-site\r\n\r\nOPTIONS /shop/orders HTTP/1.1\r\nHost: shop.example\r\nOrigin: null\r\nAccess-Control-Request-Method: POST\r\nAccess-Control-Request-Headers: Content-Type, x-a\r\n\r\nDELETE /shop/open HTTP/1.1\r\nHost: shop.example\r\nOrigin: https://evil.example\r\nSec-Fetch-Site: cross-site\r\n\r\nPUT /shop/x HTTP/1.1\r\nHost: shop.example:80\r\nOrigin: http://SHOP.example:80\r\nContent-Length: 0\r\n\r\nPATCH /shop/x HTTP/1.1\r\nHost: shop.example\r\nOrigin: https://pay.example\r\nSec-Fetch-Site: cross-site\r\nConnection: close\r\n\r\n'
packed='POST /shop/packed HTTP/1.1\r\nHost: shop.example\r\nContent-Encoding: gzip\r\nContent-Length: 70\r\n\r\n\x1f\x8b\x08\x00\x00\x00\x00\x00\x02\xff\xcb\x48\xcd\xc9\xc9\x57\xc8\x40\x90\x3a\x0a\x25\x19\xa9\x0a\x85\xa5\x99\xc9\xd9\x0a\x49\x45\xf9\xe5\x79\x0a\x69\xf9\x15\x0a\x59\xa5\xb9\x05\xc5\x0a\xf9\x65\xa9\x45\x60\xe9\x9c\xc4\xaa\x4a\x85\x94\xfc\x74\x00\xe5\x2d\x91\x71\x3e\x00\x00\x00POST /shop/packed HTTP/1.1\r\nHost: shop.example\r\nContent-Encoding: deflate\r\nContent-Length: 58\r\n\r\n\x78\xda\xcb\x48\xcd\xc9\xc9\x57\xc8\x40\x90\x3a\x0a\x25\x19\xa9\x0a\x85\xa5\x99\xc9\xd9\x0a\x49\x45\xf9\xe5\x79\x0a\x69\xf9\x15\x0a\x59\xa5\xb9\x05\xc5\x0a\xf9\x65\xa9\x45\x60\xe9\x9c\xc4\xaa\x4a\x85\x94\xfc\x74\x00\xcc\x83\x16\xc2POST /shop/packed HTTP/1.1\r\nHost: shop.example\r\nContent-Encoding: deflate\r\nTransfer-Encoding: chunked\r\n\r\n34\r\n\xcb\x48\xcd\xc9\xc9\x57\xc8\x40\x90\x3a\x0a\x25\x19\xa9\x0a\x85\xa5\x99\xc9\xd9\x0a\x49\x45\xf9\xe5\x79\x0a\x69\xf9\x15\x0a\x59\xa5\xb9\x05\xc5\x0a\xf9\x65\xa9\x45\x60\xe9\x9c\xc4\xaa\x4a\x85\x94\xfc\x74\x00\r\n0\r\n\r\nPOST /shop/packed HTTP/1.1\r\nHost: shop.example\r\nContent-Encoding: gzip, br\r\nContent-Length: 5\r\n\r\nhelloPOST /shop/packed HTTP/1.1\r\nHost: shop.example\r\nContent-Encoding: x-gzip\r\nContent-Length: 40\r\nConnection: close\r\n\r\n\x1f\x8b\x08\x00\x00\x00\x00\x00\x02\xff\xed\xc1\x31\x01\x00\x00\x00\xc2\xa0\xf5\x4f\x6d\x0a\x3f\xa0\x00\x00\x00\x00\x80\xb7\x01\xa8\x0e\xe5\xd8\x88\x13\x00\x00'
tagged='GET /shop/tagged HTTP/1.1\r\nHost: shop.example\r\nAccept-Encoding: gzip\r\nIf-None-Match: W/"v1"\r\n\r\nGET /shop/tagged?parts HTTP/1.1\r\nHost: shop.example\r\nIf-None-Match: "v0", "v1"\r\n\r\nGET /shop/tagged?chunks HTTP/1.1\r\nHost: shop.example\r\nAccept-Encoding: deflate\r\nIf-Modified-Since: Wed, 16 Dec 2026 10:00:00 GMT\r\n\r\nHEAD /shop/tagged HTTP/1.1\r\nHost: shop.example\r\nIf-Match: "v2"\r\n\r\nGET /shop/tagged?parts HTTP/1.1\r\nHost: shop.example\r\nX-Forwarded-Proto: https\r\nAccept-Encoding: gzip\r\nIf-Unmodified-Since: Mon, 14 Dec 2026 10:00:00 GMT\r\nIf-None-Match: *\r\n\r\nGET /shop/tagged?chunks HTTP/1.1\r\nHost: shop.example\r\nIf-Match: "v1"\r\nIf-None-Match: "v1\r\n\r\nGET /shop/tagged HTTP/1.1\r\nHost: shop.example\r\nAccept-Encoding: gzip\r\n\r\nGET /shop/TAGGED?b=2&a=1 HTTP/1.1\r\nHost: shop.example\r\nAccept-Language: tr\r\n\r\nGET /shop/tagged?a=1&b=2 HTTP/1.1\r\nHost: shop.example\r\nAccept-Language: tr\r\nIf-None-Match: W/"v1"\r\n\r\nGET /shop/tagged?parts HTTP/1.1\r\nHost: shop.example\r\nAuthorization: Bearer x\r\nConnection: close\r\n\r\n'
keyed='GET /shop/keyed HTTP/1.1\r\nHost: shop.example\r\nX-Api-Key: k1\r\n\r\nGET /shop/keyed HTTP/1.1\r\nHost: shop.example\r\nx-api-key: k3\r\n\r\nGET /shop/keyed HTTP/1.1\r\nHost: shop.example\r\nx-api-key: k1\r\nx-api-key: k2\r\n\r\nGET /shop/keyed HTTP/1.1\r\nHost: shop.example\r\nx-api-key:\r\n\r\nGET /shop/keyed HTTP/1.1\r\nHost: shop.example\r\n\r\nPOST /shop/orders HTTP/1.1\r\nHost: shop.example\r\nx-api-key:  k2 \r\nOrigin: https://a.shop.example\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'
i=0
for header in \
  'PROXY TCP4 10.0.0.1 10.0.0.2 40000 80\r\n' \
  'PROXY TCP6 2001:db8::1 2001:db8::2 40000 80\r\n' \
  'PROXY TCP4 203.0.113.9 10.0.0.2 40000 80\r\n'; do
  for how in '\0000' '\0261' '\0123' '\0054' '\0326'; do
    for after in '\0000' '\0007' '\0017' '\0037' '\0077' '\0177' '\0377'; do
      for requests in "$xf" "$standard" "$logged" "$crossing" "$packed" "$tagged" "$keyed"; do
        i=$((i + 1)); printf "%b%b%b%b" "$how" "$after" "$header" "$requests" > "$2/seed-$i"
      done
    done
  done
done
