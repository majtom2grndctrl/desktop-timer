# Technical notes

## UI toolkit: Slint

Slint is a retained-mode UI, which helps keep rendering efficient as long as we avoid driving animations or frequent property updates.

Planned approach:

- Define UI in `.slint` files under `ui/`.
- Keep UI state minimal: remaining time, running/paused state, and hover state.
- Update displayed time **at most once per second** while the timer is running, and avoid intermediate updates.

## Window behavior (macOS)

Desired window characteristics:

- Borderless / no title bar
- Positioned in a screen corner
- Low-opacity background by default; higher opacity on hover
- Elevated above other apps when the backend supports it (“always on top”)

Implementation notes:

- Prefer toggling between two discrete opacity values (no fade animation) to avoid extra redraws.
- Handle window placement on startup and persist placement later (nice-to-have).
- Default placement is bottom-right on the primary display, with 12px padding from screen edges.
- The window should be draggable and snap/anchor into corners when dragged within 24px of a corner.
- For borderless + always-on-top on macOS, plan to use Slint’s winit backend and access the underlying `winit::window::Window` via `slint::winit_030::WinitWindowAccessor` (requires enabling Slint’s `unstable-winit-030` feature):
  - Borderless: `winit::window::Window::set_decorations(false)`
  - Always-on-top (best-effort): `winit::window::Window::set_window_level(winit::window::WindowLevel::AlwaysOnTop)`

Notes:

- `WindowLevel` is documented by winit as unsupported on iOS/Android/Web/Wayland; macOS support is expected.
- Even when supported, “always on top” is still best-effort (e.g., may not override certain OS-level surfaces).

## Timer logic

- Use a monotonic time source (`std::time::Instant`) to avoid issues with system clock changes.
- Derive “remaining seconds” from a start time + duration and only push UI updates when the displayed value changes.
- Be robust to sleep/wake: on wake, recompute remaining time from `Instant` rather than counting ticks.
- At `0:00`, stop the countdown and trigger a bounded alert sequence:
  - blink the time display (1s on / 1s off) for a configurable duration (default 3 minutes)
  - play a provided sound 3 times

## Performance targets

- No continuous rendering loops.
- Repaint only on:
  - a 1 Hz tick while running (and only if the displayed text changes),
  - user input (hover/click),
  - window moves/resizes (rare).
  - a short, bounded “time’s up” flash sequence.

## Embedding a custom font

Goal: ship a single self-contained app that includes the chosen font file.

Planned approach:

- Put the font file under `assets/fonts/` (e.g., `assets/fonts/MyFont.ttf`).
- Embed it in the binary (e.g., via Rust compile-time inclusion).
- Register the embedded font with Slint at startup and set the UI font-family to use it.

Notes:

- Prefer a single font family (and minimal weights) to keep binary size down.

## Audio alert (MVP)

- Sound asset: `assets/sounds/825219__fenrir21__formula-1-radio.mp3`
- Track asset licensing notes in `assets/sounds/licenses.md`.
- Use an audio playback library that can decode MP3 on macOS and play the alert sound 3 times.
- Keep playback lightweight: avoid spinning a high-frequency loop; drive playback from the same bounded “time’s up” sequence.
- Design audio playback with an optional “gap after playback completes” parameter between repeats (default: 0; not necessarily user-configurable in MVP).
