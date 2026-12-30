# Après check.sh. Conserver la capture de référence et rejouer le transfert intégral.
set -euo pipefail
source env.sh
export PATH="$PWD/sysroot/usr/bin:$PATH" PYTHONPATH="$PWD/console:$PWD/port/ir68_codegen:$PYTHONPATH"
q=port/ionrift8
d=tmp/ionrift8
mkdir -p $d/full
sha256sum $d/demo.neo >$d/control.sha
restore() {
  bash $q/build.sh >$d/rebuild.log 2>&1
  sha256sum -c $d/control.sha
}
trap restore EXIT
IR68_FULL_VRAM=1 bash $q/build.sh >$d/full/build.log 2>&1
cp $d/{demo.neo,host.so} $d/full/
sed 's|tmp/ionrift8|tmp/ionrift8/full|' $q/run.py >$d/full/control.py
(cd lab/work/audio29; PYTHONPATH=$PWD:$PYTHONPATH python3 "$SER5DIR"/$d/full/control.py aes win video) >$d/full/test.log 2>&1
cmp $d/full/aes-win.csv $d/aes-win.csv
cmp $d/full/live.rgb $d/live.rgb
echo "Transfert intégral et cache identiques sur la course."
