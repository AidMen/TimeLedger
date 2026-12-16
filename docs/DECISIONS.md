# Architecture Decision Log

- ADR-001 ACCEPTED: Tauri 2, Rust, vanilla TypeScript/CSS, SQLite, SQLx. Rationale: small offline desktop application with testable Rust core.
- ADR-002 ACCEPTED: Windows first, cross-platform boundaries. Rationale: current target without blocking later adapters.
- ADR-003 ACCEPTED: Simple tasks, no hierarchy. Rationale: minimize workflow friction; IDs permit future relationships.
- ADR-004 ACCEPTED: One active task; switching atomic. Rationale: prevent double credit.
- ADR-005 ACCEPTED: Editable daily bill with immutable raw intervals and auditable adjustments. Rationale: corrections without losing traceability.
- ADR-006 ACCEPTED: Working schedule is comparison-only, configured per weekday.
- ADR-007 ACCEPTED: Closing windows hides them; explicit Quit stops app; system tray provides restore.
- ADR-008 ACCEPTED: Windows lock/suspend stops time; unlock/resume requires user action.
- ADR-009 ACCEPTED: Unexpected termination requires explicit recovery confirmation.
- ADR-010 ACCEPTED: Idle threshold 5 minutes default, adjustable 1-30. Idle begins at last input; pending idle provisionally credited and flagged.
- ADR-011 ACCEPTED: One aggregated daily bill entry per task with raw interval drill-down.
- ADR-012 ACCEPTED: Preserve subsecond elapsed time, aggregate before whole-minute display.
- ADR-013 ACCEPTED: CSV exports initially; local-only English UI.
- ADR-014 ACCEPTED: No admin rights for app operation; aim for per-user installer and portable ZIP. Corporate execution policy must be tested.
- ADR-015 PROVISIONAL: ISO weeks start Monday; validate with user if needed.
- ADR-016 PROVISIONAL: Display floor of aggregate whole minutes; keep seconds in stopwatch. Validate rounding semantics before implementation.
- ADR-017 PROVISIONAL: UTC instants plus timezone context for reproducible historical reports; define timezone-change behavior in design review.

## Change control
Changes to accepted behavior require updating requirement ID, acceptance tests, and this decision log before implementation. Preserve version history.
