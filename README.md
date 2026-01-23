# Desktop Timer

A lightweight desktop timer for creating deadline pressure.

Target platform: **macOS**.

## Product goals

- Small timer window that lives in a screen corner
- Borderless (no title bar / no standard window chrome)
- Low-opacity background by default; becomes more opaque on hover
- Stays elevated over other apps when possible (“always on top”)
- Lightweight resource usage
  - Keep numeric time updates to ~1 Hz (keep sub-second UI effects minimal)
  - Keep memory usage low

## Tech choices

- Language: Rust
- UI: Slint (retained-mode UI)
- Font: embed a custom font file in the binary (no external runtime dependency)

More detailed notes:
- `docs/PRODUCT.md`
- `docs/TECH.md`
- `docs/STYLE.md`
- `docs/TASKS/index.md`

## Current status

The core application is fully functional, featuring a small, borderless, always-on-top corner timer with hover controls, a settings overlay, and a configurable audio + blink alert.

## Development

### Prerequisites

- Rust toolchain (stable)
- Xcode Command Line Tools (`xcode-select --install`)
- `cargo-bundle` (required for release builds: `cargo install cargo-bundle`)

### Build / run

- Debug: `cargo run`
- Development (auto-reload): `cargo watch -x run`
- Release (bundled .app): `cargo bundle --release`

## Project structure

- `src/`: Rust application code
  - `main.rs`: Entry point and UI/Event coordination
  - `timer.rs`: Pure timer logic (state machine)
  - `audio.rs`: Audio playback handling
- `ui/`: Slint `.slint` files (compiled by `build.rs`)
- `assets/`: bundled assets (e.g., fonts)
  - `assets/fonts/`: font files to embed
  - `assets/sounds/`: sound assets (with licensing notes)

## Non-goals (for now)

- Multi-platform support
- Complex animations (they tend to increase redraw frequency and CPU/GPU usage)

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
