# Full alight exact recipe

Bundle: `docs/research/assets/c3e6031.pretty.js`. Current base `c29ae1b`.

## Bundle behavior

- Flamethrower flame spawned alight: `c3:1986` sets `p.alight[count-1] = 1` after `p.spawn(..., m.a.Flame)`.
- Archer arrow copies unit state: `c3:22397` sets `p.alight[count-1] = u.kindled[i]` after `p.spawn(..., d.a.Arrow)`.
- Flame hit path `c3:3644-3661`: each flammable hit damages, kindles (`B.j`, chance `2.5 * flammability`, base `1.6 * W.a = 6.4 s`; non-alight arm `1 * flammability`, `W.a = 4 s`), pushes `0.35 * damage` when survivor; damage halves once after the loop (`0.5 * damage`). Push gate is projectile `alight`, not target burning.
- Arrow hit `c3:3863`: `l >= 0 && p.alight[e] && B.m(t,l,W.a)` ignites the struck unit.
- Dry arrow landing `c3:3913`: `p.alight[e] && t.oil.ignite(n,o,D.a)`.
- Stuck arrow flame `c3:28130-28143`: when `p.alight[n]`, pushes a Flame puff size `5.5 * (0.85+0.15*sin(...))` at the stuck arrow.
- Unit kindle `c3:11062-11083` (`I`): sets `u.kindled[e] = 1`, singed if `look.fur`, wander on first ignite, burn timer `max(existing, seconds * rng.range(0.5,1))`; wet body only if already burning.
- Unit kindled reset `c3:870-873`: on wet ground, `kindled` clears unless Giant deep water or burning at that cell, with a 0.8 Steam puff.
- Unit kindled also set `c3:21957` when a tree-uprooting attacker's target is burning.
- Render `c3:26327` and `:26397`: Archer uses `u.kindled` for look channels.

## Production state

- `Projectile` has no `alight` field. `Projectile` literals in production: `attack_fire.rs:113`, `specials_blast.rs:31` (2 total, not ~8). `SnapProjectile` also lacks alight.
- `sim/projectile_flame.rs` assumes every flame alight (`c3:1986`) and hardcodes the alight kindle/push/halving path; `apply_alight_push` already exists.
- `sim/projectile_arrow.rs` does not ignite struck units from alight, does not ignite oil on dry landing, and has no stuck-arrow flame (no stuck-arrow decal state at all).
- `Unit` has `burning: f32` but no `kindled: bool`; fire::kindle does not set kindled; water reset and tree uproot do not touch kindled; no singed field.
- Renderer has no Archer kindled channel and no stuck-arrow flame.

## Edit recipe

1. Add `alight: bool` to `Projectile` in `src/sim/projectile.rs`; update 2 production literals (`false` except Flamethrower path sets true, Archer path sets `u.kindled[i]`). Also add to `SnapProjectile` and `snapshot_rebuild.rs` if snapshot fidelity is required.
2. In `attack_fire.rs`, set `alight: def.name == "Flamethrower"` for the generic spawn; for Archer, set `alight: w.units[i].kindled` at spawn (unit kindled must exist first).
3. Add `kindled: bool` to `Unit`; initialize false in constructors/tests; set true in `fire::kindle`; set true in tree-uproot path when target burning; reset false in water path per `c3:870-873`; consider `singed` for furry hatless separately (already burning-based).
4. Arrow hit path: add `if p.alight { fire::kindle(w, j, IGNITE_SECONDS?) }` using `c3:3863` (`B.m`, `W.a`); determine exact seconds from bundle (likely 4.0).
5. Oil ignite on dry landing: `if p.alight { w.oil.ignite(at.x, at.y, D.a) }` if oil field exists; current port says inert/no oil field, so likely defer or no-op.
6. Stuck-arrow flame: requires stuck-arrow decal state or a new sim field; currently deferred. Could add flame puff at stuck arrow using `c3:28130` if a stuck-arrow list exists.
7. Renderer: pass `u.kindled` to Archer look channel `v_more.x`; draw stuck-arrow flame if alight.

## Boundedness

- Projectile-only field plus spawn defaults is bounded (~2 production literals + field) and can be added without unit/render changes, but yields no behavior change until consumers use it.
- Full alight is cross-cutting: Projectile + Unit + fire + water + tree uproot + arrow hit/oil + stuck-arrow state + renderer + snapshots + tests.
- Minimal first bounded slice: add `Projectile.alight` and wire Flamethrower true / Archer from a temporary false or unit.kindled after field exists; keep flame path unchanged. Then add Unit.kindled and Archer spawn. Defer oil/stuck-arrow/render to later slices.
- Estimated full slice: ~150-250 lines, 1 new <=200-line test module, snapshot/golden digest likely changes only if render/snapshot carries alight; Rust tests affected ~20 Projectile literals in tests.

## Tests and capture

- New module `projectile_alight_kindle_tests.rs`: kindle on alight arrow hit; no kindle when alight false; water reset kindled; tree uproot sets kindled; Archer arrow alight copies kindled; flame damage halving already covered.
- Fail-on-old should compile against `c29ae1b` and red on new assertions.
- Golden digest impact: none for sim-only Projectile/Unit fields unless snapshot serializes them; adding SnapProjectile alight changes golden. Render changes change visual capture.
- Capture needed for Archer alight look and stuck-arrow flame if implemented.
- PARITY wording only; counts from feasibility-31 (124 rows, 81/36/1/6, buckets 23/10/4 = 37) not independently verified here.

## Factual errors in feasibility-31 1.5

- "~8 Projectile literals" is wrong: production has 2 `Projectile { ... }` literals (`attack_fire.rs`, `specials_blast.rs`); the rest are tests and `SnapProjectile`.
- It omits that `SnapProjectile` and snapshot rebuild need updates if alight is serialized.
- It calls full alight "no owner gate"; renderer stuck-arrow flame and Archer look are still cross-cutting and likely need capture/owner acceptance.
- Oil ignite is currently inert in this port (`projectile_arrow.rs` says no oil field), so `c3:3913` cannot be ported as-is.