# 2026-12-14 — the Snake raises its neck when it strikes, or it does not

## Why

`PARITY.md` row 111 records the Snake's raised neck as an accepted divergence: "our geometry is a flat taper and
the strike raise is renderer behaviour this port does not model". That justification predates knowing that
**pose-specific layers already exist** in this port — the Roman carries `roman0`–`roman4`, and the Sniper carries a
`prone` pose with its own layers. A pose that changes the body is therefore modelled; the question is whether the
Bundle's strike raise is one we can transcribe.

## What to find in the bundle

`c3e6031.pretty.js`, the snake branch of the unit shader (`:22213` region, near `POSE_AGAPE`'s comment). Answer:

1. **What does the strike actually do to the neck?** A bend (a rotated sub-chain), a lift (an offset on the head's
   anchor), a scale on the neck's cross-section, or a pose-driven op the shader adds only while `pose.y` is up?
2. **Which value drives it** — `pose.y` (attack) like the jaw, or `walk`/`stance`? Our `pose_for` already opens
   the jaw at `SNAKE_GAPE_AT`; if the neck is driven by the same signal, the geometry change belongs in the same
   branch.
3. **Does the reference ink or shade the lifted segment differently**, or is it purely positional?

## What to do

- If the raise is a **transform on existing geometry**, implement it as a pose-specific layer or offset the way
  `roman0`–`roman4` are built, so the rest pose is untouched and the strike pose lifts.
- If it needs **new geometry**, say what shape and how many ops it costs against `MAX_OPS` 23 / `MAX_LAYERS` 15,
  and check the Snake's current counts first.
- If the bundle's raise turns out to be something this port cannot express (a shader-only vertex bend with no op
  equivalent), **make no change** and rewrite row 111 with the exact line and mechanism — a measured "cannot" beats
  a vague one.

## Proof

- A test that the Snake's painted head extent at the strike pose is **higher** than at rest by a stated margin,
  read from the painted shape; and that the rest pose is byte-identical to before (the raise must not leak into a
  resting snake).
- If nothing changes, a test that pins the current rest and strike extents so the eventual fix has a baseline.
- A 1× capture of `--snap-state=bestiary` (or a snake-bearing scene — say if none exists) after a rebuild, cropped
  to the snake, plus your own verdict on whether a strike reads differently from a rest.

## Rules

- Files you own: `tools/geom/shapes.ts`, `tools/geom/poses.ts`, `tools/geom/layers.ts`, the regenerated
  `assets/data/unit-geometry.json`, `src/sim/pose.rs` only if the pose selection is what changes, and a test
  module. Do not touch `src/ui/**`, the terrain modules or the dragon files.
- 200-line cap with tests counted. `cargo fmt` then `cargo fmt --check` before finishing.
- One gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-snake-gate.log`. Report `GATE_EXIT` and every
  `test result:` line.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Pass captures as `--snap <path>`, never a bare token. No commits, no
  pushes.

## Report

`docs/reports/2026-12-14-snake-neck.md`: what the bundle does with its line, what we did, the pose extents before
and after, the budget, the test, and the verdict.
