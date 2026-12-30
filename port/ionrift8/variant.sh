# Deux lignes dans le premier secteur, bonus modifiés et une station silencieuse.
set -euo pipefail
source env.sh
export PATH="$PWD/sysroot/usr/bin:$PATH" PYTHONPATH="$PWD/console:$PWD/port/ir68_codegen:$PYTHONPATH"
q=port/ionrift8
d=tmp/ionrift8
mkdir -p $d/alt
IR68_ALT_GATES=1 bash $q/build.sh >$d/alt/build.log 2>&1
cp $d/{demo.neo,host.so} $d/alt/
sed 's|tmp/ionrift8|tmp/ionrift8/alt|' $q/run.py >$d/alt/control.py
bash $q/build.sh >$d/build.log 2>&1
(cd lab/work/audio29; PYTHONPATH=$PWD:$PYTHONPATH python3 "$SER5DIR"/$d/alt/control.py aes win) >$d/alt/test.log 2>&1
python3 - <<'PY'
import json
a=json.load(open('tmp/ionrift8/alt/aes-win.json'))
for e,(m,seconds,points,charges) in zip(a['gates'],[(1930,6,40,0),(3570,5,35,1),(8050,13,85,1),(12420,9,65,1)],strict=True):
    assert 0<=e[1]-64*m<436 and e[8:10]==[seconds,points] and e[11]==charges,e
    print(m,e[0],e[8:12])
PY
