# Contrôles de livraison de la piste standard. Depuis la racine d’IR68-PC.
set -euo pipefail
cd tmp/ionrift8
python3 - <<'PY'
from pathlib import Path
import hashlib,json
cart=hashlib.sha256(Path('demo.neo').read_bytes()).hexdigest()
for mode in ('aes','mvs'):
    def read(name):
        return [list(map(int,l.split(';'))) for l in Path(f'{mode}-{name}.csv').read_text().splitlines()[1:]]
    normal=read('win')
    for test in ('win','station','lose'):
        meta=json.load(open(f'{mode}-{test}.json'))
        assert meta['cart']==cart and not meta['errors'] and meta['restart']
        gates=meta['gates']
        hold=144 if test=='station' else 0
        assert meta['paused']==len(gates)*hold
        run=read(test)
        assert len(gates)==(2 if test=='lose' else 3)
        rows={row[0]:row for row in run}
        for n,event in enumerate(gates,1):
            t,d,cursor,station,wait=event[:5]
            assert cursor==n and wait==hold and station==int(hold>0)
            assert rows[t-1][2]<n*4096*64<=d==rows[t][2]
            assert event[8:10]==[11,75] and event[10] in (0,1,2) and event[11]==1
            assert rows[t][4]-rows[t-1][4]==75
            for tick in range(t+1,t+1+hold):
                assert rows[tick][1:]==rows[t][1:]
        if test=='station':
            moving=[r[1:] for r in run if not any(g[0]<r[0]<=g[0]+hold for g in gates)]
            assert moving==[r[1:] for r in normal]
        print(mode,test,len(gates),'stations',meta['paused'],'ticks de pause',meta['score'],'points')
PY
