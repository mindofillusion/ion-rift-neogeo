# Comparatif court avec reprise des mêmes images à vitesse divisée par quatre.
set -euo pipefail
cd tmp/ionrift8
font=/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf
: >clips.txt
pair(){
    local id=$1 file=$2 start=$3 count=$4 speed=$5 tag=$6
    local raw=(-f rawvideo -pixel_format rgb24 -s 320x224 -framerate 15625/$((264*speed)) -skip_initial_bytes $((start*215040)))
    local h="scale=1280:480:flags=neighbor,setsar=1,pad=1280:548:0:68:color=0x080c23,drawtext=fontfile=$font:text='07   /   AVANT':fontsize=23:fontcolor=0xffb98a:x=24:y=19,drawtext=fontfile=$font:text='08   /   APRÈS':fontsize=23:fontcolor=0x70f3ee:x=w-text_w-24:y=19,drawtext=fontfile=$font:text='$tag':fontsize=22:fontcolor=white:x=(w-text_w)/2:y=20"
    ffmpeg -y -nostdin -loglevel error "${raw[@]}" -i ../ionrift7/$file.rgb "${raw[@]}" -i $file.rgb -filter_complex "[0:v][1:v]hstack=inputs=2,$h,fps=15625/264" -frames:v $((count*speed)) -threads 5 -c:v libx264 -crf 13 -preset veryfast -pix_fmt yuv420p -an seq$id.mp4
    echo "file seq$id.mp4" >>clips.txt
}
pair 1 live 874 244 1 'STATION 01    /    TEMPS RÉEL'
pair 2 live 961 64 4 'FRANCHISSEMENT    /    RALENTI ×4'
pair 3 live 1710 236 1 'STATION 02    /    TEMPS RÉEL'
pair 4 live 2610 233 1 'STATION 03    /    TEMPS RÉEL'
pair 5 live 2690 64 4 'PORTIQUE    /    RALENTI ×4'
pair 6 live 3530 224 1 'ARRIVÉE ET CLASSEMENT'
ffmpeg -nostdin -loglevel error -y -f concat -safe 0 -i clips.txt -c copy -movflags +faststart Extraits.mp4
ffprobe -v error -show_entries stream=codec_name,avg_frame_rate,duration,nb_frames Extraits.mp4
ffmpeg -nostdin -v error -i Extraits.mp4 -f null -
