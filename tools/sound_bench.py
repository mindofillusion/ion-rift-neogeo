"""Build a separate instrumented copy of the Linux Geolith test bench."""
from pathlib import Path
import tempfile
import shutil
import subprocess
import sys

source = Path.cwd()
bench = Path(tempfile.mkdtemp(prefix="ion-audio-",dir="/tmp")) / 'audio29'
bench.mkdir()
for name in ['watch.h', 'bus26.h', 'patch26.py','layouts.json']:
    shutil.copyfile(source / name, bench / name)
for name in ['ir68lists','ir68v14','nas24','nas25']:
    (bench.parent / name).symlink_to(source.parent / name, target_is_directory=True)
instrument = """
bus = Path('build/bus.c')
text = bus.read_text()
assert text.count('geo_z80_nmi();') == 2
bus.write_text('''
unsigned visible29;
static unsigned count_ion;
static unsigned char codes_ion[256];
extern unsigned long long clock25(void);
static unsigned long long tick_ion[256];
unsigned ion_count(void) { unsigned n=count_ion; count_ion=0; return n; }
unsigned ion_read(unsigned i) { return codes_ion[i]; }
unsigned long long ion_tick(unsigned i) { return tick_ion[i]; }
''' + text.replace('geo_z80_nmi();','''
if(count_ion<256){
    codes_ion[count_ion]=ngsys.sound_code;
    tick_ion[count_ion]=clock25();
}
count_ion++;
geo_z80_nmi();
'''))
"""
script = (source/'linuxbuild.py').read_text()
marker = 'apply(Path("build/bus.c"))'
assert script.count(marker)==1
(bench/'linuxbuild.py').write_text(script.replace(marker, marker+'\n'+instrument))
subprocess.run([sys.executable,'linuxbuild.py'],cwd=bench,check=True,stdout=sys.stderr)
print(bench)
