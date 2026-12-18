# The first corpus of `endpoints` compiled: targets of `/s/{id}`, one on each line, whose queries
# give the fields of `Args` right, wrong, twice and left out.
#   bash seeds.sh <repository> <corpus>
set -euo pipefail
i=0
seed() {
  i=$((i + 1)); printf "%b" "$1" > "$2/seed-$i"
}
seed "7?name=a&q=b&tag=1&tag=2&page=3&flag=TRUE&color=blue&mark=%C3%A9&small=9&least=0.25\n" "$2"
seed "7?name=a&name=b&page=1&page=2&tag=x&tag=99999999999&color=pink&mark=ab&small=256&least=z&flag=maybe\n" "$2"
seed "x?q=1\n%2D5?NAME=n&Tag=3&TAG=4\n9?name=&page=&mark=&least=\n" "$2"
seed "1?name=a&small=-1&page=2147483648&tag=-2147483648\n5?name=a%FFb&mark=%FF\n" "$2"
seed "3?name=a+b&q=%2B&least=1e308&least=2\n4?name=x&color=GREEN&flag=false&mark=+\n" "$2"
