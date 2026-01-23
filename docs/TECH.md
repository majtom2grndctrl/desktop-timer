# Technical notes

## UI toolkit: Slint

Slint is a retained-mode UI, which helps keep rendering efficient as long as we avoid driving animations or frequent property updates.

Current approach:

- Define UI in `.slint` files under `ui/`.
- Keep UI state minimal: `mm:ss` display strings, running/paused state, and a small amount of settings UI state.
- Timer logic is driven by a single `slint::Timer` tick:
  - Numeric `mm:ss` changes at most once per second.
  - A small amount of extra UI motion (e.g., colon blink and hover transitions) may update more frequently.

## Window behavior (macOS)

Desired window characteristics:

- Borderless / no title bar
- Positioned in a screen corner
- Low-opacity background by default; higher opacity on hover
- Elevated above other apps when the backend supports it (“always on top”)

Implementation notes:

- Borderless is handled in Slint via `no-frame: true`.
- Always-on-top is set in Slint (`always-on-top: true`) and reinforced on macOS via winit (`WindowLevel::AlwaysOnTop`) using `slint::winit_030::WinitWindowAccessor`.
- Default placement is bottom-right on the primary (or current) monitor, with 12px padding from screen edges.
- Dragging uses `winit_window.drag_window()` when the user clicks/drags the window.
- Corner snapping runs when the drag finishes:
  - Snap threshold: 40px from the relevant edges.
  - Snaps to any of the four corners on the current monitor.

Notes:

- `WindowLevel` is documented by winit as unsupported on iOS/Android/Web/Wayland; macOS support is expected.
- Even when supported, “always on top” is still best-effort (e.g., may not override certain OS-level surfaces).

## Timer logic

- Use a monotonic time source (`std::time::Instant`) to avoid issues with system clock changes.
- Derive “remaining time” from a start time + duration.
- Be robust to sleep/wake: on wake, recompute remaining time from `Instant` rather than counting ticks.
- At `0:00`, stop the countdown and trigger a bounded alert sequence:
  - blink the time display (1s on / 1s off) for a configurable duration (default 5 minutes)
  - play a provided sound 5 times

Alert interaction:

- While alerting, the first press of start/pause stops the alert (including audio) instead of immediately starting a new countdown.
- Reset always stops alerting and returns the timer to the configured duration.

## Performance targets

- No continuous rendering loops.
- Repaint only on:
  - the UI timer tick (currently 250ms), but with the intent that numeric time changes at most once per second,
  - user input (hover/click),
  - window moves/resizes (rare).
  - a short, bounded “time’s up” flash sequence.

## Embedding a custom font

Goal: ship a single self-contained app that includes the chosen font file.

Current approach:

- Put the font file under `assets/fonts/` (e.g., `assets/fonts/MyFont.ttf`).
- Import fonts from `.slint` so they are bundled at build time.
- Set the UI `default-font-family` and/or per-element `font-family` as needed.

Notes:

- Prefer a single font family (and minimal weights) to keep binary size down.

## Audio alert (MVP)

- Sound asset: `assets/sounds/825219__fenrir21__formula-1-radio.mp3`
- Track asset licensing notes in `assets/sounds/licenses.md`.
- Audio is implemented with `rodio` + `minimp3` and plays the MP3 5 times back-to-back.
- Playback uses a `rodio::Sink` stored on the timer state so reset/stop can interrupt audio immediately.
