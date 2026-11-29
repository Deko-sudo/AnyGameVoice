"""Run the existing Node browser regressions against an isolated local studio.

Node must resolve its Playwright installation. NODE_PATH may specify its location.
The Chromium override is shared with the Python browser checks.
"""
from pathlib import Path
from tempfile import TemporaryDirectory
import os
import subprocess
from project_parity import ROOT, studio

TESTS = (
    "test_rust_navigation.cjs",
    "test_rust_dubbing.cjs",
    "test_rust_ui_lifecycle.cjs",
    "ui_rust_parity/compare.cjs",
)


def main():
    with TemporaryDirectory(prefix="agv-legacy-checks-") as tmp:
        with studio(ROOT, Path(tmp)) as base:
            env = {**os.environ, "AGV_UI_URL": base}
            for test in TESTS:
                subprocess.run(["node", str(ROOT / "tests" / test)], env=env, cwd=ROOT, check=True)


if __name__ == "__main__":
    main()
