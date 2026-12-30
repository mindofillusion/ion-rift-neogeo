"""Capture sur la machine émulée. Entrées uniquement sur le port de la manette."""
from runner import boot,C
import numpy as np
from pathlib import Path
import sys,os,struct,json,hashlib
from PIL import Image
u=Path(os.environ['SER5DIR'])/'tmp/ionrift8'

mode,case=sys.argv[1:3]
capture='video' in sys.argv
cart=bytearray((u/'demo.neo').read_bytes())
d=boot(0,cart,{'ngh':'0729'},'standard',0,mode=='aes')
def commands():
    n=d.ion_count()
    if not 0<=n<=256:raise RuntimeError('sound command overflow')
    return [(d.ion_read(i),d.ion_tick(i)) for i in range(n)]
if hasattr(d,'ion_tick'):d.ion_tick.restype=C.c_uint64
events=[]
def save_sound():
    (u/f'{mode}-{case}-sound.json').write_text(json.dumps(events))
    (u/f'{mode}-{case}.pcm').write_bytes(audio)
a=d.workram()
def read(offset,n=2):return int.from_bytes(C.string_at(a+offset,n),'big')
host=C.CDLL(str(u/"host.so"))
host.step_input.restype=C.c_void_p
host.ir68_init()
checks=[(0x300,'4HI18H'),(0x900,'18i'),(0xa00,'6I'),(0x222,'3H'),(0x600,'32H'),(0x948,'6i'),(0xa18,'2I'),(0x330,'3H'),(0x960,'12i'),(0xa20,'4I'),(0x5e0,'16H'),(0x990,'18i'),(0xa30,'6I'),(0x640,'24H'),(0x490,'6H'),(0x4a0,'4H'),(0x500,'10H')]
def state(addr,offset,fmt,order):
    return struct.unpack(order+fmt,C.string_at(addr+offset,struct.calcsize(order+fmt)))
def check(ok,details):
    if not ok:raise RuntimeError(details)
observed={}
steered=set()
largest=0
motion=[]
start=None
errors={}
prev=0
slots=None
slot_checks=0
switches=0
last_order=None
first=0
last=None
lane=[0,0,-4,-10,0,-10,10,0,0,6,12,14,9,3,-4,-10,-14,-12,-8,0,6,11,14,8,2,-6,-12,-8,0,6,12,6]
beam=[]
fleet=[]
v=[]; levels=set(); top=0; raw=hashlib.sha256();audio=bytearray();images=set();run=0
full_video=hashlib.sha256();inputs=hashlib.sha256()
stem=case if case in ('station','wall') else 'live'
gates=[];paused=0;seen=0;holding=False
out=(u/(stem+'.rgb')).open('wb') if capture else None
script={}
if case=="station":
    for row in (u/f'{mode}-win-traffic.csv').read_text().splitlines()[1:]:
        tick,key,*_=map(int,row.split(';'))
        script[tick-1]=key
