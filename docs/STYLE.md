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

- **Window corner radius:** 12 px
- **Padding:** 10 px
- **Background (idle):** `rgba(0,0,0,0.22)` (low opacity)
- **Background (hover):** `rgba(0,0,0,0.60)` (more readable)
- **Border:** 1 px `rgba(255,255,255,0.10)` (hover only, optional)
- **Shadow:** subtle drop shadow to separate from busy backgrounds (optional)
- **Text color:** `#FFFFFF`
- **Secondary text:** `rgba(255,255,255,0.75)`

## Hover behavior (MVP)

- Background opacity changes on hover.
- The time display remains fully opaque (100%) whenever it is visible.
- Start/pause and reset controls are revealed on hover (hidden or visually minimized when not hovered).

## Typography

- Prefer a font with **stable numerals** (monospaced digits / tabular figures) so the timer doesn’t “wiggle” as it changes.
- Sizes (starting point):
  - Primary time: 28–36 px, medium/semibold
  - Secondary label/buttons: 12–14 px

## Layout

- Single focal element: the remaining time.
- Controls live below the clock in a compact row (left-to-right: start/pause, reset, set time).
- A “Set time” button sits below the clock to the right of the other buttons and opens a “set timer” overlay.
- When not hovered, controls should be hidden or visually quiet to preserve the “corner clock” feel.

## Interaction & motion

- Avoid continuous animation.
- Hover should switch between two discrete states (idle/hover). If we add transitions later, keep them short and low-frequency (and only on hover events).
- “Time’s up” should blink the time display (1s on / 1s off) for a bounded, configurable duration (default 3 minutes).
