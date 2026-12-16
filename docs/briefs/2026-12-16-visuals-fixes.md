# 2026-12-16 — fix the rows 31–57 visuals/chrome mismatches and stale claims

## Why

The read-only audit of PARITY rows 31–57 (`docs/reports/2026-12-16-visuals-chrome-audit.md`) confirmed rows
31, 34, 36, 37, 38, 40, 45, 49, 52, 56, 57 and found unrecorded mismatches in rows 39, 44 and 55, an
overclaim in row 51, a wrong pose claim in row 53, and stale citations in rows 32, 33, 35, 41, 42, 43, 46,
47, 48, 50, 53, 54. Implement/fix and correct the record honestly.

1. **Row 39, Giant eye dart** (`visuals/giant_eye.rs`, tests): the Y hash multiplier is `24634.6`
   (`c3:2714-2719`), not the X `43758.5`. Add a separate Y hash for the dart destination. Test the Y
   sequence at several seeded times against the bundle formula; today fails.
2. **Row 44, falling corpse** (`battle/effects/body.rs`, `effects/pool.rs` / `effects/spawn.rs`,
   sim corpse food/meat state):
   - Bundle alpha is `(1 - max(0,(e-0.75)/0.35)) * (0.3 + 0.7*H)` where `H = min(1, meat/(corpse mass
     capacity))` and `meat` is decremented as ants feed (`c3:27634-27636`). Ours only has the first factor
     and a boolean `corpse.eaten`. Publish the remaining meat fraction on the corpse/death state (derive
     from the haulers' banked food vs the corpse's worth where possible; read the bundle for the exact
     meat ratio and sim fields) and multiply the fade by `(0.3 + 0.7*H)`. Test with a meat fraction (0.0
     and 0.5) asserts the product.
   - Bundle skips `writeBody` when the corpse slot is `raised` (`c3:27206`); ours emits a death pop for
     every unit that stops being alive (`effects/spawn.rs:106-132`) and ignores `corpse.raised`. Suppress
     the body for raised slots and test that a risen unit's death paints no base body.
3. **Row 55, wall shading** (`battle/terrain_wall.rs`, `terrain_wall_courses.rs`, tests/capture):
   - The face is a vertical ramp `mix(1.0, FOOT_DARK 0.82, depth/WALL_HEIGHT)` times
     `(1 + STONE_TONE*(block*2-1))` (`c3:22228` line 154, `STONE_TONE 0.05`); ours is one flat
     `WALL_FILL*FACE_DARK` fill. Implement the foot-dark ramp (and stone tone if feasible with the current
     banding/point budget) using the repo's existing `FillGradient` mechanism. If the ramp makes a baked
     capture compare clean and tests pin it, the row's ramp gap closes; the two deliberate decisions stay
     recorded in the row and bucket as accepted-by-rule: `WALL_FACE_PX 7 -> 10` (depth so three courses
     read at stamp size) and `FLAG_JOINT 0.92 -> 0.8` (flagstones visible). Set row 55 to `differs` with
     bucket `accepted by the rule` for those two and the ramp stated as fixed (or still open if it cannot
     be drawn in budget — report with numbers). Add a test for the ramp values.
4. **Row 53, tree sniper perch** (`sim/stance_perch.rs`, `sim/pose.rs` text/tests): correct the row claim
   and citation — Sniper brain is `c3:20515-20641` (anchor x, y+1, no 30 px offset), climbs a live tree
   at 1.1 s, releases 100, and draws prone pose 4; `c3:17806-17823` is the Ape brain (30 px offset, climb
   0.9, release 110) and hang pose 5 is Ape-only (`pose.rs:91`). Add/verify a test pinning Sniper pose 4
   and Ape pose 5.
5. **Row 51, no shake/frost/impact marks**: correct the overclaim — `battle/view.rs:263-278` guards fresh
   battle debris only; there is no field-offset test and no shake/frost code. Update the row text exactly
   as the audit proposes (match, with the honest caveat).
6. **Row 35 and stale citations**: update rows 35 (keep set in `raise_defs.rs:18-42`, geometry hash
   `3055eadb87a5...`) and rows 32, 33, 41, 42, 43, 46, 47, 48, 50, 54, 53, 51, 44, 39, 55 citations from
   the audit. Keep row 35's accepted divergence text accurate.

**Pins / counts:** these changes affect visuals/effects only; re-record any affected visual/capture pins
with dated attribution, no relaxation. Row 55 moves to `differs` with bucket `accepted by the rule` (so
counts change from 124 rows · match 93 / differs 24 / buckets 14 accepted divergence / 7 accepted by the
rule / 4 additions = 25 to match 92 / differs 25 / buckets 14/8/4 = 26); other rows keep their statuses.
Script-check counts and update summary/section 3 text. If the wall ramp cannot fully land, report it and
set the row text accordingly (still differs either way).

## Proof

- Fail-on-old/production tests per code change; captures where a visual must be judged (reuse the repo
  snap harness without a GUI launch; 1x crop of Giant eye and wall face if an existing scene shows them;
  say plainly if a still cannot show it).
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-visuals-fixes-gate.log`; report `GATE_EXIT` and every `test result:` line.
- Counts script-check on `PARITY.md`.

## Rules

- Files you own: `src/visuals/giant_eye.rs`, `src/visuals/tests/*` for the eye, `src/battle/effects/body.rs`,
  `src/battle/effects/pool.rs`, `src/battle/effects/spawn.rs`, `src/battle/effects/tests*` or effect test
  modules, `src/sim/` corpse/meat state files needed for H, `src/battle/terrain_wall.rs`,
  `src/battle/terrain_wall_courses.rs` and its tests, `src/sim/pose.rs` tests if needed, `PARITY.md` rows
  31–57 and matching section 3/summary lines, the report. Do **not** touch `src/audio/**`, `src/ui/**`,
  `src/editor/**`, `src/sim/` unrelated systems, `tools/geom/**`.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not
  `sed -n`, no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-16-visuals-fixes.md`: each fix with before/after, fail-on-old proofs, captures with
1x verdicts where applicable, deferred items with lines, row/citation edits and scripted counts.