for j in range(6100):
    t=j-start if start!=None else -1
    joy=0
    if t>=115:
        if case!="lose":
            x=read(0xb06); x=x if x<32768 else x-65536
            n=read(0xb08,4)//4096
            target=4*lane[n%32] if t>178 else 0
            joy=16 | (4 if x>target+2 else 8 if x<target-2 else 0)
            if t-paused in (372,1000,1230,2000,2650):joy|=32
        elif t<119:joy=16
    if case=='wall':joy=128 if t==115 else 20 if 117<=t<168 else 16 if t>116 else 0
    if case=="wall" and t>=115 and t<170:print(t,read(0xb06),read(0xb94),read(0xb04),read(0xbda))
    if case=="legacy" and t==40:joy|=64
    if case=="lose" and t in (36,86):joy=32
    if case=="station" and t>=115 and last==None:
        joy=script.get(t-paused,16) if read(0xe64)==0 else 0
    if last!=None:
        joy={70:1,74:8,78:2,82:8,86:1,101:16}.get(t-last,0)
    launch=case=="station" and t==115
    start_button=int(launch or last!=None and last+120<t<last+125)
    inputs.update(bytes((joy,start_button)))
    ptr=d.step(joy,start_button)
    sounds=commands() if hasattr(d,'ion_count') else []
    count=read(0xbd8)
    if start==None:
        if not 1<=count<=2:continue
        start=j;t=0
        for _ in range(read(0xb02)-1):host.step_input(0)
    events.extend((t,k,cycle) for k,cycle in sounds)
    if prev:check(count==prev+1,(j,prev,count))
    prev=count
    check(not d.errors25() and not d.overflow25(),(j,d.errors25(),d.overflow25()))
    expected=host.step_input(read(0xb1e))
    actual_gate=state(a,0xe60,'13H','>')
    reference=state(expected,0xe60,'13H','<')
    check(actual_gate==reference,('checkpoint',t,actual_gate,reference))
    if actual_gate[2]>0: paused+=1
    if last==None and case=="station" and paused:
        race=state(a,0xb00,'4HI18H','>')+state(a,0xc00,'3H','>')
        fixed=race[:14]+race[15:]
        if holding:check(fixed==saved,('course en pause',t,saved,fixed))
        saved=fixed
        holding=actual_gate[2]>0
    if last==None and actual_gate[0]>seen:
        seen=actual_gate[0]
        gates.append([t,read(0xb08,4),*actual_gate,read(0xb0c),read(0xb12)])
    position=0xb00
    for offset,fmt in checks:
        if offset==0x948:position=0xbe0
        if offset in (0x960,0xa20,0x5e0,0x990,0xa30,0x640,0x490,0x4a0,0x500):position=offset
        x=state(a,position,fmt,">");position+=struct.calcsize(">"+fmt)
        y=state(expected,offset,fmt,"<")
        if x!=y and offset not in errors:
            errors[offset]=j
            print(j,hex(offset),[(i,v,w) for i,(v,w) in enumerate(zip(x,y)) if v!=w][:6],flush=True)
    for at,cnt in [(0xd00,38),(0xd90,33)]:
        check(state(a,0xe00 if at==0xd90 else at,str(cnt)+'H','>')==state(expected,at,str(cnt)+'H','<'),('profil',t,at,state(a,0xe00 if at==0xd90 else at,str(cnt)+'H','>'),state(expected,at,str(cnt)+'H','<')))
    if capture:
        beam.append([t,read(0xb16)]+[read(0x640+i*2) for i in range(24)]+[read(0xa18,4)]+[read(0xa30+i*4,4) for i in range(6)]+[read(0xa1c,4)]+[read(0x638+i*2) for i in range(4)]+[read(0x5e0+2*i) for i in range(40)]+[read(0x500+i*2) for i in range(10)]+[read(0x968+i*12,4)>>9 for i in range(4)]+[read(0x908+12*(5-i),4)>>9 for i in range(6)])
    # Vérifier la présentation précédente dans la VRAM réellement lue par Geo-Lith.
    if case!='legacy':
        if slots is not None:
            vram=d.vram()
            def word(i):return int.from_bytes(C.string_at(vram+2*i,2),"little")
            for idx,(word0,sx,sy,pal,layer) in enumerate(slots):
                active=69+idx*4+layer
                other=69+idx*4+55-layer
                for c in range(4):
                    check(word(0x8200+other+c)==0,("double",t,idx,c))
                    check(word(0x8200+active+c)==sy,("y",t,idx,c,sy,word(0x8200+active+c)))
                    if sy:
                        check(word(0x8400+active+c)==(sx+2048*c)%65536,("x",t,idx,c))
                        check(word((active+c)*64)==word0+3*c,("tile",t,idx,c))
                        check(word((active+c)*64+1)==pal,("pal",t,idx,c))
                    slot_checks+=1
        slots=[tuple(read(0x5e0+8*i+2*k) for k in range(4))+(read(0x500+i*2),) for i in range(10)]
        orders=[s[-1] for s in slots]
        if last_order is not None:switches+=sum(1 for x,y in zip(last_order,orders) if x!=y)
        last_order=orders
    pixels=C.string_at(ptr+24*1280,224*1280)
    full_video.update(pixels)
    if t>5:raw.update(pixels)
    audio.extend(C.string_at(d.audio25(),d.count25()*2))
    if capture:
        actual=np.frombuffer(pixels,'u1').reshape(224,320,4)[:,:,2::-1].copy()
        if t>=4:out.write(actual.tobytes())
        if (last and t-last in (85,95,115)) or t in (44,196,275,408,711,974,1400,2100,2600) or (t<900 and t%15==0) or (last and t==last+40):
            Image.fromarray(actual).resize((960,672),0).save(u/f'{stem}screen{t}.png')
    if capture and ((t==440 and "short" in sys.argv) or (last and t>last+134)):
        (u/f"{mode}-{case}-beam.csv").write_text("".join(";".join(map(str,row))+"\n" for row in beam))
    if t==440 and "short" in sys.argv:
        check(not errors,errors)
        save_sound()
        info=dict(frames=t+1,errors=errors,video_sha256=full_video.hexdigest(),
                  audio_sha256=hashlib.sha256(audio).hexdigest(),input_sha256=inputs.hexdigest())
        (u/f'{mode}-{case}.json').write_text(json.dumps(info,indent=2))
        sys.exit(0)
    if t%2==0:images.add(hashlib.blake2s(pixels).digest())
    stateid=read(0xb00)
    if stateid==1 and last==None:
        for i in range(8):
            tag,y,goal,cooldown=state(a,0xd00+8*i,"HhhH",">")
            if tag==0: continue
            if tag not in observed:observed[tag]=(y,y,0)
            start_y,prev_y,way=observed[tag]
            if y!=prev_y:
                move=y-prev_y
                check(abs(move)<=2 and move*way>=0,('direction',t,tag,prev_y,y,way))
                largest=max(largest,abs(move));steered.add(tag);way=move
                motion.append((t,tag,start_y,prev_y,y,goal,cooldown))
            observed[tag]=(start_y,y,way)
        if not first:first=t
        fleet.append([t,read(0xb1e),read(0xbda)]+[read(0x5e0+8*i) for i in range(4)]+[read(0x968+12*i,4)>>9 for i in range(4)])
        v.append([t,read(0xb04),read(0xb08,4),read(0xb10),read(0xb12),read(0xb24),read(0xb1c)])
        levels.add(read(0xb10))
    if stateid>1 and last==None:
        last=t
        print("end",stateid,t,v[-1])
        result=stateid; finish_score=read(0xb12);finish_distance=read(0xb08,4);finish_cores=read(0xb24)
    if last and t==last+110:
        check(read(0xda0)==finish_score and read(0xda2)==v[-1][3] and [read(0xda4+i*2) for i in range(3)]==[66,90,66],('scores',t,read(0xda0),[read(0xda4+i*2) for i in range(3)]))
    if last and t>last+134:
        check(stateid==1 and read(0xb10)==1 and read(0xb12)==0,("replay",stateid,read(0xb10),read(0xb12),read(0xb1e),read(0xb28),read(0xb02)))
        break
