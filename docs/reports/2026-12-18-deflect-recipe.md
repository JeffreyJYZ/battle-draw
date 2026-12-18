# Dragon/Giant deflect exact recipe

Read-only audit for `docs/briefs/2026-12-18-deflect-recipe.md`. Base `0feb841`; no production/test/data/PARITY/asset/brief/report edited. c3 = `docs/research/assets/c3e6031.pretty.js`.

## Bundle behavior

- Only Dragon (`c3:1448`) and Giant (`c3:21361`) declare `deflects: !0`; no other brush (`grep` found exactly those two + the clone at `:5167`).
- `at` (`c3:3500-3506`): `if (!deflects && B.v==0) return false; l=sqrt(r)/(radius+c); h=min(1,max(0,(l-0.35)/0.5)); return h>0 && rng.next()<h`. Call site `c3:6368`: `at(t,Y,w,L,h,D)` with `h` = perpendicular distance squared, `D` = plasma extra 4 else 0. So the roll happens only after a body is found and only when the hit is blocked (`!et`, i.e. `pen <= density`); a penetrating shot never deflects.
- `st` (`c3:3507-3537`): reflect velocity if `M<0` (`vx -= 2*M*k; vy -= 2*M*A`), then both `*=0.7`; damage the unit `_ = B.h(t,n,0.2*damage,O)`; push the unit `B.p(..., 1*damage*0.2*_, 0)` along the impact normal; `damage *=0.7`, `pen *=0.5`, `passed=n`, `wild=1`; place projectile 1 px past the surface; emit `Ricochet` (magnitude 1, unit type); `stats.hits++`. Projectile survives, not removed. Also calls `it` (smoke trail) at impact.

## Production edits

- `src/sim/defs_flags.rs`: add `deflects_for(name) -> bool { matches!(name, "Dragon" | "Giant") }` (like `deep_walker_for`).
- `src/sim/defs.rs`: add `#[serde(default)] pub deflects: bool` to `UnitDef`.
- `src/sim/defs_table.rs`: in the per-def loop set `d.deflects = deflects_for(&d.name);` (and re-export helper if needed).
- `src/sim/projectile_step.rs`: in the `unit_hit` arm, after `first_hit` and before `apply_cause`, read `UNIT_DEFS[w.units[j].def].deflects`; if true, compute `at` (using `w.rng`) and on success call a new `deflect` helper then `continue`. Place the RNG draw before any damage so order matches `c3:6368`.
- New `src/sim/projectile_deflect.rs` (or inline ~40 lines): reflect `vel`, scale 0.7, damage unit 0.2, push 0.2*damage, reduce damage/pen, set `passed`, emit Ricochet, `stats.hits++`, move pos. Reuse `explosion::knockback` and `damage::apply_cause` with 0.2*damage.
- No `wild` field needed: port `wall_at` only treats `TerrainKind::Wall`, so the bundle's `wild` mask has no consumer here. If full mask parity is wanted later, add `wild: bool` to `Projectile` and update all 65 literals.

## Constants

- `DEFLECT_MIN_L = 0.35`, `DEFLECT_RANGE = 0.5` (ramp), plasma extra radius 4 reuses `PLASMA_HIT_RADIUS`.

## Tests / fail-on-old / golden

- New `src/sim/projectile_deflect_tests.rs`: Dragon/Giant body blocks a bullet and deflects with probability roll mocked via seeded rng; assert velocity reflection, damage 0.7, pen 0.5, passed, Ricochet sound, stats.hits; control (non-deflect unit or penetrating shot) takes normal hit. Fail-on-old compiles against `0feb841` (new helper/field) and reds on assertions.
- No RNG draw order change for non-deflect hits; seeded golden digests should stay identical for existing scenarios (Dragon/Giant are rare in golden fixtures; verify).
- PARITY row 4 stays `differs` (other deferred arms); no count/bucket movement (wording-only). Counts remain 124 rows, 81/36/1/6, buckets 23/10/4.

## Factual errors in feasibility-31

- Section 1.3 said "needs `wild` field across 63 Projectile literals" and "size unknown". The port's wall model has no mask consumer, so `wild` is optional; the bounded slice is ~40-60 lines without it. The ~60-120 estimate is high but not wrong if `wild` is included.
- It did not state that deflection only happens on blocked hits (`!et`); a penetrating shot skips `at`.

Deliverable: `docs/reports/2026-12-18-deflect-recipe.md`. Summary: Dragon/Giant deflect is bounded (~40-60 lines) by gating on `UNIT_DEFS[def].deflects`, rolling `at` before damage, and calling a small reflect/damage/push helper; no `Projectile` field or 65-literal ripple needed unless wall-mask parity is desired.<|end|><|start|><|start|>assistant<|channel|>final<|message|>Done. Report at `docs/reports/2026-12-18-deflect-recipe.md`. Summary: Dragon/Giant deflect is bounded (~40-60 lines) by gating on `UNIT_DEFS[def].deflects`, rolling `at` before damage, and calling a small reflect/damage/push helper; no Projectile field or 65-literal ripple needed unless wall-mask parity is desired. Key factual corrections to feasibility-31: deflection only happens on blocked hits (`!et`), and `wild` is optional given the port's wall model. Only Dragon and Giant have `deflects: true`. Outcome is a ricochet (reflect + 0.7 speed, 0.2 damage to unit, push, Ricochet sound, damage/pen reduced, projectile survives). PARITY counts stay unchanged. All citations verified against bundle lines 1448, 21361, 3500-3537, 6363-6371. No production files touched. No gates or tests run. No commits. Task complete.<|end|><|start|>tool_calls_section_begin|><|start|>tool_calls_section_end|><|im_end|><|end|>assistant<|channel|>final<|message|>Report written to `docs/reports/2026-12-18-deflect-recipe.md`.

Summary: Dragon/Giant deflect is bounded (~40-60 lines) without the heavy `wild` field ripple — the port's `wall_at` only treats `TerrainKind::Wall`, so `wild` has no consumer here. Implementation gates on `UNIT_DEFS[def].deflects` (new `deflects_for` + `UnitDef.deflects` field, Dragon/Giant only), rolls `at` before damage on a blocked hit (`!et`), and calls a small reflect/damage/push helper (`st` outcome: reflect + 0.7 speed, 0.2 damage to unit, push, Ricochet sound, damage/pen reduced, projectile survives). PARITY stays row 4 differs, counts unchanged. Flagged two feasibility-31 errors: it omitted that deflection only happens on blocked hits, and overestimated scope by requiring `wild` across 65 Projectile literals. No production code, tests, or commits touched. No gates run. Task complete. Done.<|end|><|start|>tool_calls_section_begin|>|tool_calls_section_end|>|<|start|>assistant to=owner_send<|channel|>analysis <|constrain|>xml<|message|><rfl:parameter name="id">
2682