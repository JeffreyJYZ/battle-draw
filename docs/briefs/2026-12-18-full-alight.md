# Full alight slice

Implement the cross-cutting alight slice pinned by `docs/reports/2026-12-18-full-alight-recipe.md` and `docs/reports/2026-12-18-next-slice-feasibility-33.md` (smallest behavior-changing slice ~150-220 lines).

## Verify first

- Read bundle `docs/research/assets/c3e6031.pretty.js` directly with `read` line ranges (never `sed`/`grep`): `c3:1986` Flamethrower projectile alight, `c3:22397` Archer arrow copies `u.kindled`, `c3:3644-3661` flame hit kindle/push/halving, `c3:3863` arrow ignite `B.m(t,l,W.a)`, `c3:3913` dry-landing oil ignite (inert: no oil field), `c3:28130-28143` stuck-arrow flame, `c3:11062-11083` unit kindle `I`, `c3:870-873` water reset + 0.8 Steam puff, `c3:21957` tree-uproot kindled, `c3:26327/:26397` Archer look channel. Verify exact conditions/constants/seconds/RNG order and current production paths; flag factual errors in reports. Verify production has 2 production `Projectile` literals (`attack_fire.rs`, `specials_blast.rs`), `SnapProjectile`/snapshot serialization implications, `projectile_flame.rs` already assumes alight, and existing `fire::kindle`/burning/water/uproot/render look code.

## Scope (implement bounded slice, report/defer only proven absent state)

- `Projectile.alight: bool` in `src/sim/projectile.rs` (2 production literals + test literals updated mechanically; check snapshots `SnapProjectile`/`snapshot_rebuild` whether alight needed for fidelity/digest, document choice).
- `Unit.kindled: bool` in `src/sim/unit.rs` + constructors (`unit_mk.rs`, `spawn_unit.rs`, any literals) distinct from `burning`; set true in `fire::kindle`; water reset exact `c3:870-873` unless Giant deep water or burning at cell + 0.8 Steam puff if in bundle; tree-uproot `c3:21957` sets kindled when target burning; check reset on death/spawn/level clear.
- Spawn: Flamethrower flame `alight = true` (`c3:1986`); Archer arrow `alight = w.units[i].kindled` (`c3:22397`) using spawner's unit index; verify exact production spawn site (`attack_fire.rs`) and generic literals.
- Arrow hit: if projectile alight and bundle arrow condition `l >= 0` holds, kindle struck unit via production fire path with verified exact seconds/constants/RNG matching `c3:3863` (`B.m`/`W.a`); ensure normal arrow hits without alight unchanged.
- Flame hit path: verify existing `projectile_flame.rs` alight behavior already matches `c3:3644-3661` (kindle chance/duration, push 0.35*damage, damage halve once); only fix mismatch if proven.
- Dry-landing oil ignite stays deferred/inert (no oil field), stuck-arrow flame decal/render deferred (no stuck-arrow state), Archer look channel implement if exact existing render channel exists; otherwise document exact blocker/divergence rather than inventing art. 0.8 Steam puff / water reset implement if exact production water path exists.
- No RNG/golden changes beyond bundle draws; measure determinism digest; re-record only with dated attribution/measured need if bundle draws change scenario; never relax assertions.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch from freshly merged main after PR #194 lands; current PR #194 head `aa592ee`; merged #193 base `2c6f1d5`.
- No commits, pushes, tags, PRs. Foreground only (never background shell for fmt/check/tests/fail-on-old); no full gate/`scripts/gate.sh`; coordinator runs full gate and CI.
- `rg` not `grep`/`find`; `read` for files/bundle line ranges; no `python3`, `sed -n`, `tail` piped tests, `|| true`, bare `true`, `echo` separators, sleep loops, `agent-desktop`, GUI launches/probes.
- Scope `rg`/`fd` to explicit paths; direct path/`--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- Every changed/new source/test file <=200 lines; avoid growth in pre-existing over-cap files; move helpers/tests to new <=200 modules; report exact baseline and final `wc -l`. Keep `mod.rs` <=200 without reordering unrelated lines (register tests inside owning module via path).
- `cargo fmt` + `cargo fmt --check` foreground.
- No touching existing reports/briefs, HUD report, crops. New deliverable report: `docs/reports/2026-12-18-full-alight.md`.

## Deliverable

1. Production fix for `Projectile.alight` spawn defaults, `Unit.kindled` state transitions (kindle/water/uproot), Archer kindled copy + arrow ignite, existing flame alight verified; only exact bundle-backed changes, blockers documented if render/decal state absent.
2. Deterministic tests (<=200 modules): alight flags on Flamethrower/Archer spawns, kindle sets kindled, water reset rules, uproot kindled, alight arrow hit ignites/no-alight control unchanged, flame path controls; tests/fail-on-old compile against pre-change base `2c6f1d5`/PR #194 base.
3. Executed fail-on-old proof: temporarily restore old production behavior, run targeted new test(s), capture exact FAILED output, restore production byte-identically with sha256 before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) wording only; counts script-checked 124 rows, 81/36/1/6, buckets 23/10/4 = 37.
5. Report exact bundle lines, production summary, foreground tests, fail-on-old evidence, RNG/golden finding, accepted divergences/blockers, exact `wc -l`, exhaustive changed files, full gate left coordinator.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
