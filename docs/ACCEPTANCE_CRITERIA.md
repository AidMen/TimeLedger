# TimeLedger Web Acceptance Criteria

Version: 0.2 draft | Automated Given/When/Then cases plus browser/manual matrix

## Core tracking

- **TRACK-001:** Given no active task, Start(A) at 09:00 opens exactly one active session; repeated Start(A) creates no duplicate.
- **TRACK-002:** Given A at 09:00, Switch(B) at 09:45 closes A and opens B at 09:45 atomically; on storage failure neither change is committed.
- **TRACK-003:** A 09:00–09:30, pause 09:30–10:00, resume until 10:15 yields 45 credited minutes.
- **TRACK-004:** A 09:00–09:30 and 10:00–10:45 produces one daily A row of 75 minutes with two source intervals.
- **TRACK-005:** A 23:50–00:20 local produces 10 minutes on day 1 and 20 on day 2, with source unchanged.
- **TRACK-006:** Across Europe/Berlin DST fall-back, elapsed duration uses instants, not repeated local-clock labels.
- **TRACK-007:** Backward wall-clock movement creates a reviewable anomaly, not a negative or silently inflated duration.

## Idle, lock, gaps and recovery

- **IDLE-001:** Given configured 5-minute threshold and last input 10:00, idle until 10:20 records the best available onset evidence; if API cannot supply 10:00 precisely, mark boundary uncertain rather than claiming exact onset.
- **IDLE-002:** Idle observations never mutate raw work intervals.
- **IDLE-003:** 20 minutes excluded idle overlapping 60 minutes raw work yields 40 minutes effective; raw remains 60.
- **IDLE-004:** Pending idle visibly shows review needed and follows the explicitly approved provisional-credit policy (not yet settled).
- **IDLE-005:** Overlapping excluded idle intervals are unioned, so shared seconds are subtracted once.
- **SYSTEM-001:** Lock observed at 11:00 stops confident accrual; unlock does not automatically restart.
- **SYSTEM-002:** After a 30-minute execution gap, show an uncertain case; never label it confirmed standby or automatically count the entire gap.
- **SYSTEM-003:** Returning user sees Resume previous task, requiring a click before new credit.
- **RECOVERY-001:** Abrupt tab/browser exit with A active prompts review at next launch; no unconfirmed tail is silently credited.
- **PERMISSION-001:** Denied/unsupported `IdleDetector` leaves manual tracking usable with clear warning.
- **PERMISSION-002:** If Permissions Policy blocks idle detection (e.g., Edge with uBlock Origin enabled), display actionable site-specific troubleshooting, not a generic failure.

## Bills, schedule and export

- **BILL-001:** Adjust 60-minute bill to 50 minutes, retaining the 60-minute raw interval and a -10-minute audit entry.
- **BILL-002:** Three A intervals on one day yield one row with three drill-down entries.
- **BILL-003:** Multiple adjustments reconcile with raw intervals and idle classifications.
- **SCHEDULE-001:** Monday 8 hours, Tuesday 6 hours, Wednesday–Sunday 0 produces a 14-hour weekly target regardless of actual time.
- **SUMMARY-001:** Weekly/monthly intersections for a month starting midweek do not double count.
- **EXPORT-001:** CSV matches effective bill projection, includes task ID/title, date, credited duration and review status, quotes fields correctly and mitigates spreadsheet formula injection.

## PWA and browser

- **WINDOW-001:** Closing PiP does not pause active tracking; reopen PiP via user gesture.
- **WINDOW-002:** Closing main browser window is not treated as a reliable background process; next launch invokes recovery.
- **WINDOW-003:** Explicit Stop closes the active interval and persists it; unexpected browser termination follows RECOVERY-001.
- **PWA-001:** Install manifest and offline assets work at `http://localhost` and valid HTTPS origins; `file://` is not an accepted deployment.
- **PWA-002:** IndexedDB data survives reload in same origin/profile; origin changes are not mistaken for data loss.
- **PWA-003:** Simultaneous tabs cannot create conflicting active sessions or overwrite newer records (currently not met).
- **BACKUP-001:** Directory selection and manual JSON backup work after permission grant; backup failure is visible.
- **BACKUP-002:** Automated backup attempts run only while app executes, with explicit status/retention and no claim of guaranteed unattended saving.
- **BACKUP-003:** Restore rejects malformed data and requires explicit replacement confirmation.
- **BROWSER-001:** Edge and Chrome tests cover idle permission, lock, PiP, offline, restart and backup. Firefox fallback remains usable without unsupported APIs.

## Negative and boundary cases

Zero duration, repeated clicks, concurrent tabs, quota exceeded/read-only storage, malformed/Unicode titles, archived tasks, CSV formula injection, leap day, timezone change, midnight+DST, 1/30-minute thresholds, empty summaries, denied/revoked permissions, browser background throttling, crash during write, duplicate import, and backup folder loss.

## Current verification status

Prototype automated checks: 2 model tests and 3 formatting tests passed; TypeScript and Vite build passed. **This is not acceptance sign-off.** Most scenarios above remain unimplemented or untested. Maintain a traceable pass/fail/blocked result for every requirement before production use.
