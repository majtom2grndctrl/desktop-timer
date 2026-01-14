# Visual style

## North star

Quiet, elegant, and legible at a glance. “Present” without pulling focus.

## Inspiration (vibe references)

Use these as shorthand references for taste/feel (not for cloning UI):

- **Things 3:** soft surfaces, restrained color, minimal chrome
- **Linear:** crisp typography, careful spacing, subtle borders
- **Raycast:** compact, polished, high-contrast dark UI
- **macOS menubar clock:** always-available, unobtrusive, readable

## Design tokens (initial)

These should be treated as defaults and tuned after seeing the app on-screen.

- **Window corner radius:** 24 px
- **Padding:** 10 px (settings overlay)
- **Background (idle):** `rgba(0,0,0,0.60)`
- **Background (hover):** `rgba(0,0,0,0.80)`
- **Transitions:** 300ms ease-in-out for hover color/opacity changes
- **Border (hover):** 1 px `#2a2a2a`
- **Controls pill:** background `#2a2a2a`, border `#444`, ~0.8 opacity
- **Text (idle):** `rgba(240,240,240,0.85)`
- **Text (hover):** `#FFFFFF`

## Hover behavior (MVP)

- Background opacity changes on hover.
- The time display remains fully visible whenever it is shown (it only disappears during the “time’s up” blink).
- Controls are revealed on hover via a sliding/opacity transition:
  - start/pause
  - reset
  - settings (gear)

## Typography

- Prefer a font with **stable numerals** (monospaced digits / tabular figures) so the timer doesn’t “wiggle” as it changes.
- Sizes (starting point):
  - Primary time: ~40 px
  - Secondary label/buttons: 12–14 px
- Current fonts:
  - Default UI: Arimo
  - Primary time display: Mona Sans Light

## Layout

- Single focal element: the remaining time.
- Controls live below the clock in a compact pill (start/pause, reset, settings).
- Settings opens an overlay with two line edits (timer minutes, alert minutes) and Save/Cancel actions.
- When not hovered, controls are hidden to preserve the “corner clock” feel.

## Interaction & motion

- Avoid continuous animation.
- Hover switches between two states (idle/hover) with a short transition to avoid harsh changes.
- “Time’s up” should blink the time display (1s on / 1s off) for a bounded, configurable duration (default 3 minutes).
