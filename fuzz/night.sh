#!/usr/bin/env bash
# Runs every fuzz target in turn, at night (choice 2682), by hand or, a quarter a night, on GitHub (choice 3760):
#   fuzz/night.sh 28800          # the seconds for all of them, shared out evenly; JOBS=6 by default
#   fuzz/night.sh 3600 fmt json  # only the targets named
#   PART=2/4 fuzz/night.sh 2100  # the second of every four targets, as the night on GitHub runs them (choice 3760)
# The night on GitHub, in a private repository, runs this as it is, with PART, JOBS, TMPDIR (the logs),
# the image localhost/sg-fuzz and the volume sg-fuzz-data: a change of those is made there too.
# The targets of `run.sh` (Rust, and the modules inside `std` in the interpreter) and those of `compiled.sh`
# (the modules inside `std` compiled) each run their share; what they keep stays in the volume `sg-fuzz-data`.
# Each run is given its share and half an hour more for building, and is stopped past that, with a
# line that says so. At the end it says, for each target, how many inputs that fail it holds and
# how many are new: read them in /data/artifacts/<target> (or compiled-<module>). A finding stays in
# the volume, not in the repository, until it is fixed (`README.md`). A night of all the targets
# (not a part of them, `PART`) ends with the attack on `depot` (`trials/depot/check.py --attack`, choice 3458) on the servers in SG,
# Go and Rust, each with the limits it has by default, and the server that attacks its clients
# (`--hostile`, choice 3466) on the clients in SG, compiled and interpreted, Go and Rust, then an hour
# of SG's server under the clients of the three and its sanitizers (`--soak 60`, choice 3469) and the
# stop of the three under 5,000 requests (`--stop`, choice 3470), when Go and Python are there.
set -uo pipefail
total=${1:?the seconds for all the targets}
shift
# In this order each quarter has targets of one of the two builds of `run.sh`, and makes one of them.
of_run=(parse check regex inflate examine project zip lsp fmt)
of_compiled=(json encoding unicode commandline http http2 http2client httpclient form proxy url crypto tls tlsclient tlsserver compression patterns archives)
named=$#
if [ $# -gt 0 ]; then targets=("$@"); else targets=("${of_run[@]}" "${of_compiled[@]}"); fi
if [ -n "${PART:-}" ]; then
  part=${PART%/*} parts=${PART#*/}
  case "$part/$parts" in [1-9]*/[1-9]*) ;; *) echo "PART is $PART: it is k/n, the k-th of every n targets" >&2; exit 2 ;; esac
  [ "$part" -le "$parts" ] || { echo "PART is $PART: k is from 1 to n" >&2; exit 2; }
  all=("${targets[@]}") targets=()
  for at in "${!all[@]}"; do [ $((at % parts)) -eq $((part - 1)) ] && targets+=("${all[$at]}"); done
  named=1
fi
cd "$(dirname "$0")/.."
share=$((total / ${#targets[@]}))
[ "$share" -ge 60 ] || { echo "less than a minute for each of ${#targets[@]} targets" >&2; exit 2; }
podman volume exists sg-fuzz-data || podman volume create sg-fuzz-data >/dev/null

folder_of() {
  case " ${of_compiled[*]} " in *" $1 "*) echo "compiled-$1" ;; *) echo "$1" ;; esac
}
# The inputs that crash, leak, take too long or too much memory; libFuzzer's `slow-unit-` files are
# not counted: a machine that stalls a while writes them for inputs that are not slow.
found() {
  podman run --rm -v sg-fuzz-data:/data localhost/sg-fuzz bash -c "ls /data/artifacts/$1 2>/dev/null | grep -cv '^slow-unit-'"
}

# What each target held before (an array by place, since the bash of macOS has no other kind).
before=()
for target in "${targets[@]}"; do
  before+=("$(found "$(folder_of "$target")")")
done
logs=$(mktemp -d "${TMPDIR:-/tmp}/sg-night.XXXXXX")
echo "$(date -u +%FT%TZ) ${#targets[@]} targets, $share seconds each; logs in $logs"
for target in "${targets[@]}"; do
  case " ${of_compiled[*]} " in
    *" $target "*) run=(fuzz/compiled.sh "$target" "$share") ;;
    *) run=(fuzz/run.sh "$target" "$share") ;;
  esac
  echo "$(date -u +%FT%TZ) $target"
  timeout $((share + 1800)) "${run[@]}" > "$logs/$target.log" 2>&1
  code=$?
  [ $code -eq 124 ] && echo "$(date -u +%FT%TZ) $target was stopped: it ran past its share and half an hour; the end of its log is $logs/$target.log"
  [ $code -ne 0 ] && [ $code -ne 124 ] && echo "$(date -u +%FT%TZ) $target ended with $code: $(tail -n 3 "$logs/$target.log" | tr '\n' ' ')"
done
echo "$(date -u +%FT%TZ) done; the inputs that fail each target (new since this run started):"
for at in "${!targets[@]}"; do
  folder=$(folder_of "${targets[$at]}")
  now=$(found "$folder")
  echo "  $folder: $now ($((now - ${before[$at]})) new)"
done
if [ "$named" -eq 0 ] && command -v go >/dev/null && command -v python3 >/dev/null; then
  echo "$(date -u +%FT%TZ) the attack on depot"
  (cd interpreter && cargo build --release --quiet) > "$logs/depot-attack.log" 2>&1
  timeout 3600 python3 trials/depot/check.py --attack >> "$logs/depot-attack.log" 2>&1
  code=$?
  echo "$(date -u +%FT%TZ) the attack on depot ended with $code: $(grep -E 'stood the attack|wrong$' "$logs/depot-attack.log" | tr '\n' ' '); its table is in $logs/depot-attack.log"
  echo "$(date -u +%FT%TZ) the server that attacks the clients of depot"
  timeout 1800 python3 trials/depot/check.py --hostile --clients sg,sg-i,go,rust > "$logs/depot-hostile.log" 2>&1
  code=$?
  echo "$(date -u +%FT%TZ) the server that attacks the clients ended with $code: $(grep -E 'met the hostile server|wrong$' "$logs/depot-hostile.log" | tr '\n' ' '); its table is in $logs/depot-hostile.log"
  echo "$(date -u +%FT%TZ) an hour of depot, and its stop"
  timeout 7200 python3 trials/depot/check.py --soak 60 --servers sg --clients sg,go,rust > "$logs/depot-soak.log" 2>&1
  code=$?
  echo "$(date -u +%FT%TZ) the soak of depot ended with $code: $(grep -E 'soaked for|wrong$' "$logs/depot-soak.log" | tr '\n' ' '); its table is in $logs/depot-soak.log"
  timeout 1800 python3 trials/depot/check.py --stop > "$logs/depot-stop.log" 2>&1
  code=$?
  echo "$(date -u +%FT%TZ) the stop of depot ended with $code: $(grep -E 'stopped in order|wrong$' "$logs/depot-stop.log" | tr '\n' ' '); its table is in $logs/depot-stop.log"
fi
