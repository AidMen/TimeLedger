# TimeLedger Web v0.2 prototype

A local-first PWA migration prototype. This package deliberately excludes `src-tauri/`. **Copy your existing `docs/` directory into this project unchanged before replacing your repository.** Those documents were supplied in conversation but not available as local files when this package was assembled. Reconcile architecture-specific documentation before treating it as current.

## Run on Windows

```powershell
npm.cmd install
npm.cmd test
npm.cmd run build
npm.cmd run dev
```

Open http://localhost:1420. For a production build: `npm.cmd run preview` then open http://localhost:4173. The preview server is for local testing, not a hardened network server. Keep the browser origin consistent because IndexedDB is origin-specific.

## What works in this prototype

- Tasks, start/switch/pause, daily summary, weekday schedule, CSV export.
- IndexedDB storage; event and segment records; uncertain-period classification.
- Idle Detection API (Edge/Chrome with user permission), Document Picture-in-Picture floating timer.
- PWA manifest, offline service worker, JSON export/import, File System Access folder backup (once per day while the app is open and permission remains available).

## Known limitations, important

- **Do not rely on this prototype for production timekeeping.** Closing the browser, tab suspension, clock changes, and Windows standby are not reliably distinguished. A detected gap is uncertain and requires classification. Restarted tracking is intentionally not auto-resumed.
- The idle API cannot recover exact historic lock/idle onset times. The first observed state change is used.
- Backups are not guaranteed unattended: directory permission may expire, and the folder handle is not persisted across restarts. Select it each session. Each day’s backup filename is overwritten by subsequent saves that day.
- The current prototype has no multi-tab coordination; use only one TimeLedger tab at a time.
- Backup import validation is structural, not a full security audit. Import only trusted files.
- No Tauri/SQLite data migration, weekly/monthly reporting, manual bill editing, audit UI, task archiving, or cross-browser fallback idle detection yet.
- Firefox lacks IdleDetector and Document Picture-in-Picture support; manual tracking may still work.
- Local network file URLs (`file://`) are not suitable PWA origins. Use `localhost` HTTP or HTTPS.

## uBlock Origin

In Edge, uBlock Origin may block `idle-detection` Permissions Policy. A site-specific exception can resolve it; do not disable privacy protection globally.
