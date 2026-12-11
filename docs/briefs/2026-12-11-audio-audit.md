# Brief: audit the sound set for events that fire into nothing

## Why

Two audits this week found controls that looked live and did nothing, and keys that acted on a screen the player could not see. The audio system has the same shape of risk: a mixer, a gate table and a preset bank were built (`audio/mixer/`, `gates.rs`, `presets.rs`, `catalog.rs`), `PARITY.md` rows 79-80 already record that 24 synth groups stand in for 109 named mp3s, and nothing so far has checked that the events the simulation raises actually reach an audible voice.

## Goal

Read-only audit, in this order:

1. **Every event the sim raises** (`src/sim/`, `world.sounds`, the event enum and its producers): name it, and trace it to a gate row and a preset. Report any event with no gate, no preset, or a preset whose synthesis is silent.
2. **Every gate row**: is its window, key and voice actually reachable from a real round? The mixer gates on a 0.1 s window keyed by voice/event/preset name (`play.rs:83-95`), so a name that never recurs is a permanent limiter, and a name shared by two different events is a dropped sound.
3. **Every preset**: does the synth emit anything audible for its parameters, and is its level inside the mixer's headroom rather than clipped or inaudible? Report the computed peak for each, not just "present".
4. **The listener side**: does anything depend on a sample rate, buffer size or device that fails silently (`cpal` error path), and does a failed device leave the game running with mute rather than a panic or a stall?

For each finding: the sound or event, file and line, what the player hears (or fails to hear), what should happen, and whether it is reachable in normal play.

## Output

One report: `docs/reports/2026-12-11-audio-audit.md`, ordered by what a player notices first. No code changes, no test run, no gate.

## Files

Read anything. Write only that one report.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI, no capture. Two lanes are editing `src/sim/` right now; do not touch any source file. Do not run the suite or the gate: the tree is moving and a run would be stale by the time it finished.