# Always-on-top window

## Status

⬜️ To do

## Summary

Keep the timer window elevated above other apps when supported.

## Acceptance criteria

- Window remains above normal windows in common cases
- Falls back gracefully if the backend/platform combination can’t support it

## Planned implementation (macOS)

- Use Slint’s winit backend and `slint::winit_030::WinitWindowAccessor` (requires Slint feature `unstable-winit-030`) to call:
  - `winit::window::Window::set_window_level(WindowLevel::AlwaysOnTop)`
