"""Compare two complete instrumented runs, including their raw audio."""
import hashlib
import json
from pathlib import Path
import sys
import numpy as np

ROOT = Path(__file__).resolve().parents[1]
ref, cur = map(Path, sys.argv[1:3])
old, new = (p / 'tmp/ionrift8' for p in (ref, cur))
report = dict(scenarios=[], records={})


def require(ok, label):
    if not ok:
        raise ValueError(label)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def read(directory, filename):
    return json.loads((directory / filename).read_bytes())


def audio(path, meta):
    raw = path.read_bytes()
    require(digest(raw) == meta['audio_sha256'], path)
    pcm = np.frombuffer(raw, '<i2').astype('f8')
    frames = np.square(pcm[:len(pcm)//2048*2048].reshape(-1, 2048))
    return np.sqrt(frames.mean(axis=1)), float(np.sqrt(np.mean(pcm**2)))


def compare(mode, case):
    stem = mode + '-' + case
    name = stem + '.json'
    a, b = [read(d, name) for d in (old, new)]
    # Only the cart digest and raw sound can vary. Check the latter below.
    strict = lambda m: {k:v for k,v in m.items() if k not in ('cart','audio_sha256','audio_peak')}
    require(strict(a) == strict(b) and not a['errors'], stem + ' state, video or input')
    if case != 'wall':
        for suffix in ['.csv', '-rivals.csv', '-traffic.csv']:
            f = stem + suffix
            require((old/f).read_bytes() == (new/f).read_bytes(), f)
    if case in ('win','lose','station'):
        archive = ROOT / 'validation'
        baseline = read(archive, name)
        require(all(a[k] == v for k,v in baseline.items()), stem + ' historical metrics')
        f = stem + '.csv'
        require((archive/f).read_bytes() == (old/f).read_bytes(), f + ' historical trace')
    if case == 'legacy':
        require((new/(stem+'.csv')).read_bytes() == (new/(mode+'-win.csv')).read_bytes(), stem)
    x,y = [read(d, stem+'-sound.json') for d in (old,new)]
    require(x and [v[:2] for v in x] == [v[:2] for v in y], stem+' Z80 command or frame')
    (e1,r1),(e2,r2) = [audio(d/(stem+'.pcm'),m) for d,m in [(old,a),(new,b)]]
    corr = float(np.corrcoef(e1,e2)[0,1])
    require(corr >= 0.999 and 0.99 <= r2/r1 <= 1.01, stem+' audio level or envelope')
    return dict(case=stem, frames=a['frames'], video_sha256=a['video_sha256'],
                inputs_sha256=a['input_sha256'], sound_commands=len(x),
                pcm_identical=a['audio_sha256']==b['audio_sha256'],
                reference_pcm=a['audio_sha256'], current_pcm=b['audio_sha256'],
                rms_ratio=round(r2/r1,7), rms_correlation=round(corr,7))


for key, d in [('reference',old),('current',new)]:
    report[key] = dict(cart=digest((d/'demo.neo').read_bytes()), code_bytes=(d/'rust.bin').stat().st_size)
for mode in ('aes','mvs'):
    for case in ('win','station','lose','wall','legacy'):
        report['scenarios'].append(compare(mode,case))
    name = mode+'-records.log'
    result = (ref/name).read_text()
    require(result == (cur/name).read_text() and result.strip().endswith(mode+' OK'), name)
    report['records'][mode] = result.splitlines()
report['frames'] = sum(r['frames'] for r in report['scenarios'])
report['sound_commands'] = sum(r['sound_commands'] for r in report['scenarios'])
(cur/'TNR.json').write_text(json.dumps(report,indent=2)+'\n')
print('OK',report['frames'],'frames,',report['sound_commands'],'sound commands')
