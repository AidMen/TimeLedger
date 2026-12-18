# TimeLedger Web Architecture

Version: 0.2 draft | Target: Chromium-based PWA, localhost-first

## Repository layout

```text
TimeLedger/
  docs/                 Product and test baseline
  src/main.ts           Current DOM-based UI and browser integration
  src/model.ts          Tracking events, segments, daily projection
  src/storage.ts        IndexedDB adapter
  src/backup.ts         File System Access / JSON download
  src/format.ts         Duration formatting
  src/*.test.ts         Vitest unit tests
  public/               PWA manifest, service worker, icon
  index.html
  package.json
  vite.config.ts
```

No `src-tauri/`, Rust, SQLite, native installer, or tray component is required for the PWA.

## Runtime and boundaries

- **UI:** vanilla TypeScript/CSS (current prototype); task entry, timer, summaries, review actions, permissions and backup controls.
- **Domain:** event-based transitions and projections. Events capture start/switch/pause/idle/lock/gap/classification. Completed segments hold exact millisecond boundaries and credited/excluded/uncertain status.
- **Storage:** IndexedDB scoped to browser profile and origin. No network synchronization. A future repository layer must guarantee atomic read-modify-write and single-writer ownership across tabs.
- **Idle adapter:** `IdleDetector` with user-initiated permission request, secure context and Permissions Policy check. Browser observation is not a timestamp-perfect OS event stream.
- **Floating UI:** Document Picture-in-Picture, opened from user action; main page remains authoritative. Closing PiP must not terminate a session.
- **Recovery:** browser reload, crash, timer suspension, clock anomaly and lock are distinct observations where possible; ambiguous intervals require user classification.
- **Backups:** user-selected directory via File System Access; manual JSON download/import fallback. Current prototype keeps the handle in memory only, attempts one daily save while open, and may silently fail if permission expires. This must be hardened before production.
- **Offline:** Vite-built static assets plus service worker. IndexedDB is separate from Cache Storage; service-worker caching is not a backup.

## Security and deployment

- Use `http://localhost` for development/local preview, or HTTPS for non-local origins. `file://` and ordinary LAN HTTP are unsuitable for the required APIs.
- A lightweight local server serves files only; it does not provide Windows background monitoring. Production static files can be built with `npm.cmd run build` and previewed locally.
- Keep the origin (scheme, host, port) stable; changing it changes the IndexedDB storage namespace.
- Request idle and backup-directory permissions from explicit user gestures; show denied/unsupported states and remediation. In Edge, uBlock Origin may block idle detection per site.
- Backups may contain task titles and work patterns; store them in a user-controlled location, not a publicly served directory.
- Do not run multiple active TimeLedger tabs until cross-tab coordination is implemented. No telemetry by default.

## Reliability constraints

- Browser timers can throttle, stop or be suspended; timer gaps are **not** proof of standby or exact sleep duration.
- A browser tab/PWA window may be closed or discarded without a reliable final callback. Do not claim always-on background execution.
- `IdleDetector` may be unsupported, denied, blocked by policy/extension, or unavailable in Firefox.
- Current prototype uses an in-memory ledger followed by IndexedDB saves and has no cross-tab locking, event migration system, or full append-only audit projections.
- The initial prototype's idle handling and gap recovery do not yet satisfy all v0.1 accounting invariants; see acceptance criteria.

## Quality gates

1. `npm.cmd test` for deterministic domain tests.
2. `npm.cmd run build` for TypeScript and Vite compilation.
3. Browser tests in Edge and Chrome: permissions, PiP, offline reload, IndexedDB restart, backups, CSV, clock/DST and recovery.
4. Manual Windows lock/unlock and suspend/resume tests with recorded timestamps and expected reconciliation.
5. Inspect actual UI and accessibility; verify all browser controls and negative states.

## Implementation status

**Prototype only:** tasks, start/switch/pause, daily summary, weekday schedule, CSV, basic IndexedDB, PiP, idle permission, JSON import/export, folder backup, basic review UI, PWA shell.

**Not yet production complete:** full bill editing/audit, exact idle-onset accounting, 5-minute configurable threshold, weekly/monthly summaries, archival UI, optional switch note, robust recovery, multi-tab coordination, backup retention/error UX, exhaustive browser tests.
