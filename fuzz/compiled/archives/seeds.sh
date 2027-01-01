# The first corpus of `archives` compiled: the archives the tests of `ZipReader` read and refuse.
#   bash seeds.sh <repository> <corpus>
set -euo pipefail
find "$1/interpreter/tests/std/compression/zip-suite" -name "*.zip" -size -64k -exec cp {} "$2/" \;
