# flinchAt / duck exact recipe

Bundle evidence: `c3e6031.pretty.js` (`c3`). Port base: `c29ae1b`.

## 1. Bundle behavior

Setter: `c3:11228-11235` `tt(t, e)`:
```
u.morale[e] = max(0, u.morale[e] - f.c[u.type[e]].morale.suppression);
u.flinchAt[e] = t.time;
```
Trigger: near-miss morale suppression only (`c3:6335-6338`, `B.x`), not direct hit shock (`c3:11018` morale hitShock sets no flinchAt). Any living, same-team-opposed, non-airborne, non-submerged body whose closest approach is in `[radius, radius+10]` (plasma `+4`) gets `morale -= suppression` and `flinchAt = time`.

Consumer: `c3:24198-24207`:
```
const Et = w - u.flinchAt[i];
this.duck = isMelee(c) && u.flinchAt[i] > 0 && Et >= 0 && Et < 0.61
  ? (Et < 0.06 ? Et / 0.06 : 1 - clamp((Et - 0.06 - 0.15) / 0.4))
  : 0;
```
Constants: `$ = 0.06` (`c3:23778`), window `0.61`, clamp `V` (`c3:23763`). `j.f(c)` is the unit's `melee` flag. Duck drives render sizeY (`gt * (1 - 0.5 * vt)`) and eye close (`closed = ... shut`) in the same draw pass; no movement goal, no sound, no UI beyond animation.

## 2. Port state

No `flinchAt`/`duck` anywhere in `src` (only a test name). Near-miss already ports morale suppression in `src/sim/bullet_near_miss.rs:56-64` but does not stamp flinch. Direct hit shock in `src/sim/damage.rs:188` must stay flinch-free. No partial equivalent.

## 3. Production edits

1. `src/sim/unit.rs`: add `pub flinch_at: f32` near `morale` (line 40). Init `flinch_at: 0.0` in `src/sim/unit_mk.rs:34` area.
2. `src/sim/bullet_near_miss.rs:61-64`: in the charged loop set `u.flinch_at = w.time;` beside `u.morale -= amount`.
3. `src/sim/snapshot_motion.rs`: add `pub flinch_at: f32` (or `duck: f32`); publish in `src/sim/snapshot_rebuild.rs:72-105` (motion row) as `flinch_at: u.flinch_at`.
4. Renderer: compute duck from `flinch_at`, `time`, melee flag using the formula above; apply to sizeY/eye. Melee flag can come from `UNIT_DEFS[brush].melee` or be published.
5. `src/sim/mod.rs` test registration if new module.

`step_move.rs` needs no duck goal; duck is render-only.

## 4. Size

~150-220 lines including render, snapshot, test. Not the 80-140 in feasibility-31. Feasibility-31 overstates paths: damage.rs is not a setter, and "duck goal" is not a movement goal.

## 5. Tests / fail-on-old

New `src/sim/flinch_tests.rs` (<=200 lines):
- near miss sets `flinch_at == time`
- direct hit does not
- expires after 0.61 s (flinch_at + 0.61 <= time => 0)
- duck formula at Et=0, 0.06, 0.21, 0.609
- controls unchanged

Existing affected: `bullet_near_miss_tests.rs` assertions on morale; determinism digests only if `flinch_at`/`duck` enters snapshot. Keep snapshot field optional or accept digest re-record.

## 6. Risks / gates

- Adding to `SnapMotion` (Default) is safe; adding to `SnapUnit` would touch many exhaustive literals—avoid.
- Renderer melee lookup and sizeY/eye wiring is the bulk.
- Capture needed to confirm duck pose.
- No owner gate; accepted divergence if render deferred.