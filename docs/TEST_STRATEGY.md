# Test Strategy v0.1

## Specification-first development
1. Define a requirement ID and Given/When/Then scenario.
2. Write failing deterministic Rust domain tests using fake Clock and in-memory repository.
3. Implement domain behavior, then SQLx persistence tests.
4. Add typed Tauri IPC contract and Vitest UI tests.
5. Run Windows system integration checks on real or virtual Windows.
6. Refactor freely with all behavior tests passing.

## Priority order
P0: one-active invariant, switch transaction, pause/resume, persistence, recovery, lock/suspend, idle classification, daily reconciliation.
P1: daily/weekly/monthly views, manual bill adjustments, CSV, tray/floating window, working schedule.
P2: portability hardening, install packaging, accessibility refinements.

## Test fixtures
- Deterministic UTC and monotonic clock pairs.
- DST spring/fall fixtures in Europe/Berlin and another timezone.
- Overnight interval; multiple overlapping idle observations; abrupt process termination; DB transaction failure.
- Windows standard user with no local admin privileges and optional AppLocker/WDAC policy.

## Definition of done
Every requirement has automated domain/storage tests where possible, UI tests for interactive behavior, documented manual tests for OS events, and reproducible CI status. No claims of Windows installation or event behavior without Windows execution evidence.
