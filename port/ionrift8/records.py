"""Essai de bout en bout sur les ports manette. Aucune écriture dans la RAM du jeu."""
from runner import boot,C
import os,sys,struct
from pathlib import Path
u=Path(os.environ['SER5DIR'])/'tmp/ionrift8'
mode=sys.argv[1]
cart=bytearray((u/'demo.neo').read_bytes())
d=boot(0,cart,{'ngh':'0729'},'standard',0,mode=='aes')
a=d.workram()
def read(i):return int.from_bytes(C.string_at(a+i,2),'big')
def video(x,y):return int.from_bytes(C.string_at(d.vram()+2*(0x7002+32*x+y),2),'little')&4095
def check(ok,*details):
    if not ok: raise RuntimeError(details)
def step(k=0):
    before=read(0xbd8)
    d.step(k,0)
    check(read(0xbd8)==before+1,before,read(0xbd8))
    check(not d.errors25() and not d.overflow25(),before)
def wait(n):
    for i in range(n):step()
def key(k):step(k);wait(4)
for i in range(600):
    d.step(0,0)
    if read(0xbd8)==30:break
check(read(0xbd8)==30)
def standings():
    return [(read(0xda0+10*i),read(0xda2+10*i),''.join(chr(read(0xda4+10*i+2*j)) for j in range(3))) for i in range(5) if read(0xda2+10*i)]
records=[]
def validate():
    check(standings()==records,standings(),records)
    for i,(score,stage,name) in enumerate(records):
        for x,s in [(11,name),(19,'%05d'%score),(29,str(stage))]:
            rendered=''.join(chr(video(x+j,10+2*i)) for j in range(len(s)))
            check(rendered==s,rendered,s)
key(32); validate();key(16)
keys=[int(l.split(';')[1]) for l in (u/'aes-win-traffic.csv').read_text().splitlines()[1:]]
for case in ['practice','idle','course','idle']:
    for n in range(5800):
        k=keys[n] if case=='course' and n<len(keys) else (128 if case=='practice' else 16) if n==0 else 0
        step(k)
        if read(0xb00)>1:break
    check(n<5799,n,case)
    print(case,n,read(0xb00),read(0xb12),flush=True)
    wait(64)
    if case!='practice':
        tag=['BZA','CZA','DZA'][len(records)]
        for i in range(ord(tag[0])-65):key(1)
        key(8);key(2)
        records.append((read(0xb12),read(0xb10),tag))
        records.sort(key=lambda t:-t[0])
    validate()
    key(16);check(read(0xb00)==0,read(0xb00))
    key(32);validate();print(standings(),flush=True)
    key(32);check(read(0xd90)==0)
print(mode,'OK')
