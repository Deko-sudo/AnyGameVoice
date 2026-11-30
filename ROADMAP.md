# Roadmap

## [v0.1.1 — Rust interface](https://github.com/Deko-sudo/AnyGameVoice/releases/tag/v0.1.1)

Version 0.1.1 ships the full studio interface migration to Rust. Python continues to run the local server and dubbing pipeline. The browser build generates its HTML, CSS and WebAssembly bindings from the maintained sources.

- [x] Port dubbing controls, navigation, dialogue rows and character voice assignments.
- [x] Port game and folder selection, project loading, playback and automatic job recovery.
- [x] Port component setup, cancellation and progress recovery.
- [x] Port project file import, export and JSON editing.
- [x] Port manual task rendering, mod actions and the shared studio API client.
- [x] Port the model picker, provider wizard, research reports and actor references.
- [x] Port appearance and custom colors; generate screen markup, styles and browser bindings from Rust. Remove the former application scripts.
- [x] Verify project compatibility, 120 palettes, custom themes and browser workflows against the rollback version; compile the Tauri shell.
- [x] Validate packaged resources, finish cross-platform builds, merge into `main` and publish `v0.1.1`.

The [UI migration contract](docs/rust-ui-contract.md) describes the interfaces and rollback checks.

## Completed

- [x] [v0.1.1 release — Rust studio, 120 palettes and compatible projects](https://github.com/Deko-sudo/AnyGameVoice/releases/tag/v0.1.1)

- [x] Project initialization
- [x] Repository setup
- [x] Phase 1 — Core engine (scan, Ren'Py extract, Piper, replacer)
- [x] Phase 2 — Local web UI (FastAPI + offline SPA)
- [x] Phase 3 — Hardware auto-detect + local config/privacy controls
- [x] Phase 4 — Voice freedom (piper/xtts/bark/silero registry)
- [x] Phase 5 — AI providers (openai/anthropic/groq/mistral/deepseek/ollama)
- [x] Phase 6 — Built-in AI agent + web search
- [x] Phase 7 — Priority task queue
- [x] Phase 8 — RPG Maker / Godot extractors, Unity/Unreal inventory
- [x] Phase 9 — Subtitles (SRT/VTT) + batch `mod` pipeline
- [x] Phase 10 — Docs + distribution scripts
- [x] Unity unpacking (carve WAV/Ogg/FSB5, optional UnityPy decode)
- [x] Unreal unpacking (pak inspect, UnrealPak CLI, .ubulk carve)
- [x] Emotions (`[tag]` -> piper prosody / bark markers)
- [x] Translation (provider router, `translate` CLI, `mod --translate-to`)
- [x] Tauri desktop shell scaffold + `/api/mod` background jobs
- [x] Native single-file bundle (PyInstaller, Tauri sidecar wiring)
- [x] [v0.1.0 release](https://github.com/Deko-sudo/AnyGameVoice/releases/tag/v0.1.0)

## Next

- [ ] Unity AssetBundle / Unreal .pak *text* extraction (needs unpackers)
- [ ] Lip-sync timing export
- [ ] Auto-updater + signed releases
