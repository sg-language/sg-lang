# The first corpus of `form` compiled: forms and bodies of parts, alone and one after another, each
# after five first bytes (choices 3438 to 3443): the defaults, parts read as text, 64 bytes for a body
# (0); the small limits, a byte at a read (3); 7 bytes at a read, parts read by 1 byte, a body of 1 MB
# (0x2c); the small limits, 64 bytes at a read, parts read by 4096 bytes (0x17); and parts not read, a
# body of 1 MB (0x38). A head with a trace, lists with weights, and `/abort` (choices 3648 to 3652).
# A query and cookies, and `/rest`, which sets cookies and redirects with them (choices 3713 to 3717).
# bash seeds.sh <repository> <corpus>
set -euo pipefail
i=0
for request in \
  'POST /form HTTP/1.1\r\nHost: a\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: 23\r\n\r\na=1&b=h%C3%A9+x&&a=2&cGET / HTTP/1.1\r\nHost: a\r\n\r\n' \
  'POST /form HTTP/1.1\r\nHost: a\r\nContent-Type: application/x-www-form-urlencoded; charset=utf-8\r\nTransfer-Encoding: chunked\r\n\r\n3\r\na=%\r\n3\r\nFFb\r\n0\r\n\r\n' \
  'POST /p HTTP/1.1\r\nHost: a\r\nContent-Type: multipart/form-data; boundary=XyZ\r\nContent-Length: 132\r\n\r\npre\r\n--XyZ\r\ncontent-disposition: form-data; name="t"\r\n\r\nhi\r\n--XyZ \r\nContent-Disposition: form-data; name="f"; filename="../a\\\\b.txt"\r\n\r\n\r\n--X\r\n--XyZ--\r\n' \
  'POST /p HTTP/1.1\r\nHost: a\r\nContent-Type: multipart/form-data; boundary="a b"\r\nTransfer-Encoding: chunked\r\n\r\n20\r\n--a b\r\ncontent-disposition: form\r\n20\r\n-data; name=x; filename="CON.t"\r\n\r\n12\r\n\r\nbody\r\n--a b--\r\n\r\n0\r\n\r\n' \
  'GET /abort HTTP/1.1\r\nHost: a\r\ntraceparent: 00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01\r\nAccept: text/*;q=0, text/html, */*;q=0.1\r\nAccept-Language: tr-TR, x-"a,b";q=0.5, en;q=2\r\n\r\nGET / HTTP/1.1\r\nHost: a\r\n\r\n' \
  'GET /rest?next=/orders%3Fpage%3D2&a=sid&tag=%2Fshop&Tag=b+c&bare HTTP/1.1\r\nHost: a\r\nCookie: theme=dark; session=a%20b; Session="q"; flag\r\ncookie:  a = 1 ;=x\r\n\r\nGET /rest?next=//evil.example&a=a%3Bb&tag=x%0D%0Ay HTTP/1.1\r\nHost: a\r\n\r\n' \
  'GET /rest?next=https://id.example/a%20b&a=__Host-s&tag=%C3%BC%FF HTTP/1.1\r\nHost: a\r\nCookie: a=%zz%41+; a\r\n\r\nGET /rest?next=/%5Cevil&%61=1&=2&&a HTTP/1.1\r\nHost: a\r\n\r\n' \
  'POST /p HTTP/1.1\r\nHost: a\r\nContent-Type: multipart/form-data; boundary=Q\r\nContent-Length: 96\r\n\r\n--Q\r\ncontent-disposition: form-data; name="a"; filename*=UTF-8'"''"'a\r\ncontent-type: text/plain\r\n\r\nx\r\n--Q--'; do
  for how in '\0000' '\0003' '\0054' '\0027' '\0070'; do
    i=$((i + 1)); printf "%b%b" "$how" "$request" > "$2/seed-$i"
  done
done
