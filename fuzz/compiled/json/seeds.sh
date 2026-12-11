# The first corpus of `json` compiled: the parsing cases of JSONTestSuite and the JSON files of the
# tests of the module.  bash seeds.sh <repository> <corpus>
set -euo pipefail
cp "$1"/interpreter/tests/std/json/json-suite/test_parsing/*.json "$2"/
# Texts that are read into the type of the harness, `Every`: each of its fields, the names in the
# case it is also read with, a union named first and last, maps, the type inside itself, and a
# value of any kind inside it, with a name twice and numbers nothing holds.
cat > "$2"/every-1.json <<'JSON'
{"a":-128,"b":255,"c":-32768,"d":65535,"e":-2147483648,"f":4294967295,"g":-9223372036854775808,"h":18446744073709551615,"i":0.1,"j":1.5e300,"k":"é","l":true,"m":"a\"b\u00e9","n":null,"o":"//8AaA==","p":[1,null,-3],"q":["a","b"],"r":{"x":1.5,"":2},"s":{"-12":true,"0":false},"t":{"Low":1,"High":2},"u":"High","v":["Read","Write"],"w":{"type":"Rect","width":2,"height":3.5},"x":[7,"seven"],"y":{"a":1,"y":null},"z":[{"m":"kid"},{}],"wait":"1.5s","at":"2026-12-10T08:30:00Z"}
JSON
cat > "$2"/every-2.json <<'JSON'
{"w":{"figures":[{"radius":1,"type":"Circle"},{"type":"Empty"},{"figures":[],"type":"Group"}],"type":"Group"},"extra":[1,{"deep":[null,true,"s",1e3]}],"z":[{"z":[{"z":[]}]}],"y":{"y":{"y":{"w":{"type":"circle","radius":2}}}}}
JSON
cat > "$2"/every-3.json <<'JSON'
{"a":"x","b":256,"c":1.5,"d":null,"k":"ab","o":"aGk","q":["a","a"],"s":{"01":true,"x":false},"t":{"Middle":1},"u":"Top","v":["Read","Read","Fly"],"w":{"radius":1},"x":[1],"y":[],"z":{"a":1},"wait":"soon","m":7,"m":8}
JSON
cat > "$2"/every-4.json <<'JSON'
{"any":{"id":1,"tags":["a",null,-0,1.5e3],"id":2,"big":[99999999999999999999,1e400]},"every":[null,true,"s",[[]],{"":{"":0}},-0.0],"named":{"a":{"b":[{},{"c":1,"c":2}]},"":null},"z":[{},{},{"any":[1,2,3]}]}
JSON
# Streams of several values (choices 3241 and 3289): a value a line, values with nothing between
# them, and the one array at the top with a value in it that is no `Every`.
cat > "$2"/stream-1.ndjson <<'JSON'
{"a":1,"k":"x"}
{"a":2,"k":"é"}
{"a":"three"}

{"a":4}
JSON
printf '%s' '1 2.5 "a""b"[1,[2]]{"a":{}}true null nul' > "$2"/stream-2.json
printf '%s' '[{"a":1}, {"a":"x","q":[1]},
 {"z":[{"z":[{"z":[{"z":[{}]}]}]}]}, 7, {"a":3}] ' > "$2"/stream-3.json
# An array read whole stops at its hundredth error, and a stream reads the item of that error to
# its end: an item that does not end and holds all of the hundred, one that holds most of them
# after items that are wrong, and one that ends with more errors than the whole kept.
many() { for ((i = 0; i < $1; i++)); do printf '%s' '99999999999999999999,'; done; }
{ printf '%s' '[['; many 100; } > "$2"/stream-4.json
{ printf '%s' '[1e400,2,99999999999999999999,[[0,'; many 98; } > "$2"/stream-5.json
{ printf '%s' '[1e400,['; many 120; printf '%s' '0],1e400]'; } > "$2"/stream-6.json
# Texts read in place into the type that borrows (choices 3242 and 3297 to 3301): a text with no
# escape, with escapes, bytes in Base64 with and without one, each variant of its union, and
# what it refuses; and a text and bytes alone, which the reader itself lends.
cat > "$2"/lent-1.json <<'JSON'
{"m":"plain","n":"a\"b\u00e9\ud83d\ude00\n","o":"//8AaA==","k":"\u006b","e":7,"q":"own\ted","p":[1,null],"w":{"type":"Rect","width":"aGVs\u0062G8=","height":"h\\"},"y":{"m":"\u0041","n":null,"o":"QQ=="},"any":{"a":["\u0062"]}}
JSON
cat > "$2"/lent-2.json <<'JSON'
{"w":{"radius":"r\u0061dius","type":"Circle"},"k":"","y":{"o":"\u0051Q==","m":""},"m":"\n","n":"","o":""}
JSON
cat > "$2"/lent-3.json <<'JSON'
{"m":7,"n":"\ud83d","o":"aGk","k":null,"k":"x","w":{"type":"Group","figures":{"m":"\u00e9","extra":1}},"y":{"n":"\q"},"more":"\u0041"} x
JSON
printf '%s' ' "a text\u0020alone\n" ' > "$2"/lent-4.json
printf '%s' '"aGVs\u0062G8="' > "$2"/lent-5.json
