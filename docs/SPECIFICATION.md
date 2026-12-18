# TimeLedger Web Product Specification

Version: 0.2 draft | Baseline: original v0.1 functional requirements, amended by user PWA decisions | Status: prototype, not production approved

## Purpose

A local-first personal work timer with editable daily bills, daily/weekly/monthly summaries and a compact floating timer. Data remains under user control, without a cloud account or custom native executable.

## Platform and deployment

- Browser-based installable PWA, TypeScript/CSS frontend, IndexedDB persistence, offline service worker.
- Primary browsers: Microsoft Edge and Google Chrome on Windows. Firefox may support manual tracking only, with feature-dependent fallback.
- Serve via `http://localhost` or HTTPS; do not open from `file://192.168.37.10/PATH`. The local server may serve files stored in the user's rsync/network folder.
- No admin rights, signed EXE, Tauri process, Rust, SQLite, tray, or Windows native integration required for ordinary browser use.
- Origin/profile-specific local storage; user-selected directory JSON backup via File System Access API, plus manual JSON export/import. Automatic backup is best effort, not guaranteed if page is closed or permissions lapse.
- English UI, no telemetry or cloud sync by default.

## Functional requirements

### Tasks and tracking

- **TASK-001:** Create, rename, archive and select independent tasks; archiving retains history.
- **TRACK-001:** At most one active task/interval; duplicate Start is idempotent or rejected.
- **TRACK-002:** Atomic switch closes A and starts B at the same timestamp; optional switch description is recorded.
- **TRACK-003:** Pause closes a segment; Resume starts a new segment for the selected task.
- **TRACK-004:** Multiple sessions aggregate by task/day with chronological drill-down.
- **TRACK-005:** Split reporting at local midnight without modifying raw intervals.
- **TRACK-006:** Compute durations from instants across DST changes.
- **TRACK-007:** Detect clock anomalies and reconcile rather than silently miscredit.

### Idle, lock and interruptions

- **IDLE-001:** With permission, observe system idle using `IdleDetector`. Target threshold: default 5 minutes, configurable 1–30. Observation start should reflect last interaction where accurately knowable; otherwise record detection time and uncertainty explicitly.
- **IDLE-002:** Store idle observations separately from immutable raw work intervals.
- **IDLE-003:** Classify idle as credited, excluded or pending, with append-only decision history.
- **IDLE-004:** Flag pending review. Original v0.1 specified provisional credit; this remains an explicit unresolved policy difference from the prototype's exclusion-until-reviewed behavior.
- **SYSTEM-001:** On observed screen lock, stop confident accrual and create a reviewable interruption. Do not auto-resume on unlock.
- **SYSTEM-002:** On execution gap, mark uncertain time for user classification. Do not infer exact Windows standby entry/exit or automatically credit sleep.
- **SYSTEM-003:** On return, offer Resume previous task; require user action.
- **RECOVERY-001:** On browser reload/crash, require confirmation for uncertain tail; no silent credit beyond trustworthy boundary.

### Bills and summaries

- **BILL-001:** Add/adjust/merge/split/relabel bill entries without changing raw observations; retain audit history.
- **BILL-002:** One aggregate row per task/day, with interval detail.
- **BILL-003:** Effective totals reconcile raw work, excluded idle and adjustments.
- **SCHEDULE-001:** Expected minutes for each weekday (including zero); comparison only, never automatic stopping.
- **SUMMARY-001:** Consistent daily, ISO-weekly and monthly projections, including intersections across calendar boundaries.
- **EXPORT-001:** Export daily/weekly/monthly effective summaries as escaped CSV with task IDs, dates, durations, units and review status.

### Windows and browser UX

- **WINDOW-001:** User-triggered Document Picture-in-Picture timer shows title, elapsed time and feasible controls (switch, pause, compact/hide, return to main); closing it does not stop tracking. Provide an in-page fallback.
- **WINDOW-002:** Browser/PWA window closure is **not equivalent to hiding a Tauri window**. No promise of persistent tracking or system tray; on restart reconcile missing execution.
- **WINDOW-003:** Explicit Stop/Quit-like action should close active time and save, but browser closure cannot be guaranteed to run cleanup.
- **PLATFORM-001:** Use a standard Windows account without UAC elevation; handle browser permission/policy restrictions visibly.
- **BACKUP-001:** Allow selecting a directory, creating JSON backups, manual download, and validated restore with explicit overwrite confirmation.
- **PWA-001:** Installable manifest and offline-capable static assets under a secure context; show feature capability/permission states.

## Nonfunctional requirements

- Exact milliseconds in storage and calculations; aggregate before flooring displayed minutes. Stopwatch shows seconds.
- Keyboard access, labeled controls, focus visibility and readable contrast.
- Versioned IndexedDB schema and migrations; atomic operations and multi-tab ownership before production.
- No false claim that execution gaps prove sleep, that a PWA runs continuously when closed, or that folder backups are fully unattended.
- Backups must have clear success/failure feedback, retention policy and privacy considerations.
- Tests must cover lock/unlock, idle permission denied/blocked (including uBlock Origin), browser suspension, reload, DST, timezone, offline operation, PiP, backup and restore.

## Implementation status at v0.2 prototype

**Implemented in source, subject to browser acceptance:** basic tasks/start/switch/pause; daily totals; weekday schedule; CSV; IndexedDB; event and segment records; uncertain-period classification; IdleDetector permission/start; PiP; manifest/service worker; JSON export/import; directory backup attempts.

**Not implemented or incomplete:** rename/archive, optional switch notes, raw interval drill-down, full immutable idle observation and audit model, configurable threshold, robust recovery/clock reconciliation, weekly/monthly summaries, bill adjustments, comprehensive CSV fields, multi-tab coordination, resilient backups and full floating controls.

## Deferred or unresolved

Project/customer hierarchy, break categories, Excel/PDF export, cloud sync, multiuser and auto-update management remain deferred. Confirm pending-idle provisional-credit semantics, timezone policy, backup retention and cross-tab strategy before production acceptance.
