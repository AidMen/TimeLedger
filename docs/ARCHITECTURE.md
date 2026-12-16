# Architecture v0.1

## Proposed repository
```
TimeLedger/
  docs/ (specification, decisions, domain, acceptance criteria)
  src/ (vanilla TypeScript UI, views, components, styles, IPC client)
  src-tauri/
    src/ (Tauri commands, app setup, windows, tray, platform adapters)
    crates/domain/ (pure Rust state machine and projections)
    crates/storage/ (SQLite repository, migrations)
    crates/platform/ (Windows idle/lock/suspend adapter)
  tests/ (frontend and contract tests)
  .github/workflows/ (Windows CI and packaging)
```

## Components
- UI: main window and floating window use a typed IPC contract, no business totals calculated in TypeScript.
- Domain: pure Rust use cases with injected Clock, repository and event interfaces.
- Storage: SQLx + SQLite with WAL mode, transactions and migrations; stored in per-user app-data directory.
- Platform: Windows session lock/unlock, power suspend/resume and idle-time API behind traits. Missing event detection is reconciled after wake; never claim OS event delivery is guaranteed.
- Runtime: system tray controls and background process; window close intercepts hide, explicit Quit flushes and terminates.
- CSV: generated from the same effective projection as UI.

## Quality gates
- cargo fmt --check, cargo clippy, cargo test
- TypeScript typecheck, Vitest unit/component tests
- SQL migration and transactional concurrency tests
- Windows integration tests for tray, window, lock/suspend and non-admin install
- CI produces source ZIP; Windows build produces unsigned artifacts, with security-policy limitations documented.

## Security and deployment
- No network needed for core features; avoid unnecessary Tauri permissions.
- Use user-writable paths and per-user installation where supported.
- Portable package must document WebView2/runtime prerequisites and corporate execution restrictions.
- AppLocker/WDAC/Defender policies can block binaries even without elevation; test with real target account.
