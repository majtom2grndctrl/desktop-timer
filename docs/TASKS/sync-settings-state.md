# Sync settings state

## Status

✅ Done

## Summary

Ensure the "Set Time" overlay inputs always reflect the current timer configuration when opened.

## Context

Currently, the inputs in the settings overlay might hold old values or defaults until explicitly saved, causing confusion if the user re-opens the settings without changing anything.

## Acceptance criteria

- When the settings overlay is opened, the "Duration" and "Alert" inputs are pre-filled with the currently active values from the `TimerState`.
