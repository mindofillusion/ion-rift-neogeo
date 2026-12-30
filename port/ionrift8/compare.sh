# Les deux courses sont présentées au rythme original. Entrées identiques sur les deux versions. Le son provient de la 08.
set -euo pipefail
q=port/ionrift8
d=tmp/ionrift8
rustc -O --edition 2021 $q/audit.rs -o $d/audit
cd "$d"
./audit > fluidite.csv 2>audit.log
cat audit.log
raw=(-f rawvideo -pix_fmt rgb24 -s 320x224 -framerate 15625/264)
both=(-nostdin -loglevel error -y "${raw[@]}" -i ../ionrift7/live.rgb "${raw[@]}" -i live.rgb)
font=/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf
header="scale=1280:480:flags=neighbor,setsar=1,pad=1280:544:0:64:color=0x080c23,drawbox=x=0:y=60:w=640:h=4:color=0xff805f:t=fill,drawbox=x=640:y=60:w=640:h=4:color=0x27e2ed:t=fill,drawtext=fontfile=$font:text='07    /    AVANT':fontsize=23:fontcolor=0xffb98a:x=24:y=16,drawtext=fontfile=$font:text='08    /    APRÈS':fontsize=23:fontcolor=0x70f3ee:x=664:y=16,drawtext=fontfile=$font:text='ION RIFT':fontsize=19:fontcolor=white:x=508:y=19,drawtext=fontfile=$font:text='ION RIFT':fontsize=19:fontcolor=white:x=1148:y=19"
rate=$(python3 -c 'import json;a=json.load(open("aes-win.json"));print(round(a["hz"]*a["samples"]/a["frames"]))')
ffmpeg "${both[@]}" -f s16le -ac 2 -ar "$rate" -ss 0.067584 -i live.pcm -filter_complex "[0:v][1:v]hstack=inputs=2:shortest=1,settb=264/15625,setpts=N,$header[v]" -map "[v]" -map 2:a -af "volume=1.85,aresample=48000" -c:a aac -b:a 128k -r 15625/264 -c:v libx264 -preset veryfast -threads 6 -crf 13 -pix_fmt yuv420p -movflags +faststart Avant-apres.mp4
ffprobe -v error -show_entries stream=codec_name,avg_frame_rate,duration,nb_frames Avant-apres.mp4
ffmpeg -nostdin -v error -i Avant-apres.mp4 -f null -
ffmpeg "${both[@]}" -filter_complex "[0:v][1:v]hstack=inputs=2,select='eq(n,988)+eq(n,1003)+eq(n,1035)',$header,tile=1x3" -frames:v 1 Evolution.png
ffmpeg -nostdin -loglevel error -y "${raw[@]}" -i live.rgb -vf "select='eq(n,270)+eq(n,1680)+eq(n,2560)+eq(n,3200)',scale=640:480:flags=neighbor,setsar=1,tile=2x2" -frames:v 1 Secteurs.png
ffmpeg "${both[@]}" -filter_complex "[0:v][1:v]hstack=inputs=2,select='eq(n,993)',$header" -frames:v 1 Comparatif.png
ffmpeg -nostdin -loglevel error -y "${raw[@]}" -i station.rgb -vf "select='eq(n,1063)',scale=960:720:flags=neighbor,setsar=1" -frames:v 1 Station.png
for spec in 'Accueil 32' 'Classement 3729';do
    set -- $spec
    ffmpeg -nostdin -loglevel error -y "${raw[@]}" -i live.rgb -vf "select='eq(n,$2)',scale=960:720:flags=neighbor,setsar=1" -frames:v 1 "$1.png"
done
