# The first corpus of `patterns` compiled: the patterns of RE2's search tests, each before a text.
#   bash seeds.sh <repository> <corpus>
set -euo pipefail
i=0
while IFS= read -r line; do
  i=$((i + 1)); printf "%s\nabc 123 aaa\n" "${line:1:${#line}-2}" > "$2/seed-$i"
done < <(grep '^"' "$1/interpreter/tests/std/regex/regex-suite/re2-search.txt")
