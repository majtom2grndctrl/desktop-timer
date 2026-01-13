# Timer core + 1 Hz updates

## Status

⬜️ To do

## Summary

Implement countdown timer logic that is accurate, robust to sleep/wake, and updates the displayed value at most once per second.

## Requirements

- Use `std::time::Instant` for monotonic timing
- Only push UI updates when the displayed second changes

## Acceptance criteria

- Start / pause / reset works
- Display updates at most 1 time per second while running
- While paused/idle, no periodic updates occur
- At `0:00`, the timer stops and triggers a bounded alert:
  - time display blinks (1s on / 1s off) for the configured duration (default 3 minutes)
  - play the provided sound 3 times
