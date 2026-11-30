# Rust UI contract — v0.1.1

The studio's maintained interface code is Rust. Python continues to own the local
API and dubbing pipeline. The optional native window is also Rust/Tauri.
The rollback tag `stable-before-rust-ui-722835d` pins
`722835d09db955e1299c97ebdbf307549ec48bba`; it is retained on GitHub.

## Ownership

| Component | Rust source |
| --- | --- |
| Project metadata, voice configuration, busy state | `ui-rust/src/project.rs`, `player.rs`, `studio.rs` |
| Dialogue rows, filtering, paging and result matching | `dialogue.rs` |
| Cast and voice assignments | `cast.rs` |
| Translation settings and requests | `dubbing.rs` |
| Folder, Steam library and SDK selection | `picker.rs` |
| Automatic generation and job recovery | `automatic.rs` |
| Installation consent, UUID task progress and recovery | `setup.rs` |
| Project JSON import, export and editor | `project_io.rs` |
| Manual jobs, playback, mod verification and removal | `jobs.rs` |
| Cloud/local wizard, provider connections, rankings, research and references | `models/` |
| Appearance, storage and custom palettes | `appearance.rs`, `color_scheme.rs`, `theme_catalog.rs` |
| Page markup and the complete stylesheet | `page_assets/` |
| Browser asset and binding generation | `bin/build-ui.rs`, `bin/studio-styles.rs` |

`ui/index.html`, `studio.css`, `themes.css`, `rust-ui-loader.js` and `rust-ui/`
are build outputs. Do not edit them directly. The loader only imports WebAssembly,
binds Rust exports to the existing interop names and starts the Rust application.
It contains no model, project, theme or dubbing implementation. The browser
regression scenarios, fixtures, assertions and PNG comparisons are maintained in
Rust under `tools/browser-checks/`. A Python Playwright transport performs browser
operations; neither npm nor a project-owned Node test runner is required. Small
DOM probes and calls to existing browser exports remain JavaScript expressions
inside the transport commands. Historical JavaScript fixtures under `tests/`
are independent comparison references, never an application fallback.
SVG, font and license files remain distribution assets.

## Compatibility and lifetime

Existing schema-version-1 project files, localStorage appearance and first-run
preferences, sessionStorage job recovery and custom theme identifiers remain
compatible. Project JSON never includes API keys. Provider keys live only in WASM
memory for the current tab; custom credentials are matched to their endpoint.
Cloud transmission still requires the existing confirmation.

Each event listener is owned and removed when dropped; repeated mounting does not
register duplicate listeners. Delegated actions survive list rerenders without
retaining a closure for every row. Async folder, project, planning and job responses
are checked against their current operation before changing the screen.

Material Colors 0.5.0 is pinned with the 2021 Material specification and standard
contrast. A reference fixture from the former Material Color Utilities 0.3.0
implementation checks 7,936 color roles across the 120 built-in palettes and eight
additional custom seeds, in light and dark modes.

## Build and validation

Install Rust 1.99.0, the `wasm32-unknown-unknown` target and exactly
`wasm-bindgen-cli 0.2.125`, then run:

```sh
scripts/build-rust-ui.sh
cargo fmt --manifest-path ui-rust/Cargo.toml -- --check
cargo clippy --locked --manifest-path ui-rust/Cargo.toml --target wasm32-unknown-unknown --release --lib -- -D warnings
cargo clippy --locked --manifest-path ui-rust/Cargo.toml --release --bins -- -D warnings
cargo test --locked --manifest-path ui-rust/Cargo.toml --test color_parity
```

A second build must leave `ui/` unchanged. CI enforces this. Browser artifacts are
committed so end users do not need a Rust compiler or Node.js to launch the app.

Install the app dependencies, Python Playwright and Chromium. Run:

```sh
python tests/browser/project_parity.py
python tests/browser/model_checks.py
python tests/browser/appearance_checks.py
python tests/browser/picker_checks.py
python tests/browser/workflow_checks.py
python tests/browser/setup_checks.py
python tests/browser/project_files.py
python tests/browser/mod_actions.py
python tests/browser/rust_checks.py
```

The last command builds and runs `tools/browser-checks/` with Cargo. Python
Playwright supplies its own browser driver; separate npm installation is unnecessary.
`AGV_CHROMIUM_EXECUTABLE` can select an existing Chromium for all runners. Each
script starts an isolated real FastAPI server on a free local port and terminates
it afterwards. API fixtures prevent access to real games, credentials or paid services.

Rollback comparisons unpack the pinned Git tag into a temporary directory, without
switching or resetting a worktree. They compare request bodies, restored project
files, 60 studio screenshots, 84 wizard/research screenshots, 240 palette modes and
12 custom-theme screenshots at 320, 375, 390, 768, 1280 and 1920 pixels. Studio, model and appearance comparisons allow at most 0.05% of pixels (capped at 128,
with a four-pixel floor for small components) to differ by no more than two
channel units out of 255. This bounds observed Chromium rounding at rounded
control corners. Navigation retains its four-pixel limit. Layout and substantive
color differences fail. Failed comparisons retain both PNG files as CI artifacts.
The migrated navigation and material-menu comparisons both enforce the strict
four-pixel, two-channel-unit limit; material-menu screenshot differences now fail
the run instead of being reported only as warnings.

Run `pytest` for Python. Set `AGV_RENPY_SDK` to run the real SDK dialogue-ID export
check. Browser fixture synthesis and provider responses validate integration and
compatibility; they do not establish real voice quality, provider availability or
subscription limits.

## Safe rollback

Create a separate checkout from the preserved tag; keep current work intact:

```sh
git clone --branch stable-before-rust-ui-722835d https://github.com/Deko-sudo/AnyGameVoice.git AnyGameVoice-stable
```

The release build packages the generated assets, checks the native Rust shell and
publishes platform bundles only after required checks finish successfully.

## Published release verification

Release [v0.1.1](https://github.com/Deko-sudo/AnyGameVoice/releases/tag/v0.1.1)
pins product commit `2506d1ef5d744d514940949560a9f9eb1a3a47e8`.
[Build 46341373669](https://github.com/Deko-sudo/AnyGameVoice/actions/runs/46341373669)
passed Python, Rust, browser comparisons, native-shell compilation and executable
startup checks for Windows x86_64, Linux x86_64 and macOS ARM64. All three binaries
and `SHA256SUMS` are public. Their GitHub digests match the checksum file.

The downloaded Linux executable was launched separately and its 14 embedded UI
resources were compared byte for byte with the checked-out Rust build.
The tag was not moved while correcting CI tools: recovery builds compare all
product paths with the tag, build the tagged sources and use current verification
scripts for process cleanup.
