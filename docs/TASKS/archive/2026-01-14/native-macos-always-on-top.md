# Native macOS always-on-top

## Status

✅ Done

## Summary

Implement the "always-on-top" behavior using the native macOS API via `winit` for better reliability.

## Context

Currently, the app uses Slint's `always-on-top: true` property. `TECH.md` advises using `winit::window::WindowLevel::AlwaysOnTop` via `slint::winit_030::WinitWindowAccessor` to ensure the window stays above other OS elements more reliably on macOS.

## Acceptance criteria

- Rust code obtains the `winit` window handle.
- Sets `WindowLevel::AlwaysOnTop` explicitly.
- Feature `unstable-winit-030` is correctly utilized.
