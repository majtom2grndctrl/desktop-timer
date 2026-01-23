# Product spec

## Primary use-case

Create a sense of deadline pressure by running a visible countdown timer that is hard to ignore but not distracting.

## UX requirements

- **Always visible:** The timer window sits in a screen corner and is optionally kept “always on top”.
- **Low distraction:** The background is low-opacity until hovered.
- **No chrome:** Borderless window with no title bar.
- **Fast interaction:** Hover reveals controls (or increases opacity); interaction should be possible without digging through menus.
- **Default placement:** Bottom-right corner by default; 12px padding from edges; primary (or current) display.
- **Drag + snap:** Window is draggable; snaps/anchors when dragged near a corner (current snap threshold: 40px).

## Functional requirements (MVP)

- Set a countdown duration (minutes via a simple text input)
- Configure the “time’s up” alert duration in the same UI (minutes; default: 5)
- Start / pause / reset
- Display remaining time prominently
- Default timer duration on first launch: 15 minutes
- “Settings” UI:
  - Normal clock state shows only the time; controls appear on hover.
  - A settings button (gear icon) opens an overlay to edit timer minutes + alert minutes.
  - In the overlay:
    - “Save” applies changes (and resets the timer) and closes the overlay.
    - “Cancel” and `Esc` close the overlay without applying changes.
- At `0:00`:
  - Stop (do not count into overtime)
  - Blink the time display (1s on, 1s off) for a configurable duration (default: 5 minutes)
  - Play a provided sound **5 times** (from `assets/sounds/`)
  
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
- Numeric `mm:ss` updates at most once per second while running (sub-second UI effects like colon blink may update more frequently).
- When the timer reaches `0:00`, the countdown stops, the time display blinks (1s on / 1s off) for the configured duration (default 5 minutes), and the alert sound plays exactly 5 times.
