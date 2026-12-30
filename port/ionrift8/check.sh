# Depuis la racine de l'atelier IR68-PC.
set -euo pipefail
source env.sh
export PATH="$PWD/sysroot/usr/bin:$PATH" PYTHONPATH="$PWD/console:$PWD/port/ir68_codegen:$PYTHONPATH"
q=port/ionrift8
d=tmp/ionrift8
mkdir -p $d
bash $q/variant.sh >$d/alt.log 2>&1
rustdoc --edition 2021 --test port/ir68_race/README.md --extern ir68_race=$d/libracepc.rlib
rustdoc --edition 2021 --test port/ir68_checkpoint/README.md --extern ir68_checkpoint=$d/libcheckpc.rlib
for lib in checkpoint race traffic motion portal tube beam guide;do
    rustc --edition 2021 -O --cfg 'feature="bake"' --test port/ir68_$lib/lib.rs -o $d/test-$lib
    $d/test-$lib
done
rustc --edition 2021 --test port/ir68_tube/as68.rs -o $d/as-test
$d/as-test
for opt in '' '--cfg ir68_frontier';do
    rustc --edition 2021 -O --test $opt port/ir68_3d/lib.rs -o $d/previous
    $d/previous
done
bash port/ir68_codegen/test_render3d.sh $d/libir68_3d.rlib
(cd lab/work/audio29; PYTHONPATH=$PWD:$PYTHONPATH python3 "$SER5DIR"/$q/run.py aes wall video short)>$d/wall.log 2>&1 || { tail -4 $d/wall.log|cut -c1-144;exit 1; };ls -lh $d/wall.rgb
cp $d/demo.neo $d/tested.neo
ids=""; for m in "aes win video" "aes lose" "aes legacy" "mvs win" "mvs lose" "mvs station" "aes station video";do set -- $m; (cd lab/work/audio29; PYTHONPATH=$PWD:$PYTHONPATH python3 "$SER5DIR"/$q/run.py $m)>$d/$1-$2.log 2>&1 & ids="$ids $!";done;failed=0;for id in $ids; do wait $id || failed=1; done; for f in $d/{aes,mvs}-*.log;do echo $f;head -1 $f|cut -c1-128;tail -1 $f|cut -c1-142;done;test $failed == 0
cmp $d/aes-win.csv $d/aes-legacy.csv;cmp $d/aes-win.csv $d/mvs-win.csv;cmp $d/aes-lose.csv $d/mvs-lose.csv;cmp $d/aes-win-traffic.csv $d/mvs-win-traffic.csv
cmp $d/aes-station.csv $d/mvs-station.csv;cmp $d/aes-win.csv tmp/ionrift7/aes-win.csv
cmp $d/aes-win-rivals.csv $d/mvs-win-rivals.csv
ids=""
for mode in aes mvs;do (cd lab/work/audio29; PYTHONPATH=$PWD:$PYTHONPATH python3 "$SER5DIR"/$q/records.py $mode)>$d/records-$mode.log 2>&1 & ids="$ids $!";done;failed=0;for id in $ids; do wait $id || failed=1;done;cat $d/records-aes.log;tail -3 $d/records-mvs.log;test $failed == 0
bash $q/verify.sh >$d/checkpoints.log
sha256sum $d/{demo.neo,live.rgb,live.pcm,station.rgb,station.pcm} >$d/final.sha
bash $q/cache.sh
sha256sum -c $d/final.sha
bash $q/compare.sh
bash $q/highlights.sh
bash $q/video.sh
