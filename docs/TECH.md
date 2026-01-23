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

- **Architecture:** The core logic is encapsulated in a pure "State Machine" module (`src/timer.rs`).
  - It maintains the timer state (duration, running/paused, alert status) but performs no I/O or side effects.
  - It accepts the current time (`std::time::Instant`) as an argument for all state transitions, ensuring deterministic behavior and testability.
- **Time Source:** Uses `std::time::Instant` (monotonic) to avoid issues with system clock changes.
- **State Management:**
  - `TimerState` derives "remaining time" from a start time + duration.
  - Robust to sleep/wake: on wake, recompute remaining time from `Instant` rather than counting ticks.
- **Alert Trigger:** At `0:00`, the logic transitions to an "alerting" state. The main application loop observes this state change to trigger side effects (sound/visuals).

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
- **Implementation:**
  - Audio logic is encapsulated in `src/audio.rs` (`AudioPlayer`).
  - Uses `rodio` + `minimp3` to play the MP3 5 times back-to-back.
  - The `AudioPlayer` manages the `rodio::Sink` and `OutputStream`, exposing simple `play()` and `stop()` methods to the main application.
  - Audio is stopped immediately on timer reset or stop.
