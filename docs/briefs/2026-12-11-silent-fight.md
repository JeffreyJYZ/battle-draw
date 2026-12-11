# Brief: most of the fight is silent

## Why

`docs/reports/2026-12-11-audio-audit.md` traced every event the simulation raises to its gate row and preset. The result is that the game is largely silent in combat:

- **P1** every melee strike except the Giant's plays nothing
- **P2** `Charge` is always silent, and three gate rows never fire
- **P3** a slime splitting is silent
- **P4** Hurt and Death always arrive at full magnitude, whatever the blow
- **P5** an archer's arrow plays the rifle shot, and `Preset::Arrow` is unreachable
- **P6** ranged impacts, ricochets and blocks are silent
- **P7** six of eleven gate rows are unreachable
- **P8** the per-name limiter row is populated for one name of eight, so gated levels are wrong
- **P12** the tests missed all of it because they assert that a sound exists, not that it reaches a voice at a level

## Goal

Make the mix match what the simulation does, in the audit's priority order, and make the tests able to catch a regression of this class.

1. Every emitter the simulation raises reaches a gate row, a preset and an audible voice at a level that varies with the event: a melee hit is not a rifle shot, an arrow is not a bullet, a split is its own sound. Where the reference has a distinct sample that cannot ship (`PARITY.md` rows 79-80), synthesise a distinct preset rather than reusing an unrelated one.
2. Gate rows that can never fire are either wired to a real event or deleted; a row that exists but is unreachable is worse than no row, because it looks like coverage.
3. The per-name limiter row must cover every name the mix can key, not one of eight.
4. Hurt and Death carry their magnitude, so a scratch and a killing blow are not the same volume.
5. **Tests that would have caught this**: for each family, drive the real emitter path and assert the resulting voice's preset and its computed level, not that a name is present in a table. A test that reads the table and asserts the table is the defect the audit names in P12.

Leave P9 (waveshaping of the loudest presets) and P11 (wrong-rate device) as documented findings unless they are trivial; say which you left and why.

## Constraints

- `src/sim` is deterministic through `Det` and a golden digest `5dbae6dfc1d79a90`. Sound emission must not change the simulation's arithmetic; if it does, the digest moves and you must say so with the new value and its platform.
- `src/audio/mixer/play.rs` gates on a 0.1 s window keyed by voice/event/preset name. Two events sharing a name drop one of them, which is exactly the P2/P7 class: fix the keys, not the window, unless you can show the window is wrong.

## Files

`src/audio/**`, `src/sim/` only where an emitter must carry a magnitude or a kind, and your own test files. Nothing in `src/ui/`, `src/editor/`, `src/main.rs`. Do not touch `PARITY.md`; report the row wording you want.

## Rules

`rg` never `grep`/`find`. One tree, one `target/`, no worktree. No GUI launch. Gate once at the end: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh`, and report exit code, both `test result:` lines, and the digest if it moved.