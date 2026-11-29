# Roadmap

## v0.1.1 — Rust interface (in progress)

Version 0.1.1 will ship the full studio interface migration to Rust. Python continues to run the local server and dubbing pipeline. The browser build generates its HTML, CSS and WebAssembly bindings from the maintained sources.

- [x] Port dubbing controls, navigation, dialogue rows and character voice assignments.
- [x] Port game and folder selection, project loading, playback and automatic job recovery.
- [x] Port component setup, cancellation and progress recovery.
- [x] Port project file import, export and JSON editing.
- [x] Port manual task rendering, mod actions and the shared studio API client.
- [ ] Finish the model picker.
- [ ] Port appearance, custom palettes, screen layout and the remaining styles. Remove the transitional JavaScript loader and bridges.
- [ ] Verify existing project files, the 120 built-in palettes, custom themes and the dubbing workflow in the browser and Tauri. Compare with the stable version before merging into `main` and tagging `v0.1.1`.

The [UI migration contract](docs/rust-ui-contract.md) describes the interfaces and rollback checks.

## Completed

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
