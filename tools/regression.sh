#!/usr/bin/env bash
# Requires the instrumented Geolith bench, see docs/Compilation.md
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
export root
ref=$(realpath "$1")
cur=$(realpath "$2")
(cd "$ref" && grep -F '  Ion-Rift-08.neo' "$root/SHA256SUMS.txt" | sha256sum -c - && cmp Ion-Rift-08.neo tmp/ionrift8/demo.neo)
(cd "$cur" && grep -F '  Ion-Rift-08-IR68.neo' "$root/SHA256SUMS.txt" | sha256sum -c - && cmp Ion-Rift-08-IR68.neo tmp/ionrift8/demo.neo)
: "${IR68_KIT:?Linux kit required}"
cd "$IR68_KIT"
set +u
source ./env.sh
set -u
cd lab/work/audio29
export PYTHONPATH="$PWD:$PYTHONPATH" OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
unset PYTHONOPTIMIZE
bench=$(python3 "$root/tools/sound_bench.py")
cd "$bench"
function play() {
  set -e
  export SER5DIR="$1"
  file="$1/$2-$3.log"
  if [[ "$3" = records ]]; then
    python3 "$root/port/ionrift8/records.py" "$2" > "$file" 2>&1 || { tail "$file"; exit 1; }
  else
    python3 "$root/port/ionrift8/run.py" "$2" "$3" "${4:-full}" > "$file" 2>&1 || { tail "$file"; exit 1; }
  fi
  echo "OK $1 $2 $3"
}
export -f play
for group in "win lose wall legacy" "station records"; do
  for build in "$ref" "$cur"; do
    for mode in aes mvs; do
      for case in $group; do
        printf '%s\0' "$build" "$mode" "$case"
        if [[ "$case" = wall ]]; then printf 'short\0'; else printf 'full\0'; fi
      done
    done
  done | xargs -0 -P "${JOBS:-6}" -n4 bash -c 'play "$@"' _
done
for build in "$ref" "$cur"; do
  (cd "$build" && bash "$root/port/ionrift8/verify.sh")
done
python3 "$root/tools/compare.py" "$ref" "$cur"
