# Domain Model v0.1

## Entities
- Task: task_id (UUID), title, archived_at?, created_at.
- TrackingInterval: interval_id, task_id, started_at_utc, ended_at_utc?, start/end monotonic observations where available, start/end reason, note?, origin, created_at. Only one active interval across DB.
- IdleObservation: idle_id, started_at_utc, ended_at_utc, detected_at_utc, source, confidence/status. Observations can overlap work intervals; they are not deductions themselves.
- IdleDecision: decision_id, idle_id, classification (pending/credited/excluded), decided_at, audit metadata. Decisions are append-only.
- BillAdjustment: adjustment_id, local_date, task_id?, type (add/replace/merge/split/relabel), delta_duration_ms or explicit allocation, reason?, created_at, supersedes_id?. Keep append-only audit history.
- WorkingSchedule: weekday (1=Monday..7=Sunday), expected_minutes (>=0), effective_from date; optional future versions support history.
- RecoveryCase: case_id, interrupted_interval_id, last_confirmed_at_utc, observed_restart_at_utc, status, user_decision.
- ApplicationSettings: idle_threshold_minutes (1..30, default 5), timezone/display preferences, window preferences.

## Invariants
1. At most one open TrackingInterval; enforce via SQLite partial unique index or singleton active-session record, plus transactional commands.
2. End must be >= start, and completed intervals of active task tracking must not overlap.
3. Switching closes and opens in one transaction, at the same logical boundary.
4. Idle observations never alter raw tracking intervals.
5. Pending idle is provisionally credited but flagged; excluded idle subtracts only overlapping credited time once.
6. Bill adjustments do not rewrite raw sessions; current effective bill is a deterministic projection.
7. Daily portions partition each interval exactly at local-midnight boundaries, preserving total elapsed duration.
8. Time is represented as UTC instants and durations; use monotonic clock while process is alive and reconcile clock discontinuities.
9. No recovery interval beyond last trustworthy boundary is credited without explicit decision.
10. Every command is idempotent or protected against double submission.

## Calculation outline
Base credited time = sum of tracked interval intersections with reporting period.
Subtract union of classified-excluded idle intersections with tracked time, avoiding double subtraction.
Pending idle remains in provisional credited total and contributes review flags.
Apply auditable bill adjustments according to defined allocation semantics.
Aggregate by local date and task before converting to display minutes. Keep exact milliseconds in DB and exports when necessary for reconciliation.

## Boundaries
Rust domain services own state transitions, clock abstraction, idle classification, calendar partitioning, projections and CSV data model. UI owns rendering and input only. Tauri adapter owns OS window/tray and platform events. SQLite repository owns persistence.
