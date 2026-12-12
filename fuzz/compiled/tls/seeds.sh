# The first corpus of `tls` compiled: the certificates of x509-limbo the tests read (choice 3378), as
# their bytes, two by two (a certificate and the one after it, for the input cut in two), the
# certificates of `tests/std/tls/ok_certificate.in`, and those `ok_certificate_refused` refuses.
#   bash seeds.sh <repository> <corpus>
set -euo pipefail
tests="$1/interpreter/tests/std/tls"
i=0
previous=""
while read -r kind der; do
  [ "$kind" = c ] || continue
  i=$((i + 1)); printf '%s' "$der" | base64 -d > "$2/seed-$i"
  if [ -n "$previous" ]; then
    { printf '%s' "$previous" | base64 -d; printf '%s' "$der" | base64 -d; } > "$2/pair-$i"
  fi
  previous=$der
done < "$tests/ok_limbo.in"
perl -ne '
  if (/^-----BEGIN /) { $block = "" }
  $block .= $_ if defined $block && !/^-----/;
  if (/^-----END /) { $n++; open(my $f, "|-", "base64 -d > $dir/mine-$n") or die; print $f $block; close $f; undef $block }
  BEGIN { $dir = shift @ARGV }
' "$2" "$tests/ok_certificate.in"
while IFS='|' read -r _ hex; do
  i=$((i + 1)); printf '%s' "$hex" | perl -ne 'print pack("H*", $_)' > "$2/refused-$i"
done < "$tests/ok_certificate_refused.in"
