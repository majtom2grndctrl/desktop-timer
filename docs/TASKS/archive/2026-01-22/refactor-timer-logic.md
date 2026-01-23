# Task: Refactor Timer Logic and Add Tests

**Date:** 2026-01-22

## Goal
Add test coverage to the project and refactor the monolithic `main.rs` to improve maintainability and testability.

## Changes

1.  **Module Separation:**
    *   Extracted `TimerState` into a new, pure logic module `src/timer.rs`.
    *   Extracted audio handling into `src/audio.rs` (`AudioPlayer`).
    *   `src/main.rs` now acts as a coordinator between the UI, the Timer logic, and the Audio system.

2.  **Dependency Injection:**
    *   Refactored `TimerState` to accept `std::time::Instant` as an argument for all time-dependent methods (`toggle`, `remaining`, `check_finish`).
    *   This removed internal calls to `Instant::now()`, making the logic deterministic and testable without `thread::sleep`.

3.  **Testing:**
    *   Added a comprehensive suite of unit tests in `src/timer.rs` covering:
        *   Initial state
        *   Start/Pause toggling
        *   Reset behavior
        *   Remaining time calculation
        *   Finish/Alert logic
        *   Alert interruption
    *   Tests run instantly (0.00s) and are not flaky.

4.  **Documentation:**
    *   Updated `docs/TECH.md` to reflect the new architecture.
    *   Updated `README.md` project structure.

## Result
The core business logic is now fully covered by unit tests, and the codebase is structured in a way that separates concerns (UI vs. Logic vs. Side Effects).
