# 2026-12-13 — the debug stats block prints a draw count from the wrong frame

## Why

`docs/reports/2026-12-13-battle-screens-look.md` item 9: with the stats block on, the `draw` line read
`57011` in a capture whose frame reported `76075` instances. The number comes from a pre-rendered frame
in `src/demo.rs:511-526`, not from the frame the snapshot draws, so the debug surface reports a figure
that belongs to a different moment.

It is a debug surface, not a player one, so this is not urgent — but a debug readout that lies is worse
than no readout, because the next investigation will trust it.

## What to do

Make the `draw` line report the instances of the frame actually rendered:

- read the count after the frame that the snapshot or demo renders, from the same runtime the capture
  comes from, rather than from a frame drawn earlier;
- if the demo path draws a frame to warm up and then draws the visible one, take the number from the
  visible one and say which in a comment;
- the stats block's other lines are unaffected; do not change what else it prints or its position.

## Proof

- A test that drives the demo/snap path and asserts the printed `draw` value equals the instance count
  the runtime reports for that frame — and that it is **not** equal to an earlier frame's count when the
  two differ (construct a case where they do, so the test cannot pass on a coincidence).
- A capture with the stats block visible (`--snap-state=stats`) after a rebuild with the binary mtime
  confirmed newer, and quote the number it prints beside the frame's own instance count from the run
  output.

## Rules

- Files you own: `src/demo.rs` and its test module. Do not touch `src/ui/**` or the battle modules.
- Do **not** run a gate — a read-only look pass is running in the same tree and its captures read the
  binary; report the diff and test names. The coordinator gates once afterwards.
- 200-line cap with tests counted.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-stats-draw.md`: which frame the number now comes from, the test that would fail
on the old behaviour, the capture, and the two numbers side by side.
