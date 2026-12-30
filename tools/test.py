"""Run the portable library tests with Python 3 and a host rustc."""
from pathlib import Path
import subprocess
import tempfile
import os
import sys

ROOT = Path(sys.argv[1]).resolve() if len(sys.argv)>1 else Path(__file__).resolve().parents[1]
MODULES = "checkpoint race traffic motion portal tube beam guide".split()


def main():
    sources = [ROOT / "port" / ("ir68_" + name) / "lib.rs" for name in MODULES]
    sources.append(ROOT / "port" / "ir68_tube" / "as68.rs")
    with tempfile.TemporaryDirectory() as work:
        for i, path in enumerate(sources):
            exe = Path(work) / (f"suite{i}" + (".exe" if os.name == "nt" else ""))
            flags = ['--cfg', 'feature="bake"'] if path.name == "lib.rs" else []
            print(path.relative_to(ROOT), flush=True)
            subprocess.run(["rustc", "--edition", "2021", "-O", "--test",
                            *flags, str(path), "-o", str(exe)], check=True)
            subprocess.run([str(exe)], check=True)


if __name__ == "__main__":
    main()
