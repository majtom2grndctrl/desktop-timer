# Borderless window (no title bar)

## Status

⬜️ To do

## Summary

Remove standard window chrome so the timer looks like an overlay rather than an app window.

## Acceptance criteria

- No title bar / toolbar
- No standard window controls visible
- Still interactive (mouse hover/click works)

## Notes

Planned approach on macOS is to use Slint’s winit backend and call `winit::window::Window::set_decorations(false)` via `slint::winit_030::WinitWindowAccessor` (requires Slint feature `unstable-winit-030`).
