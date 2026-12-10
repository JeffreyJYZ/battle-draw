# Brief: how units are placed along a stroke

## Why

The preview and the field now agree with each other about stamp positions, but neither has been compared with the reference's own placement rules in detail: the spacing, any jitter or offset, the order units are created in, and what happens to a stroke's direction or to the mirroring a team battle implies. Agreement between two copies of a wrong rule is not parity.

## What to compare, from the bundle

Read the reference's placement path (`paint`, the stamp walk, and the per-def `brushSpacing` in `docs/research/assets/c3e6031.pretty.js`, plus the extracted `docs/research/data/unit_*.js`) and compare each rule with `src/sim/spawn.rs`:

- where the first stamp sits relative to the stroke's start, and the spacing between stamps;
- whether a stroke's direction or its draw order changes anything, including reverse-drawn strokes and strokes that double back;
- the budget for a stroke (the area rule) and what happens when it is reached mid-stroke;
- whether any jitter, offset or perpendicular spread is applied, and with what distribution;
- what a team battle does to placement, if anything: mirrored coordinates, mirrored order, or nothing.

## Rules to fix, not just describe

Where a rule differs, fix ours to the reference's and say which line drove it. Where the reference has no rule and we invented one, say so and keep it only if it is needed for the app to work, recording it as an addition.

## Proof

For each rule: a test that pins the behaviour against the extracted numbers or the bundle's own line, and one of these as visible evidence where the rule is geometric:

- a measured capture of a stroke's stamps at 1280x720, with the count and spacing read from the image;
- or a printed table from a test that compares our stamp positions for a fixed stroke against the positions the bundle's rule produces, index by index.

A claim without one of those is not accepted.

## Files

`src/sim/spawn.rs`, `src/sim/spawn_tests.rs` and new test files of your own. Nothing in `src/editor/`, `src/ui/`, `src/battle/`, `src/audio/`, `src/demo.rs`, `src/main.rs`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI: `--snap` only if a capture is needed. Gate with `bash scripts/gate.sh` and report its exit code plus both suite counts. Never sleep or poll for a build; end the turn and let the notification arrive.