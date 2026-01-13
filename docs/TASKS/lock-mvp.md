# Lock MVP

## Status

🟡 In progress

## Summary

Make the MVP requirements unambiguous so an AI coding agent can implement without guessing.

## Decisions to lock (MVP)

- **Timer behavior:** countdown only; at `0:00` stop + blink + play a provided sound 3 times
- **Time’s up blink:** time display blinks (1s on / 1s off) for a configurable duration (default 3 minutes)
- **Controls:** start/pause + reset; duration entry is a simple minutes text input
- **Default duration:** 10 minutes on first launch
- **Alert duration setting:** configurable in the same UI used to set the timer duration (default 3 minutes)
- **Hover behavior:** background opacity changes; time stays fully opaque; reveal start/pause + reset on hover
- **Default placement:** bottom-right by default; draggable; snap/anchor to corners when dragged near them
- **Placement parameters:** 12px padding; 24px snap threshold; primary display only (MVP)
- **Set timer UI:** “Set time” button opens an overlay UI; inputs are not shown in the normal clock state
- **Always-on-top:** best-effort; flag early if the chosen UI stack can’t support it cleanly on macOS
- **Performance budget:** acceptable CPU while running, max repaint rate (target ≤ 1/sec)
- **Font:** use system font initially; embed a custom font later
- **Sound:** MP3 file at `assets/sounds/825219__fenrir21__formula-1-radio.mp3`; confirm licensing in `assets/sounds/licenses.md`
- **Sound repeat gap:** no gap in MVP, but implement repeats with an explicit “gap after playback completes” parameter (default 0) to enable adding it later.

## Deliverables

- Update `docs/PRODUCT.md` with a crisp MVP checklist + acceptance criteria
- Update `docs/TECH.md` with any constraints implied by the MVP decisions
- Update `docs/STYLE.md` with any additional tokens needed (sizes, hover state specifics)

## Acceptance criteria

- All MVP decisions above have explicit answers
- No remaining “TBD” items that affect implementation order or architecture
