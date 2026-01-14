# Refine resource usage

## Status

✅ Done

## Summary

Reduce the main timer loop frequency from 20Hz (50ms) to closer to 1Hz (1000ms) to meet the "lightweight" product goal.

## Context

Current implementation runs a timer every 50ms. `TECH.md` targets updates "at most once per second".

## Acceptance criteria

- Timer logic ticks approximately once per second (1Hz) while counting down.
- "Time's up" blinking effect is implemented without requiring a high-frequency loop (or uses a temporary faster timer only during the alert phase).
- CPU usage is minimized.
