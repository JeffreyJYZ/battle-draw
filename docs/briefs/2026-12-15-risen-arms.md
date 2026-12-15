# 2026-12-14 — risen humanoids reach, and the risen extras on kept bodies

## Why

The risen-extras audit compared `tools/geom/undead.ts` and `draw.rs` against the bundle's `undead` blocks and found
the rule is the same — extras key off the per-unit `undead` bit, with the body's own function choosing them — and
most constants are exact transcriptions. Two things follow, one a correction and one a real gap:

1. **The audit read a tree that still predated the raise fix** (`necromancer_raise.rs:107` building a Zombie for
   every corpse). On current main, eleven kinds keep their own bodies, so ribs and rot on a raised Boar, Rat,
   Alligator or Cheetah are now reachable and must be checked on the **current** tree: does a kept body draw the
   extras the bundle gives it?
2. **Risen humanoids are missing their reaching arms.** The audit names shader lines 2792 and 2862: an undead
   humanoid bean draws far and reaching arms the living one does not. Our humanoid beans (Soldier, Roman, etc.)
   take the Zombie template on raise, and the template's drawing may have no reaching-arm branch at all. If the
   bundle draws it and we do not, that is a visible gap (a 24.7 px Giant arm was measured; humanoid arms similar).

## What to establish and do

1. Read the bundle at `:2792`, `:2862` and around them: exactly which brushes draw the undead far/reaching arms, under
   which flag (`undead`, `skeletal`), with what geometry and colours.
2. Read our risen humanoid drawing (`tools/geom/undead.ts`, `src/visuals/draw.rs`, the Zombie template's layers): is
   any reaching-arm branch present? If not, add it the way the bundle draws it — same constants, same condition.
3. Check a raised Boar and a raised Rat on current main: ribs and rot present, right count and colour.
4. The audit's two inert simplifications (rot clip at `OL_MAX` not live `OL`; bean rot at standing body not prone)
   stay as recorded unless one of them shows at 1× — state which.
5. The Giant is correctly a template body (bundle `:5759`) — do **not** move it into the keeping set.

## Proof

- If geometry changes: the new layers/ops with their constants and lines, budget check against `MAX_LAYERS`/`MAX_OPS`,
  a regenerated JSON proved deterministic (two runs, one hash), and a test that a risen humanoid's shape-op tree
  contains the arm element while a live one does not.
- A 1× capture from `risen-beasts` (or the closest scene that shows a risen humanoid; if none does, add one brush
  stroke to that scene only if that is what it takes, and say so) with the arm visible, plus your verdict at 1280×720.
- `PARITY` row 35 rewritten with the audit's text and this lane's result; counts script-checked if rows change.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-extras-gate.log`;
  report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `tools/geom/undead.ts`, `tools/geom/layers.ts`, the regenerated `assets/data/unit-geometry.json`,
  `src/visuals/draw.rs` (the undead branch only), `PARITY.md` row 35, the pins that must be re-recorded with
  attribution, and one test module. Do **not** touch `src/editor/**`, `src/ui/**`, `src/app_view.rs` or terrain code.
- 200-line cap with tests counted.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Captures with `--snap <path>` as a value, downscaled to 1280×720 before
  judging. No commits, no pushes.

## Report

`docs/reports/2026-12-14-risen-arms.md`: the bundle lines and geometry, what was present and what was added, the
kept-body check on current main, the budgets and regenerated hash, the test, the capture verdict, and the row.