else:raise RuntimeError('aucune arrivée')
freq=12000000/202752
peak=max(r[1] for r in v)
speed={}
for mph in (510,649,664,900):
    distances=[b[2]-a[2] for a,b in zip(v,v[1:]) if b[1]==a[1]==mph]
    if distances:speed[mph]=[len(distances),round(sum(distances)*freq/(len(distances)*64*0.44704),3)]
audio_peak=max(abs(np.frombuffer(audio,dtype='<i2').astype('i4')))
(u/f"{mode}-{case}-rivals.csv").write_text("tick;tag;origin;from;to;goal;cooldown\n"+''.join(';'.join(map(str,row))+'\n' for row in motion))
record=dict(gates=gates,paused=paused,rivals=len(observed),dodged=len(steered),max_lateral=largest,slot_checks=slot_checks,switches=switches,skip_map=read(0x236),skip_ship=read(0x238),skip_objects=read(0x23a),mode=mode,case=case,cart=hashlib.sha256((u/"demo.neo").read_bytes()).hexdigest(),frames=t+1,presentations=read(0xbda),gameplay=len(v),hz=freq,
    level=sorted(levels),peak=peak,speed=speed,time=(last-first)/freq,end=result,restart=True,first=first,
    score=finish_score,distance_m=finish_distance/64,cores=finish_cores,errors=errors,video_hash=raw.hexdigest(),
    samples=len(audio)//4,audio_peak=int(audio_peak),sampled_unique=len(images))
record.update(video_sha256=full_video.hexdigest(),audio_sha256=hashlib.sha256(audio).hexdigest(),input_sha256=inputs.hexdigest())
save_sound()
print(record)
(u/f'{mode}-{case}.json').write_text(json.dumps(record,indent=2))
(u/f"{mode}-{case}.csv").write_text("frame;mph;distance64;stage;score;cores;impact\n"+''.join(';'.join(map(str,row))+'\n' for row in v))
(u/f"{mode}-{case}-traffic.csv").write_text("frame;joy;presented;tile0;tile1;tile2;tile3;z0;z1;z2;z3\n"+''.join(';'.join(map(str,row))+'\n' for row in fleet))
if capture:
    out.close()
    (u/(stem+'.pcm')).write_bytes(audio)
    (u/('trace.csv' if stem=='live' else stem+'-trace.csv')).write_text("frame;mph;distance64;stage;score;cores;impact\n"+''.join(';'.join(map(str,row))+'\n' for row in v))
check(not errors and audio_peak>0 and result==(2 if case!="lose" else 3),record)
