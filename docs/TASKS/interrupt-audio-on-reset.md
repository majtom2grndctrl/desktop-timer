# Interrupt audio on reset

## Status

✅ Done

## Summary

Ensure the alert sound stops playing immediately when the user resets the timer.

## Context

Currently, resetting the timer cancels *future* iterations of the 3-loop sequence but allows the currently playing sound file to finish.

## Acceptance criteria

- Clicking "Reset" or "Start" during an alert immediately silence the audio.
- This likely requires using a `rodio::Sink` that can be stopped/cleared, or dropping the sink handle.
