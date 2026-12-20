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
# answered 429.
# bash seeds.sh <repository> <corpus>
set -euo pipefail
xf='GET /shop/who HTTP/1.1\r\nHost: shop.example\r\nX-Forwarded-For: 198.51.100.4, 10.0.0.7\r\nX-Forwarded-Proto: https, http\r\nX-Forwarded-Host: a.shop.example:8443\r\nX-Forwarded-Prefix: /api\r\n\r\nGET /SHOP/%77ho HTTP/1.1\r\nHost: evil.example\r\nX-Forwarded-For: [2001:db8::9]:4711\r\nX-Forwarded-Proto: ftp\r\n\r\nGET /shopping HTTP/1.1\r\nHost: 10.0.0.2:80\r\nX-Forwarded-For: unknown\r\nX-Forwarded-Host: a b\r\nX-Forwarded-Prefix: /a/../b\r\nConnection: close\r\n\r\n'
standard='GET /shop/ HTTP/1.1\r\nHost: shop.example\r\nForwarded: for="[2001:db8::7]:4711";proto=https;host=b.shop.example, for=10.0.0.3\r\nForwarded: for=_hidden;by=10.0.0.1\r\n\r\nGET /shop HTTP/1.1\r\nHost: shop.example\r\nForwarded: for="198.51.100.1:_port", FOR=unknown;PROTO=HTTP\r\n\r\nGET / HTTP/1.1\r\nForwarded: for="1.2.3.4\r\nConnection: close\r\n\r\n'
logged='GET /shop/items/a%2Fb%22 HTTP/1.1\r\nHost: [2001:db8::2]\r\nUser-Agent: x "y" \\\\ z\r\nX-Note: \x01\x7f\r\n\r\nGET /shop/files/x/%C3%A7/../y HTTP/1.1\r\nHost: 10.0.0.2:8080\r\n\r\nGET /shop/health/ready HTTP/1.1\r\nHost: shop.example\r\n\r\nGET /shop/health/live?x HTTP/1.1\r\nHost: shop.example\r\n\r\nPOST /shop/nothing HTTP/1.1\r\nHost: shop.example\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc'
crossing='POST /shop/orders HTTP/1.1\r\nHost: shop.example\r\nOrigin: https://a.shop.example\r\nSec-Fetch-Site: same-site\r\nContent-Length: 2\r\n\r\nhiPOST /shop/orders HTTP/1.1\r\nHost: shop.example\r\nOrigin: https://evil.example/.shop.example\r\nSec-Fetch-Site: cross-site\r\n\r\nOPTIONS /shop/orders HTTP/1.1\r\nHost: shop.example\r\nOrigin: null\r\nAccess-Control-Request-Method: POST\r\nAccess-Control-Request-Headers: Content-Type, x-a\r\n\r\nDELETE /shop/open HTTP/1.1\r\nHost: shop.example\r\nOrigin: https://evil.example\r\nSec-Fetch-Site: cross-site\r\n\r\nPUT /shop/x HTTP/1.1\r\nHost: shop.example:80\r\nOrigin: http://SHOP.example:80\r\nContent-Length: 0\r\n\r\nPATCH /shop/x HTTP/1.1\r\nHost: shop.example\r\nOrigin: https://pay.example\r\nSec-Fetch-Site: cross-site\r\nConnection: close\r\n\r\n'
i=0
for header in \
  'PROXY TCP4 10.0.0.1 10.0.0.2 40000 80\r\n' \
  'PROXY TCP6 2001:db8::1 2001:db8::2 40000 80\r\n' \
  'PROXY TCP4 203.0.113.9 10.0.0.2 40000 80\r\n'; do
  for how in '\0000' '\0261' '\0123' '\0054' '\0326'; do
    for after in '\0000' '\0007' '\0017' '\0037' '\0077'; do
      for requests in "$xf" "$standard" "$logged" "$crossing"; do
        i=$((i + 1)); printf "%b%b%b%b" "$how" "$after" "$header" "$requests" > "$2/seed-$i"
      done
    done
  done
done
