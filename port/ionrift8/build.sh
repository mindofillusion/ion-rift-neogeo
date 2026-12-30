set -euo pipefail
source env.sh
export PATH="$PWD/sysroot/usr/bin:$PATH" IR68_VASM="$PWD/vasmm68k_mot" IR68_STRICT_ASM=1 PYTHONPATH="$PWD/console:$PWD/port/ir68_codegen:$PYTHONPATH"
q=port/ionrift8
d=tmp/ionrift8
mkdir -p $d
source <(grep '^common=' port/build.sh)
opt=()
if [[ "${IR68_FULL_VRAM:-0}" == 1 ]]; then opt=(--cfg ir68_full_vram); fi
if [[ "${IR68_ALT_GATES:-0}" == 1 ]]; then opt+=(--cfg alternate_gates); fi
rustc "${common[@]:2}" --emit=link --crate-name ir68_checkpoint -o $d/libcheck.rlib port/ir68_checkpoint/lib.rs
rustc --edition 2021 --crate-name ir68_checkpoint --crate-type rlib -O port/ir68_checkpoint/lib.rs -o $d/libcheckpc.rlib
rustc "${common[@]:2}" --emit=link --crate-name ir68_race -o $d/librace.rlib port/ir68_race/lib.rs
rustc --edition 2021 --crate-name ir68_race --crate-type rlib -O port/ir68_race/lib.rs -o $d/libracepc.rlib
rustc "${common[@]:2}" --emit=link --crate-name ir68_guide -o $d/libguide.rlib port/ir68_guide/lib.rs
rustc --edition 2021 --cfg 'feature="bake"' --crate-name ir68_guide --crate-type rlib -O port/ir68_guide/lib.rs -o $d/libguidepc.rlib
rustc "${common[@]:2}" --emit=link --crate-name ir68_beam -o $d/libbeam.rlib port/ir68_beam/lib.rs
rustc --edition 2021 --crate-name ir68_beam --crate-type rlib -O port/ir68_beam/lib.rs -o $d/libbeampc.rlib
rustc "${common[@]:2}" --emit=link --crate-name ir68_traffic -o $d/libtraffic.rlib port/ir68_traffic/lib.rs
rustc --edition 2021 --crate-name ir68_traffic --crate-type rlib -O port/ir68_traffic/lib.rs -o $d/libtrafficpc.rlib
rustc "${common[@]:2}" --emit=link --crate-name ir68_motion -o $d/libmotion.rlib port/ir68_motion/lib.rs
rustc --edition 2021 --crate-name ir68_motion --crate-type rlib -O port/ir68_motion/lib.rs -o $d/libmotionpc.rlib
rustc --edition 2021 port/ir68_tube/as68.rs -o $d/as68
export IR68_AS=$PWD/$d/as68
rustc "${common[@]:2}" --emit=link --crate-name ir68_3d -o $d/libir68_3d.rlib port/ir68_3d/lib.rs
rustc "${common[@]:2}" --emit=link --crate-name ir68_tube -o $d/libtube.rlib port/ir68_tube/lib.rs
rustc --edition 2021 --crate-name ir68_tube --crate-type rlib -O port/ir68_tube/lib.rs -o $d/libir68_tube.rlib
rustc --edition 2021 --crate-name ir68_3d --crate-type rlib -O port/ir68_3d/lib.rs -o $d/libhost.rlib
rustc -O --edition 2021 --crate-name ir68_portal --crate-type rlib port/ir68_portal/lib.rs -o $d/libportal.rlib
rustc --edition 2021 -O "${opt[@]}" --extern ir68_checkpoint=$d/libcheckpc.rlib --extern ir68_race=$d/libracepc.rlib --extern ir68_guide=$d/libguidepc.rlib --extern ir68_beam=$d/libbeampc.rlib --extern ir68_traffic=$d/libtrafficpc.rlib --extern ir68_portal=$d/libportal.rlib --extern ir68_tube=$d/libir68_tube.rlib --extern ir68_3d=$d/libhost.rlib $q/bake.rs -o $d/bake
(cd $d; ./bake)
python3 port/ir68_codegen/compiler.py --out $d/ir68demo.o -- rustc "${common[@]:2}" --extern ir68_3d=$d/libir68_3d.rlib --extern ir68_tube=$d/libtube.rlib --crate-name ir68demo "${opt[@]}" --extern ir68_checkpoint=$d/libcheck.rlib --extern ir68_race=$d/librace.rlib --extern ir68_guide=$d/libguide.rlib --extern ir68_beam=$d/libbeam.rlib --extern ir68_traffic=$d/libtraffic.rlib --extern ir68_motion=$d/libmotion.rlib $q/main.rs
mv $d/ir68demo.s $d/llvm.s
mv $d/assembled.s $d/ir68demo.s
nm -u $d/ir68demo.o
if nm -u $d/ir68demo.o | grep -qw memcpy;then echo "memcpy non disponible sur cette cible";exit 1;fi
cp console/header.inc $d/
cp console/startup.s $d/startup.s
rustc --edition 2021 --crate-name audio68 --crate-type rlib -O port/audio68/src/lib.rs -o $d/libaudio68.rlib
rustc --edition 2021 -O --extern audio68=$d/libaudio68.rlib $q/announcer.rs -o $d/voice
rustc --edition 2021 $q/cart.rs -o $d/cart
(cd $d
./voice
mv c1.bin atlas.bin
python3 ../../console/packneo.py "ION RIFT 8"
./cart
)
rustc --edition 2021 -Awarnings --crate-type cdylib -O -Coverflow-checks=off --extern ir68_3d=$d/libhost.rlib --extern ir68_tube=$d/libir68_tube.rlib "${opt[@]}" --extern ir68_checkpoint=$d/libcheckpc.rlib --extern ir68_race=$d/libracepc.rlib --extern ir68_guide=$d/libguidepc.rlib --extern ir68_beam=$d/libbeampc.rlib --extern ir68_traffic=$d/libtrafficpc.rlib --extern ir68_motion=$d/libmotionpc.rlib $q/main.rs -o $d/host.so
python3 - <<'PY'
from batch114t import check_link
from pathlib import Path
import json
d=Path("tmp/ionrift8")
cart=(d/"demo.neo").read_bytes()
raw=cart[4096:4096+1048576]
p1=bytearray(len(raw))
p1[::2],p1[1::2]=raw[1::2],raw[::2]
linked=check_link((d/"ir68demo.o").read_bytes(),json.loads((d/"carte.json").read_text()),p1,json.loads((d/"ir68demo.json").read_text()))
if not linked:raise ValueError("Aucune boucle de projection vérifiée")
(d/"link.json").write_text(json.dumps(linked,indent=2))
PY
