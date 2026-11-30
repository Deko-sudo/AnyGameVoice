"""Verify the actual frozen executable serves all offline Rust UI resources.

The process runs in an isolated temporary directory, uses a free loopback port and
never starts synthesis, downloads models or calls a cloud provider.
"""
import argparse
import os
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
import time
from urllib.error import HTTPError
from urllib.request import urlopen


def check(binary):
    binary = Path(binary).resolve(strict=True)
    with TemporaryDirectory(prefix="agv-bundle-check-") as tmp:
        tmp = Path(tmp)
        log = tmp / "server.log"
        env = {**os.environ, "ANYGAMEVOICE_HOME": str(tmp / "state"), "NO_COLOR": "1"}
        banner = subprocess.run([str(binary)], env=env, cwd=tmp, capture_output=True, check=True, timeout=30)
        assert b"AnyGameVoice v0.1.1" in banner.stdout, banner.stdout
        with log.open("wb") as stream:
            server = subprocess.Popen([str(binary), "ui", "0"], env=env, cwd=tmp, stdout=stream, stderr=stream)
            try:
                for _ in range(600):
                    output = log.read_text(errors="replace")
                    found = re.search(r"Uvicorn running on (http://127\.0\.0\.1:\d+)", output)
                    if found:
                        base = found[1]
                        break
                    if server.poll() is not None:
                        raise AssertionError(output)
                    time.sleep(0.1)
                else:
                    raise AssertionError(output)

                def resource(path):
                    with urlopen(base + path, timeout=10) as response:
                        assert response.status == 200
                        return response.read(), response.headers

                index, _ = resource("/")
                assert b'id="welcome-dialog"' in index and b"/assets/rust-ui-loader.js" in index
                wasm, headers = resource("/assets/rust-ui/anygamevoice_ui_bg.wasm")
                assert wasm.startswith(b"\x00asm\x01\x00\x00\x00")
                assert headers.get_content_type() == "application/wasm"
                for asset in ("rust-ui/anygamevoice_ui.js", "rust-ui-loader.js", "studio.css", "themes.css",
                              "rust-ui/dialogue.css", "fonts/Manrope.ttf", "licenses/material-colors-MIT.txt"):
                    content, _ = resource("/assets/" + asset)
                    assert content, asset
                for legacy in ("studio.js", "model-studio.js", "appearance.js", "custom-color.js", "themes.js"):
                    try:
                        resource("/assets/" + legacy)
                    except HTTPError as error:
                        assert error.code == 404
                    else:
                        raise AssertionError(f"Removed application code shipped: {legacy}")
                print("Bundle 0.1.1: startup, offline Rust assets, WASM MIME, licenses and legacy-file removal passed")
            finally:
                if os.name == "nt":
                    # The one-file bootloader owns a child Python process. Stop
                    # this test's whole tree before removing its open log/state.
                    subprocess.run(["taskkill", "/PID", str(server.pid), "/T", "/F"],
                                   capture_output=True, check=False)
                else:
                    server.terminate()
                try:
                    server.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    server.kill()
                    server.wait()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary")
    check(parser.parse_args().binary)
