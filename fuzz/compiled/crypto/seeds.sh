# The first corpus of `crypto` compiled: the SPKI of the keys of Wycheproof that the tests read, as
# their bytes (choice 3353), the RSA keys of the tests (choice 3371) as their bytes, and the PEM of the
# keys of `tests/std/crypto/ok_key_files.sg` and `ok_rsa.sg`, each block alone with its labels of
# testing made those of keys.  bash seeds.sh <repository> <corpus>
set -euo pipefail
i=0
while read -r _ _ _ der _; do
  i=$((i + 1)); printf '%s' "$der" | perl -ne 'print pack("H*", $_)' > "$2/seed-$i"
done < "$1/interpreter/tests/std/crypto/ok_key_files_wycheproof.in"
# Each key of RSA read and refused, PKCS #1, PKCS #8 and SPKI: the last word of each line.
while read -r line; do
  i=$((i + 1)); printf '%s' "${line##* }" | perl -ne 'print pack("H*", $_)' > "$2/seed-$i"
done < "$1/interpreter/tests/std/crypto/ok_rsa_keys_refused.in"
perl -ne '
  s/^\s+//; s/TESTING KEY/PRIVATE KEY/;
  if (/^-----BEGIN /) { $block = "" }
  $block .= $_ if defined $block;
  if (/^-----END /) { $n++; open(my $f, ">", "$dir/pem-$n") or die; print $f $block; close $f; undef $block }
  BEGIN { $dir = shift @ARGV }
' "$2" "$1/interpreter/tests/std/crypto/ok_key_files.sg" "$1/interpreter/tests/std/crypto/ok_rsa.sg"
