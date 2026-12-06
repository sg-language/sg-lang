# The first corpus of `json` compiled: the parsing cases of JSONTestSuite and the JSON files of the
# tests of the module.  bash seeds.sh <repository> <corpus>
set -euo pipefail
cp "$1"/interpreter/tests/std/json/json-suite/test_parsing/*.json "$2"/
