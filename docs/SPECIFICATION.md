# TimeLedger Product Specification
Version: 0.1.0 | Status: Baseline approved, implementation pending

## Purpose
Offline, local-first personal desktop work timer that produces editable daily bills and daily, weekly and monthly summaries.

## Scope
- Tauri 2, vanilla TypeScript/CSS frontend, Rust domain backend, SQLite storage.
- Windows first; architecture portable to macOS and Linux.
- English UI, no cloud account, network, service, or administrator privileges required for core use.
- Independent tasks identified by ID and editable title. No project hierarchy in v0.1.
- Single active task; start, pause, resume, switch, optional switch note.
- Main window for tasks, settings, daily bills, summaries, history, CSV export.
- Floating movable always-on-top timer with elapsed time, task title, switch, pause, compact, hide, open main window.
- Closing either window hides it; process and active tracking remain available in system tray. Explicit Quit stops tracking and exits.
- Weekly working schedule: expected minutes for each weekday, including zero for days off. Expected hours are comparison-only, never auto-stop.
- Daily bill aggregates by task/day; original intervals remain inspectable. Manual adjustments are auditable and never mutate source observations.
- Daily view: actual/credited/target/difference, task aggregates and interval history. Weekly: daily breakdown and task distribution. Monthly: weekly breakdown and task distribution. CSV exports effective bill values.
- Idle detection threshold defaults to 5 minutes, configurable from 1 to 30 minutes. Inactivity is measured from last user input. Idle periods are observations, not automatic deductions; pending review remains provisionally credited and visibly flagged.
- Windows lock and suspend stop accumulation; unlock/resume offers to resume, never auto-resumes. Unexpected exit triggers explicit recovery confirmation.
- Exact elapsed time stored at subsecond timestamp precision; summary aggregation precedes whole-minute display conversion.

## Functional requirements
- TASK-001: Create, rename, archive and select simple tasks. Archiving must not delete history.
- TRACK-001: Start one active interval; prevent a second active interval.
- TRACK-002: Switching task atomically ends current interval and starts next; optional description is stored with the switch/interval.
- TRACK-003: Pause closes interval; resume starts a new interval on same task.
- TRACK-004: Repeated task sessions aggregate in daily bill without losing chronological records.
- TRACK-005: Split intervals at local calendar-day boundaries for daily reporting; preserve original interval.
- TRACK-006: Duration calculations must account for DST transitions using instants, not naive local-clock subtraction.
- TRACK-007: Detect/reconcile clock anomalies and avoid silently miscrediting time.
- IDLE-001: Detect idle at configured threshold, record interval beginning at last interaction.
- IDLE-002: Store idle observations separately from work intervals.
- IDLE-003: Classify idle as credited, excluded, or pending; retain observation and decision history.
- IDLE-004: Pending idle remains provisionally credited and visibly requires review.
- SYSTEM-001: On lock, stop active accumulation at event boundary; no silent restart.
- SYSTEM-002: On suspend/resume, exclude sleep; reconcile missed notifications conservatively.
- SYSTEM-003: On unlock/resume, offer to resume previous task.
- RECOVERY-001: On unexpected termination, require explicit user decision on uncertain tail before crediting it.
- BILL-001: Allow add, adjust, merge, split, rename bill positions without overwriting raw sessions; preserve change history.
- BILL-002: Display one aggregated bill position per task/day with drill-down.
- BILL-003: Effective totals reconcile to source sessions, idle classifications and manual adjustments.
- SCHEDULE-001: Configure expected working minutes for each weekday; compute planned-vs-actual deltas.
- SUMMARY-001: Daily, weekly and monthly aggregates use consistent effective time calculations.
- EXPORT-001: Export selected daily/weekly/monthly effective summary to CSV with unambiguous columns and units.
- WINDOW-001: Hiding floating timer leaves active tracking running.
- WINDOW-002: Closing main window leaves app running in tray.
- WINDOW-003: Explicit Quit ends active tracking, flushes state and exits.
- PLATFORM-001: Standard-user installation and operation without elevation; provide per-user and portable packaging if platform policies permit.

## Nonfunctional requirements
- All core functions work fully offline.
- SQLite transactions protect every state transition; failures are surfaced and do not produce false success UI.
- User data is stored in per-user writable paths; migrations are versioned and tested.
- No telemetry by default; exports occur only on user action.
- Accessibility: keyboard access, readable contrast, labeled controls, focus visibility.
- No automatic time rounding per interval; aggregate raw duration before formatting minutes.
- Clock/timezone changes, shutdown and lock/suspend event delivery must be tested on Windows hardware/VM.

## Deferred
Project/customer hierarchy, break category, Excel/PDF export, sync, auto-updates, multiuser support.

## Remaining design-level choices (not blockers to specification)
- Week start: Monday and ISO week numbering assumed.
- Minute display: floor total seconds to whole minutes, with seconds visible on running stopwatch; pending UX validation.
- Timezone: OS local timezone at report time; store UTC instants and timezone context to support reproducibility.
- Idle overlap classification for sessions spanning midnight: allocate by local day.
