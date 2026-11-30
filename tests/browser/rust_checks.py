"""Start an isolated real studio and run Rust-owned browser regression checks."""

from pathlib import Path
from tempfile import TemporaryDirectory
import os
import subprocess
import sys

from project_parity import ROOT, studio


def main():
    with TemporaryDirectory(prefix='agv-rust-checks-') as tmp:
        with studio(ROOT, Path(tmp)) as base:
            env = {**os.environ, 'AGV_UI_URL': base, 'AGV_TEST_PYTHON': sys.executable}
            subprocess.run(
                ['cargo', 'run', '--locked', '--manifest-path',
                 str(ROOT / 'tools/browser-checks/Cargo.toml'), '--', *sys.argv[1:]],
                env=env, cwd=ROOT, check=True,
            )


if __name__ == '__main__':
    main()
