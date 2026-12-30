set -euo pipefail
cd tmp/ionrift8
for mode in win station;do
stem=live
file=Ion-Rift.mp4
if [[ "$mode" == station ]];then stem=station;file=Stations.mp4;fi
rate=$(python3 - "$mode" <<'PY'
import json,sys
a=json.load(open('aes-'+sys.argv[1]+'.json'))
print(round(a['hz']*a['samples']/a['frames']))
PY
)
ffmpeg -nostdin -y -loglevel error -f rawvideo -pix_fmt rgb24 -s 320x224 -framerate 15625/264 -i $stem.rgb -f s16le -ac 2 -ar "$rate" -ss 0.067584 -i $stem.pcm -filter:v 'scale=960:720:flags=neighbor,setsar=1' -filter:a 'volume=1.85,aresample=48000' -c:v libx264 -preset veryfast -threads 5 -crf 15 -pix_fmt yuv420p -c:a aac -b:a 128k -movflags +faststart "$file"
ffprobe -v error -show_entries stream=codec_name,avg_frame_rate,duration,nb_frames "$file"
ffmpeg -nostdin -v error -i "$file" -f null -
done
