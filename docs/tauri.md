# Tauri Desktop Shell

Native window around the existing Python backend + web UI.
The studio logic and appearance run in Rust/WebAssembly; Python runs the backend. The shell spawns
`python app/main.py ui 8000` on startup and kills it on exit.

## Layout

- `tauri.conf.json` — `frontendDist: ../ui` (the static SPA),
  `devUrl: http://127.0.0.1:8000`, `beforeDevCommand` starts the backend.
- `src/main.rs` — spawn backend if port 8000 is free, kill on `RunEvent::Exit`.
- `capabilities/default.json` — minimal (`core:default` + dragging).
- Icons in `src-tauri/icons/` are distribution formats of `ui/icon.svg`.

## Dev

```bash
cargo install tauri-cli --version "^2"
python -m venv venv && venv\Scripts\activate
pip install -r requirements.txt
cargo tauri dev
```

## Build

```bash
scripts/build-rust-ui.sh
# 1) Python backend as native sidecar (no Python needed on target):
python scripts/build_bundle.py --tauri-sidecar
# 2) Shell + installer:
cargo tauri build
```

Output: `src-tauri/target/release/bundle/`. The shell first tries
`anygamevoice-backend[.exe]` or the development name `binaries/anygamevoice-backend-<triple>[.exe]` next to the app binary
(`externalBin` in `tauri.conf.json`), then falls back to
`python app/main.py ui` for dev. Full flow documented in
[bundle.md](bundle.md).

## Notes

- `cargo check` needs crates.io access; some locked-down machines
  (AppLocker/WDAC) block locally built build-scripts — use a normal
  dev machine or GitHub-hosted CI runners.
- The web UI also runs standalone (`python app/main.py ui 8000`),
  so the desktop shell is strictly optional.
