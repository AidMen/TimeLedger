# TimeLedger v0.1 - implementation milestone 1

This is an **early source implementation**, not a production-ready time tracker. The specification baseline is in `docs/`.

## Implemented in source
- Tauri 2 main window and always-on-top floating timer window; system tray menu.
- Simple task creation, start/switch/pause with SQLite transactions and single-open-interval database constraint.
- Daily aggregation by task, configurable weekday expected minutes, CSV export.
- Unit tests for time overlap/exclusions, SQLite one-active invariant, daily aggregation and CSV escaping; frontend formatting tests.

## Not yet implemented (do not rely on it for real timekeeping)
- Lock/suspend event handling, robust clock-change detection and recovery confirmation.
- Idle observation/classification, manual bill editing and audit log.
- Weekly/monthly summaries, switch descriptions, task archive, interval drill-down.
- Full frontend component tests, automated Windows OS-event tests, packaging validation.
- Portable distribution, automatic multiwindow synchronization, signed installer.

## Requirements
Windows 10/11, WebView2, Node.js 20+, Rust stable/MSVC toolchain, Visual Studio C++ Build Tools, Windows SDK. Run from a standard user account; development toolchain installation may be controlled by IT.

## Development
```sh
npm install
npm test
npm run build
cd src-tauri && cargo test && cd ..
npm run tauri dev
```

## Windows installer (after validating app)
```sh
npm run tauri build
```
NSIS current-user mode is configured. Corporate AppLocker/WDAC restrictions may still prevent execution. Build on Windows; an installer is **not** included in this source ZIP.

## Test status
This project was authored in a Linux container without the Rust toolchain or Windows desktop runtime. Rust compilation, Windows startup, tray and installer behavior have **not been verified**. Do not treat the test code as proof of a passing build until run in CI.
