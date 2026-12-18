# TimeLedger Web Domain Model

Version: 0.2 draft | Event-based, local-first

## Entities

| Entity | Fields / intent |
|---|---|
| Task | `id` UUID, `title`, `archived`; future: created/archived timestamps and rename audit. |
| TrackingEvent | `id`, `kind`, `at` epoch milliseconds, optional `taskId`/`detail`; kinds include start, switch, pause, idle, locked, active, gap, classification. |
| TrackingSegment | `id`, `taskId`, `start`, `end`, `status` (`work`, `excluded`, `uncertain`), optional reason; represents closed accounted spans. |
| ActiveSession | `activeTaskId`, `activeSince`; exactly one active task or none. |
| Interruption | `id`, `start`, `end`, `reason`, `resolved`; pending review case for uncertain time. |
| WorkingSchedule | Seven weekday expected-minute values, Monday first, each integer 0–1440. |
| Ledger | Versioned aggregate of tasks, events, segments, interruptions, active state, schedule and `updatedAt`; currently version 1 in IndexedDB. |
| Backup | Versioned JSON snapshot of the ledger, exported manually or to a selected directory. |

### Required future entities from the original specification

- **IdleObservation:** observed idle interval, detection time, source, confidence. Must be independent of raw tracking intervals.
- **IdleDecision:** append-only credited/excluded/pending classification with timestamp and audit metadata.
- **BillAdjustment:** add/replace/merge/split/relabel with source reference, reason, author/time and supersession chain; raw sessions remain immutable.
- **RecoveryCase:** last trustworthy boundary, restart observation, user choice and resolution.
- **ApplicationSettings:** configurable idle threshold (1–30 minutes, default 5), timezone/display preferences, backup policy.

## Invariants (target)

1. At most one active session; repeated Start of the same task is idempotent.
2. Switching closes the old and opens the new at one logical boundary, with no overlap or lost milliseconds.
3. Completed segment duration is nonnegative; UTC instants are authoritative for elapsed time; handle clock changes explicitly.
4. Preserve original observations and decisions; later classification changes effective totals, not historical raw evidence.
5. Pending time must be clearly identified and must never be silently finalized. **Accounting policy for provisional pending credit remains open**: original v0.1 included it provisionally; prototype excludes it.
6. Excluded overlaps are subtracted once, using interval union/intersection, never by naïve sum of overlapping observations.
7. Partition durations at local midnight and DST boundaries without altering source spans; aggregate exact milliseconds before display flooring.
8. All adjustments and classifications must be auditable and reproducible.
9. Persist transitions atomically and prevent concurrent tabs from overwriting each other; **not yet guaranteed by prototype**.
10. Unexpected termination and gaps cannot be assumed to be Windows standby. User reviews uncertain tails before credit.

## Current prototype transitions

- `startTask(taskId, t)`: close current segment as work if needed, activate task, append start/switch event.
- `pause(t)`: close active segment, clear active task, append pause event.
- `interrupt(t, reason)`: close active segment as uncertain, append interruption and idle/locked/gap event, clear active task.
- `classify(interruptionId, include)`: mark matching uncertain segment as work or excluded, mark interruption resolved, append classification event.
- `dayTotal(date)`: intersect work segments and live session with local calendar day, aggregate per task.

**Gap:** This simple representation does not yet retain an independent raw work interval when interruption classification changes segment status. It also does not represent exact last-input idle onset or a complete audit projection. These are required redesign items, not accepted changes to the specification.

## Example

Task A runs 09:00–10:00. Idle is observed for 09:40–10:00. The desired model preserves the 60-minute raw task interval and a separate 20-minute idle observation. If excluded, effective time is 40 minutes; if pending, show an explicit review flag and the agreed provisional total. The current prototype cannot yet represent this example faithfully.
