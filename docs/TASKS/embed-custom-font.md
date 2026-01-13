# Embed custom font

## Status

⬜️ To do

## Summary

Embed a font file into the binary and register it with Slint at startup.

## Requirements

- Put the font file under `assets/fonts/`
- Ensure the license permits embedding/distribution

## Acceptance criteria

- App uses the embedded font even if the font is not installed system-wide
- Digits are stable (prefer tabular/monospaced numerals) to avoid “wiggle”

