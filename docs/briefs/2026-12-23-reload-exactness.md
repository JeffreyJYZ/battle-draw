# Reload exactness: brain timing, target-reentry cancel, Flamethrower empty-shot reload

Fix the remaining reload gaps recorded in `docs/reports/2026-12-23-sniper-grenadier-fixes.md` on branch `fix/reload-exactness`, cut from current main content after that PR (one tree, no worktree). Bundle `docs/research/assets/c3e6031.pretty.js`; verify exact lines yourself with `read` ranges; flag factual errors.

## Items

1. **Reload tick timing** (`:12876-12878` shared ranged brain, `:4946-4948` Grenadier, `:4814-4816` Flamethrower, reaction gate `:6178-6181`): bundle ticks reload inside the gun brain after the outer reaction-pause gate; production `attack::tick_reload` runs at top of `step::step` before reaction pause. Inspect exact production `step.rs`/`attack.rs`/`attack_fire.rs` and bundle order; move reload tick to the exact brain phase if bounded, with deterministic tests proving order relative to reaction pause/targetless false branch/reload completion.
2. **Grenadier target re-entry reload cancel** (`:4960` reported): bundle cancels a running reload when target present and `ammo > 0`; verify exact condition for Grenadier/all guns, implement exact cancel in production with tests (partial magazine reload canceled on target return, empty magazine reload not canceled / still runs, controls).
3. **Flamethrower empty-shot reload** (`:4847`): bundle Flamethrower empty-shot reload fixed at `2.2`, while shared production `attack_fire::fire` applies `reload*rng.range(0.9,1.15)` to every gun. Verify each gun's empty-shot reload formula (Flamethrower fixed 2.2, Grenadier 4*rng.range(0.9,1.15), Soldier/Sniper/Archer/etc exact bundle), implement per-gun exact behavior and RNG draw order; tests exact durations/values and controls.
4. Golden reconcile if sim timing changes with dated attribution; update PARITY and report `docs/reports/2026-12-23-reload-exactness.md`.

## Constraints and rules

Keep changed/new files <=200 lines where possible (existing over-cap files minimal edits); no unrelated module reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated visuals/formation. Fail-on-old sequentially per behavior with byte-identical restore sha256 before/after and exact red output. Foreground targeted tests (`magazine_reload`, `attack_fire`, `attack`, `projectile`, `state`, `battle`, `determinism` as relevant) raw output (never pipe through a filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. No banned tools (`sed`/`read` shell/`rg -rn`/`|| true`/bare `true`/echo separators); do not prefix shell commands with cd into repo root. Batch independent calls; finish in one turn with report and summary.
