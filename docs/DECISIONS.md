# TimeLedger Architecture and Product Decisions

Version: 0.2 draft | 2026-12-17 | Supersedes the Tauri-specific implementation choices in v0.1, not the original product intent.

## Confirmed decisions

| ID | Decision | Rationale / consequence |
|---|---|---|
| DEC-001 | Replace Tauri/Rust/SQLite with a browser-based, local-first PWA in the existing repository. | Avoid unsigned Windows executable and SmartScreen friction. Git history preserves the old implementation. |
| DEC-002 | Preserve the six `docs/` specifications as the requirements baseline; reuse TypeScript frontend code selectively. | Requirements are not limited to the first prototype. |
| DEC-003 | Prioritize Microsoft Edge and Google Chrome; Firefox is reduced-capability. | IdleDetector and Document Picture-in-Picture are Chromium-oriented. |
| DEC-004 | Host locally via HTTP `localhost`, not `file://192.168.37.10/PATH`. | Secure-context browser APIs, service workers, and origin-scoped storage require a suitable origin. Files may reside on a network share. |
| DEC-005 | Use IndexedDB as the authoritative local store and File System Access API for selected-directory JSON backups, with manual export/import fallback. | Backups are best-effort and may require renewed permission or an open page. Never promise unattended writes. |
| DEC-006 | Maintain a single active task and a deterministic, event-based history. | Support reconciliation, auditability, and recovery. |
| DEC-007 | Windows lock and observed idle create reviewable inactivity; do not silently credit uncertain periods. | User chose classification rather than automatic deduction or irreversible stop. |
| DEC-008 | Execution gaps create review cases; user decides whether to count or exclude. | A JavaScript timer gap does not prove Windows standby. |
| DEC-009 | Use Document Picture-in-Picture for a floating timer and a normal in-page fallback. | PiP cannot guarantee always-on-top availability in every browser/context. |
| DEC-010 | Preserve floating controls where feasible and modernize the UI without discarding workflows. | Feature parity is a goal, not a claim about the prototype. |
| DEC-011 | Use browser-native APIs with explicit permission requests and graceful failures. | uBlock Origin blocked Idle Detection in Edge during testing; a site exception worked. |
| DEC-012 | No cloud account or telemetry required; core data remains local. | Offline-first privacy baseline. |

## Original v0.1 decisions retained as product goals

- Simple tasks without hierarchy; unique task IDs and archiving without deleting history.
- Atomic task switching, one active task, pause/resume.
- Immutable source observations and auditable bill adjustments, not yet fully implemented.
- Weekday expected minutes for comparison only.
- Daily bill aggregation by task, exact duration before whole-minute display, CSV export.
- ISO Monday week and timezone-aware reporting remain provisional until verified.
- Idle threshold 5 minutes by default, configurable 1–30 minutes: **target behavior**, not current prototype capability (prototype hardcodes 60 seconds).

## Superseded Tauri decisions

- System tray, hide-on-close desktop windows, explicit process Quit, NSIS installer, portable EXE, Windows native lock/suspend callbacks, SQLx/SQLite transaction details, and Rust-specific tests are not applicable to the PWA.
- Their **intent** must be reassessed: closing the browser can stop monitoring; no reliable background process or OS suspend event exists in a normal PWA.

## Still open

1. Exact pending-idle accounting policy: original v0.1 provisionally credited pending idle, whereas the current prototype excludes uncertain segments until classification. Resolve before production acceptance.
2. Timezone policy and historical timezone changes; ISO week behavior.
3. Multi-tab ownership/coordination and transactional write strategy.
4. Backup schedule, retention, overwrite policy, permission renewal, and failure notification.
5. Threshold configuration and recovery boundary semantics.

## Change control

Every accepted change must update requirement IDs, acceptance scenarios, domain model, implementation status, and test evidence. Do not mark planned behavior implemented merely because a UI control exists.
