#!/usr/bin/env bash
# Build inside a new directory. Neither the checkout nor the toolchain is edited.
set -euo pipefail
: "${IR68_KIT:?Set IR68_KIT to the absolute path of the Linux toolchain}"
: "${IR68_REPO:?Set IR68_REPO to the IR68 source checkout}"
root=$(cd "$(dirname "$0")/.." && pwd)
kit=$(realpath "$IR68_KIT")
ir=$(realpath "$IR68_REPO")
export IR68_KIT="$kit" RUSTC_BOOTSTRAP=1
export IR68_M68K_INCLUDE="${IR68_M68K_INCLUDE:-$kit/tmp/core/m68k}"
export IR68_M68K_CPU="${IR68_M68K_CPU:-$kit/tmp/cpu.o}"
export IR68_M68K_OPS="${IR68_M68K_OPS:-$kit/tmp/bench63/ops.o}"
for f in "$ir/neogeo/env.sh" "$kit/sysroot/usr/bin/rustc" "$kit/vasmm68k_mot" \
    "$kit/tmp/ir68-as/usr/bin/m68k-linux-gnu-as" "$kit/lab/IR68/libcore-m68k.rmeta" \
    "$kit/lab/IR68/libcompiler_builtins-m68k.rmeta" "$IR68_M68K_INCLUDE" "$IR68_M68K_CPU" "$IR68_M68K_OPS"; do
    [[ -e "$f" ]] || { echo "Missing $f" >&2; exit 1; }
done
unset IR68_FULL_VRAM IR68_ALT_GATES PYTHONOPTIMIZE
out=$(mktemp -d /tmp/ion-rift-08.XXXXXXXX)
echo "Build directory: $out"
cd "$out"
cp -R "$ir/neogeo/." .
case "${1:-current}" in
  current)
    cp -R "$root/port/ionrift8" port/
    name=Ion-Rift-08-IR68.neo ;;
  reference)
    cp -R "$root/port/." port/
    cp "$root/compat/"*.py port/ir68_codegen/
    name=Ion-Rift-08.neo ;;
  *) echo "Use current or reference" >&2; exit 2 ;;
esac
ln -s "$kit/sysroot" sysroot
ln -s "$kit/vasmm68k_mot" vasmm68k_mot
mkdir -p tmp
ln -s "$kit/tmp/ir68-as" tmp/ir68-as
bash port/ionrift8/build.sh
export PATH="$kit/tmp/ir68-as/usr/bin:$PATH"
source ./env.sh
d=tmp/ionrift8
head -c 4096 "$d/p1.bin" > "$d/start.bin"
python3 -B port/ir68_codegen/vram68.py "$d/ir68demo.o" --startup "$d/start.bin" > "$d/vram.json"
cp tmp/ionrift8/demo.neo "$name"
sha256sum "$name"
grep -F "  $name" "$root/SHA256SUMS.txt" | sha256sum -c -
printf 'ROM: %s/%s\n' "$out" "$name"
