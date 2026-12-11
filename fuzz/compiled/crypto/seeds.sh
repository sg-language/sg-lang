# The first corpus of `crypto` compiled: the SPKI of the keys of Wycheproof that the tests read, as
# their bytes (choice 3353), and the PEM of the keys of `tests/std/crypto/ok_key_files.sg`, each block
# alone with its labels of testing made those of keys.  bash seeds.sh <repository> <corpus>
set -euo pipefail
i=0
while read -r _ _ _ der _; do
  i=$((i + 1)); printf '%s' "$der" | perl -ne 'print pack("H*", $_)' > "$2/seed-$i"
done < "$1/interpreter/tests/std/crypto/ok_key_files_wycheproof.in"
perl -ne '
  s/^\s+//; s/TESTING KEY/PRIVATE KEY/;
  if (/^-----BEGIN /) { $block = "" }
  $block .= $_ if defined $block;
  if (/^-----END /) { $n++; open(my $f, ">", "$dir/pem-$n") or die; print $f $block; close $f; undef $block }
  BEGIN { $dir = shift @ARGV }
' "$2" "$1/interpreter/tests/std/crypto/ok_key_files.sg"
