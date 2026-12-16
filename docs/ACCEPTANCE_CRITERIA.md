# Acceptance Criteria and Test Matrix v0.1
Each scenario is intended to be executable using injected clock, fake repository or Windows integration harness.

## Core scenarios
- TRACK-001 Given no active interval, when Start(A) at 09:00, then exactly one open interval for A exists; duplicate Start is rejected or idempotent.
- TRACK-002 Given A active since 09:00, when Switch(B) at 09:45, then A ends 09:45 and B starts 09:45 in one transaction. On injected DB failure, neither change commits and UI reports failure.
- TRACK-003 Given A active at 09:00, when Pause at 09:30 and Resume at 10:00, then credited duration at 10:15 is 45 minutes.
- TRACK-004 Given A tracked 09:00-09:30 and 10:00-10:45, then daily A bill shows 75 minutes with two drill-down intervals.
- TRACK-005 Given an interval 23:50-00:20 local, then previous day gets 10 minutes and next day 20, with unchanged raw interval.
- TRACK-006 Given local clock DST fall-back repeats 02:00, then UTC duration is used and no hour is lost or duplicated.
- TRACK-007 Given wall clock moves backward while active, then anomalous transition is flagged and credited time does not silently become negative.
- IDLE-001 Given last input 10:00 and threshold 5m, when input resumes 10:20, then idle observation is 10:00-10:20 (not 10:05-10:20).
- IDLE-002 Given idle observed during A, then A raw interval remains unchanged.
- IDLE-003 Given 20m idle inside a 60m task interval, when classified excluded, then effective credited total is 40m and raw remains 60m.
- IDLE-004 Given the same idle pending, then provisional credited is 60m and bill is flagged Review needed.
- IDLE-005 Given overlapping idle observations, when excluded, then overlapping seconds are subtracted only once.
- SYSTEM-001 Given A active, when lock event occurs at 11:00, then A closes at 11:00 and unlock does not automatically restart it.
- SYSTEM-002 Given A active before standby, when resume occurs after sleep, then sleep time is excluded; missing suspend event triggers review/reconciliation rather than automatic credit.
- SYSTEM-003 Given last task A, when unlock/resume, then user is offered Resume A and no time accrues until accepted.
- RECOVERY-001 Given abrupt exit with open A, when app restarts, then uncertain time is not silently credited and user can confirm or adjust recovery boundary.
- BILL-001 Given a 60m raw interval, when user adjusts bill to 50m, then original 60m is retained and adjustment history explains -10m.
- BILL-002 Given three A intervals on one day, then one A bill row appears with three interval details.
- BILL-003 Given multiple bill edits, then totals reconcile with raw intervals, idle exclusions and active adjustments.
- SCHEDULE-001 Given Mon 8h, Tue 6h, Wed-Sun 0h, then weekly target is 14h regardless of recorded time.
- SUMMARY-001 Given a month starts midweek, then weekly and monthly period intersections produce correct totals without double counting.
- EXPORT-001 Given an effective daily bill, when CSV exported, then task IDs/titles, date, credited duration and review status agree with the displayed projection; CSV is properly escaped.
- WINDOW-001 Given A active, when floating window closed, then A remains active and tray can restore it.
- WINDOW-002 Given main window closed, then app remains in tray and tracking continues.
- WINDOW-003 Given explicit Quit at 17:00, then active interval ends at 17:00 and app exits.
- PLATFORM-001 Given a Windows standard user, then install (per-user), launch, track, export and uninstall require no UAC elevation, subject to organization policy.

## Additional negative and boundary tests
- Zero-duration intervals, repeated clicks, app restart, simultaneous IPC calls, DB disk-full/read-only, malformed titles, archived tasks, CSV formula injection handling, leap day, timezone change, midnight + DST, threshold min/max, empty summaries, Unicode titles, power-event race conditions.
- Test exact stored milliseconds and whole-minute presentation separately; no interval-level rounding.

## Test pyramid
- Rust domain unit/property tests: state machine, interval union/subtraction, calendar slicing, summary reconciliation.
- Storage integration: migrations, atomicity, restart recovery, SQLite constraint enforcement.
- Frontend Vitest: rendering, accessible actions, IPC failures, review states.
- Windows manual/automated acceptance: lock/unlock, suspend/resume, tray, always-on-top, standard-user installation, portable run, policy constraints.
