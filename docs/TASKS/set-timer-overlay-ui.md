# Set timer overlay UI

## Status

⬜️ To do

## Summary

Inputs for setting the timer (minutes) and “time’s up” alert duration (minutes) live in an overlay UI rather than being always visible.

## Behavior (MVP)

- Normal state: show the time prominently.
- Below the time: show buttons (start/pause, reset, set time).
- “Set time” opens an overlay on top of the clock with:
  - minutes input for the countdown duration
  - minutes input for the alert/blink duration (default 3)
- Primary CTA button labeled “Set time” applies changes and closes the overlay.
- `Esc` closes the overlay and cancels changes.
- Closing the overlay returns to the normal clock view.

## Acceptance criteria

- Inputs are not rendered in the normal clock view.
- Overlay is reachable via the “Set time” button and is keyboard-usable.
