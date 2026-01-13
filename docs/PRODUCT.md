# Product spec

## Primary use-case

Create a sense of deadline pressure by running a visible countdown timer that is hard to ignore but not distracting.

## UX requirements

- **Always visible:** The timer window sits in a screen corner and is optionally kept “always on top”.
- **Low distraction:** The background is low-opacity until hovered.
- **No chrome:** Borderless window with no title bar.
- **Fast interaction:** Hover reveals controls (or increases opacity); interaction should be possible without digging through menus.
- **Default placement:** Bottom-right corner by default; 12px padding from edges; primary display only (for now).
- **Drag + snap:** Window is draggable; snaps/anchors when dragged within 24px of a corner.

## Functional requirements (MVP)

- Set a countdown duration (minutes via a simple text input)
- Configure the “time’s up” alert duration in the same UI (minutes; default: 3)
- Start / pause / reset
- Display remaining time prominently
- Default timer duration on first launch: 10 minutes
- “Set timer” UI:
  - Inputs are not shown while the clock is running/visible in the normal state.
  - A “Set time” button opens an overlay to edit timer minutes + alert duration minutes.
  - In the overlay:
    - A primary CTA button labeled “Set time” applies changes and closes the overlay.
    - `Esc` cancels changes and closes the overlay.
- At `0:00`:
  - Stop (do not count into overtime)
  - Blink the time display (1s on, 1s off) for a configurable duration (default: 3 minutes)
  - Play a provided sound **3 times** (from `assets/sounds/`)

## Nice-to-have (later)

- Presets (e.g., 5/10/15/25/45 minutes)
- Gentle “time’s up” notification (visual first; sound optional)
- Keyboard shortcuts for start/pause/reset
- Remember last duration and window placement

## Constraints

- Must be lightweight: minimize redraws and background work.
- Must run well on an Intel MacBook Pro.

## Acceptance criteria (MVP)

- Duration can be entered as minutes in a text input and starts counting down when started.
- Display updates at most once per second while running (no sub-second countdown display).
- When the timer reaches `0:00`, the countdown stops, the time display blinks (1s on / 1s off) for the configured duration (default 3 minutes), and the alert sound plays exactly 3 times.
