# The first corpus of `routing` compiled: routes, an empty line, and requests; the first byte
# chooses whether the slash at the end is redirected.
#   bash seeds.sh <repository> <corpus>
set -euo pipefail
i=0
seed() {
  i=$((i + 1)); printf "%b" "$1" > "$2/seed-$i"
}
routes="GET /\nGET /orders/{id}\nGET /orders/new\npost /orders/{id}\nGET /files/{*path}\nGET /docs/{page}\nPROPFIND /dav\nOPTIONS /dav\nGET /users/{id}/repos/{*rest}\n"
for flags in "\x00" "\x01"; do
  seed "$flags${routes}\nGET /\nGET /orders/7\nGET /Orders/AbC\nGET /orders/new\nPOST /orders/new\nDELETE /orders/9\nOPTIONS /orders/9\nHEAD /orders/5\nGET /orders/%41b\nGET /orders%2F7\nGET /files/a/b%2Fc\nGET /files\nGET /files?x=1\nGET /docs/intro/\nGET /a/%2e%2E/b\nPROPFIND /dav\nGET /users/7/repos/\nGET /users//repos/a\n" "$2"
done
seed "\x00GET /{a}/edit\nGET /orders/{id}\nGET /Orders/{key}\nGET /{*all}\nGET /w/a/{*r}\nGET /w/{x}/b\n\nGET /orders/edit\nGET /w/a/b\nGET /x/y/z\n" "$2"
seed "\x00GET /{name}/\nGET /v{n}\nGET /a//b\nGET /a/{x}/{X}\nGET /a/{*x}/b\nGET /v/{1a}\nGE@T /w\n\nGET /about\nGET /\\\\evil\nGET /%5Cevil\nGET /about/\n" "$2"
seed "\x01GET /caf\xc3\xa9\nGET /x/{a}/{b}/{*c}\n\nGET /caf%C3%A9\nGET /CAF%C3%A9\nGET /x/1/2/3/4\nGET /x/1/2\nHEAD /x/1/2/\n" "$2"
