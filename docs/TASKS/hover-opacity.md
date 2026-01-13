# Hover opacity behavior

## Status

⬜️ To do

## Summary

Keep the background low-opacity by default, and increase opacity when the mouse is over the window.

## Acceptance criteria

- Two discrete visual states: idle and hover (no continuous fade required)
- The time text remains fully opaque whenever visible (hover affects background only)
- Controls are visually minimized/hidden when not hovered, and become visible/clear on hover
- Hover state is responsive without causing frequent redraws
