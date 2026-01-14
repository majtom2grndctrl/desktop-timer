# Visual polish and UX refinements

## Status

✅ Done

## Summary

Apply visual details from `STYLE.md` and improve keyboard UX for the settings overlay.

## Context

The current window is a sharp rectangle. `STYLE.md` calls for rounded corners and more subtle visuals. The settings overlay currently requires clicking "Cancel" and does not support `Esc`.

## Acceptance criteria

- **Rounded Corners:** Window has a 12px corner radius (requires transparent root window + inner container).
- **Border:** 1px white border appears on hover.
- **Shadow:** Subtle drop shadow (if feasible with borderless window).
- **Esc Key:** Pressing `Esc` while the settings overlay is open closes it and discards changes.
