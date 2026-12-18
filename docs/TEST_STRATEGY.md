# TimeLedger Web Test Strategy

Version: 0.2 draft | Specification-first, deterministic domain tests, real browser acceptance

## Workflow

1. Link every requirement ID in `SPECIFICATION.md` to at least one Given/When/Then case in `ACCEPTANCE_CRITERIA.md`.
2. Write failing Vitest tests with injected wall-clock and monotonic clock observations and a fake persistence adapter.
3. Implement domain transitions/projections independently from DOM and browser APIs.
4. Add IndexedDB integration tests for schema migration, atomic writes, quota errors, recovery and multi-tab contention.
5. Add browser UI tests for keyboard operation, errors, permissions, PiP and backups.
6. Execute Windows Edge/Chrome manual hardware tests for lock/unlock, idle, standby/resume, background suspension and restart.
7. Record exact browser version, OS, permission state, timestamped events, observed results and known limitations.

## Priorities

- **P0:** single-active invariant, atomic switch, pause/resume, immutable observations, gap/recovery classification, storage integrity, daily reconciliation, no silent time credit.
- **P1:** configurable idle threshold, review UI, weekly/monthly views, bill adjustments/audit, CSV, backup/restore, PiP controls, working schedule.
- **P2:** install/offline hardening, accessibility, cross-browser fallbacks, backup retention and UX refinements.

## Automated test suites

- **Domain:** state machine, duplicate events, event ordering, interval union/subtraction, midnight slicing, DST and timezone changes, exact milliseconds versus whole-minute presentation.
- **Storage:** IndexedDB migrations, transaction rollback, quota exceeded, corruption, concurrent tab updates, restart recovery, backup snapshot consistency.
- **Browser adapters:** mock `IdleDetector` granted/denied/unsupported/policy blocked; lock/idle/active changes; Document Picture-in-Picture available/unavailable/closed.
- **UI:** task CRUD, switching, pause/resume, review classification, accessible labels and focus, schedule validation, CSV export, backup feedback and restore confirmation.
- **PWA:** service worker install/update/offline navigation; stable localhost origin; storage not silently shared across ports or browser profiles.

## Manual Windows test matrix

| Test | Steps | Expected |
|---|---|---|
| Edge permission | Disable uBlock Origin for TimeLedger origin, click Enable idle detection | Prompt and granted state when browser allows; clear failure otherwise |
| Extension interference | Enable uBlock Origin for origin | Policy/permission block is explained; manual tracking still available |
| Chrome permission | Click permission button on localhost | Granted or explicit denied state; no silent failure |
| Lock/unlock | Track A, lock Windows, unlock | Observed lock leads to review; no automatic resumption |
| Standby/resume | Track A, suspend Windows, wake | Execution gap reviewed; never claim exact standby period |
| Browser termination | Kill Edge while tracking, reopen | Recovery case; no unconfirmed tail silently credited |
| PiP | Open, pause, close, reopen floating timer | State synchronized and closing PiP alone does not stop tracking |
| Backup | Select directory, save, revoke permission, retry | Save works when granted; revocation is visible and recoverable |
| Offline | Load once, disconnect network, reload localhost-served build | Static assets and existing IndexedDB work as designed; local server must still be reachable unless PWA cached |

## Test fixtures

- Fixed UTC/monotonic pairs, including clock rollback/forward jump.
- Europe/Berlin DST spring and fall; second timezone; local midnight and leap day.
- Overlapping idle observations, 5-minute threshold boundary, 1/30-minute limits.
- Storage failure mid-switch, two tabs starting different tasks, abrupt shutdown, malformed backup, Unicode and formula-like CSV titles.

## Commands and evidence

```powershell
npm.cmd install
npm.cmd test
npm.cmd run build
npm.cmd run dev
```

Run manual browser tests at `http://localhost:1420` (or configured stable port). `npm.cmd run preview` serves a production build at its configured port; IndexedDB will be a separate origin if the port changes.

## Definition of done

Every required behavior has passing deterministic tests where feasible, browser evidence for permission/PiP/idle and recovery, documented negative cases, validated backup restoration, a clean build, and no outstanding P0 data-integrity defects. Never equate a successful build or five passing unit tests with production acceptance.
