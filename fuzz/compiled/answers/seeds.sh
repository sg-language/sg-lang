# The first corpus of `answers` compiled: a length of a file, then values of `range`, one on each
# line, and of `if-none-match` after a `#`.
#   bash seeds.sh <repository> <corpus>
set -euo pipefail
i=0
seed() {
  i=$((i + 1)); printf "%b" "$1" > "$2/seed-$i"
}
seed "\x14bytes=0-4\nbytes=15-\nbytes=-3\nbytes=-100\nbytes=10-1000\n" "$2"
seed "\x14bytes=20-\nbytes=-0\nbytes=0-1,5-6\nbytes=5-2\nBytes= 2-2 ,\nitems=0-1\n" "$2"
seed "\xffbytes=99999999999999999999-\nbytes=0-\nbytes=254-254\nbytes=-1\nbytes=,,3-4,,\n" "$2"
seed "\x00bytes=0-0\nbytes=-5\n#*\n" "$2"
seed "\x40#\"a\", W/\"b\"\n#W/\"x\"\"y\"\n#\"unclosed\n#*\n#,,\n" "$2"
