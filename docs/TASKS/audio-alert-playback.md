# Audio alert playback

## Status

⬜️ To do

## Summary

Play the “time’s up” sound 3 times when the timer reaches `0:00`.

## Inputs

- Sound file: `assets/sounds/825219__fenrir21__formula-1-radio.mp3`
- Licensing notes: `assets/sounds/licenses.md`

## Acceptance criteria

- Plays the MP3 sound exactly 3 times at `0:00` (default behavior is back-to-back).
- Audio code supports an optional “gap after playback completes” between repeats (default: 0; future-proofing).
- Does not require the sound file to be installed elsewhere (uses the repo asset path for dev; packaging plan TBD).
- Fails gracefully if the sound asset is missing/unreadable (no crash; visible-only alert still works).
