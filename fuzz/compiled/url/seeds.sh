# The first corpus of `url` compiled: addresses read and refused, values a template encodes, and
# headers.
#   bash seeds.sh <repository> <corpus>
set -euo pipefail
i=0
for text in "" "https://shop.example.com/users/7/orders?status=open#top" "HTTP://A.B:80" "https://[::1]:8443/x" "https://10.0.0.1/" "https://127.1/" "https://0x7f.0.0.1/" "https://u:p@h/" "orders/7?x=1" "../../g" "?y" "#s" "//evil/x" "a/../b" "x&admin=1 #" "%zz" "%41" "." ".." "accept" "a\r\nb" "PROPFIND" "https://a.example/%2E%2E/"; do
  i=$((i + 1)); printf "%b" "$text" > "$2/seed-$i"
done
