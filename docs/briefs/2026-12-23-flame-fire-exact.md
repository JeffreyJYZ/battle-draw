# Flamethrower launch closure exactness

Port the Flamethrower's own launch closure exactly (the remaining mismatches recorded in `docs/reports/2026-12-23-flame-wet-gate.md` and `docs/reports/2026-12-23-sniper-grenadier-fixes.md`) on branch `fix/flame-fire-exact`, cut from current main content after the Rat-brain PR (one tree, no worktree). Bundle `docs/research/assets/c3e6031.pretty.js`; read exact lines yourself: Flamethrower def/init/brain `:4766-4879`, closure `:4844-4871`, `Ae = 1/30` `:4766`, shared `fire`/`N` behavior for comparison `:12944-12957`, noise field `k.b` splat `:4849-4870`, projectile spawn args/damage/alight/noise, and audio route `Flame`/`Launch`/`Shot` rows. Read `src/sim/attack_fire.rs`, `attack_fire_flame.rs`, `attack_fire_geometry.rs`, `attack.rs`, `step_move.rs`, `fear.rs`, `fi_out` tests, `unit-stats.json` Flamethrower row, and prior reports. Flag factual errors in prior notes.

## Required work

1. **Launch closure**: stop routing Flamethrower through shared gun assumptions where they differ; either branch on Flamethrower inside `attack_fire::fire` or give it its own exact launch path:
   - wet gate already exists (keep);
   - empty shot fixed 2.2 no draw (keep), reload/ammo/aim gate (`|angleDiff(heading, aim)| > 0.3`) exact;
   - angle `h + 0.22*rng.tri()`, speed `300*rng.range(0.85,1.1)`, life `0.5*rng.range(0.85,1.1)` (verify existing flame path and draw order);
   - spawn position `x + cos(a)*r*1.7, y + sin(a)*r*1.7` (no height offset, both axes from `a`), damage fixed 2, faction/owner/gen, kind Flame, alight true, penetration/noise/blast as bundle spawn defaults;
   - noise splat `w.records.fear.splat_noise(x, y, 0.03, 180)` (verify k.b layer/radius; replace shared 0.4/noiseRadius if that is what currently runs);
   - sound: bundle emits `X.d.Flame` at magnitude 1 at `(x,y)` (`:4868`); verify whether `Launch`/`Shot` is emitted by Flamethrower in bundle — if not, remove that emission for Flamethrower only, keep other guns;
   - attack pose `stance.attack = 1` only on launch (not on empty shot/reload/aim-gate/wet); verify where pose is currently set for projectile guns and move/correct without breaking other guns;
   - ammo--, stats.shots++, `firedAt = time`, cooldown `Ae = 1/30` with **no RNG cooldown-jitter draw** (attackCooldownJitter null currently still draws via shared fire; remove draw when absent, check other shared guns remain exact with their declared jitter). Update Flamethrower JSON cooldown value/notes if needed to exact 1/30 constant.
2. Keep Soldier/Sniper shared gun shots exact (shared cooldown jitter draw when declared, shot noise 0.4/noiseRadius, Launch/Flame/Muzzle behavior), wet/empty/no-target arms exact; preserve RNG draw order.
3. Tests via production paths: exact muzzle position/angle/speed/life/damage/alight/noise/ammo/cooldown-fixed-1/30/no extra RNG draw/sound(s)/pose only on launch/empty/aim-gate/wet; shared Soldier/Sniper controls for cooldown jitter draw, noise splat, sounds, pose; JSON value/notes pin. Golden may move with dated attribution and no relaxed assertions. Fail-on-old sequentially with byte-identical restore sha256 evidence. Report `docs/reports/2026-12-23-flame-fire-exact.md`, update PARITY.

## Constraints and rules

No unsafe code anywhere; safe APIs only. Keep changed/new files <=200 lines where possible (existing over-cap files minimal edits; new helper/test modules in new files); no unrelated module reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, demo files, unrelated visuals. Foreground targeted tests raw output (never pipe through a filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings, plus demo/app_view/battle/determinism. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. No banned tools (`sed`/`read` shell/`rg -rn`/`|| true`/bare `true`/echo separators); do not prefix shell commands with cd into repo root. Batch independent calls; finish in one turn with report and summary.
