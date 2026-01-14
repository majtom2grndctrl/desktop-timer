# Refine corner snapping

## Status

✅ Done

## Summary

Update the window dragging logic to snap specifically to screen corners, rather than independently snapping X and Y edges.

## Context

Current implementation snaps the window to the nearest edge (Left/Right/Top/Bottom) independently. `PRODUCT.md` implies an "anchor" behavior where the window feels like it magnetically attaches to a corner.

## Acceptance criteria

- Window snaps to a corner (e.g., Bottom-Right) when dragged within the threshold of *both* relevant edges (or sufficiently close to the corner point).
- Edge snapping (e.g., sticking to the middle of the right edge) should be de-prioritized or removed if it conflicts with the "corner clock" feel.
