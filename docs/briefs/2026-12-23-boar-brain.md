# Boar brain: role/flank behaviour, water seek, Charge gore, onDamaged and burn flee

Port the Boar's missing brain and hooks on branch `fix/boar-brain`, cut from current main content after the Ninja-brain PR (one tree, no worktree). Bundle `docs/research/assets/c3e6031.pretty.js`; read exact lines yourself: Boar def/init/brain/onDamaged `:22467-22728`, helpers `N`/`P`/`H` `:22733-22760`, shared brain-loop carry/hooks `:6148-6187`, shared movement helpers (`h.a`/`y.a` etc) and trample profile `:22462`. Read `docs/reports/2026-12-23-brush-brain-audit.md` (Boar section), `src/sim/state.rs:182-195`, `step.rs:172-204`, `contact_reaction.rs`, `contact_false.rs`, `trample.rs`, `specials_apply.rs`, `specials.rs`, `damage.rs`, `archer*.rs`/`cheetah*.rs` brain dispatch patterns. Flag factual errors in this brief and prior reports.

## Required work

1. **State/init**: add Boar state needed by the bundle (`role` RNG bit/choice, `timer`, `subState` sub-states for gore/charge/flank/idle actions as exact; `wander` etc init) with init RNG draws in exact spawn order; `UnitKind::Boar` already exists; keep non-Boar brushes unchanged.
2. **Brain branches**: port exact Boar brain at the bundle brain phase, preserving existing noise snap/cohort alarm as part of the exact copy and removing duplicate generic handling if it would double-run:
   - burn-to-Flee with trample (`:22553-22557`) and exact Flee movement;
   - Idle water seek when hurt (`j = 0.85`, `:22565-22580`) and any role-specific Idle/Advance/Alert pivot/flank logic (`:22548-22715`);
   - target range/charge gates, Charge gore `30%` toss `380/110` (`:22693-22701`) and contact/trample arms;
   - no-target Idle/Advance paths and helper `H`/`P` usage;
   - exact RNG draws and sounds/events emitted.
3. **onDamaged**: port `:22717-22727`: cohort alarm `P(g, 6)` plus Charge transition from Idle/Alert when exact conditions hold, through the production damage hook (`damage::apply_cause_with` or existing on_damaged dispatch pattern), preserving other units' hooks. Add `infectChance 0.5` to trample profile if reachable and missing (`:22462`), verify exact struct/arm.
4. Tests via production paths for each branch/gate: role init/behaviour, burn flee trample, water seek, charge gore/toss numbers, onDamaged alarm+Charge, infectChance if applied, RNG order, controls for non-Boar and existing boar_alert tests. Golden may move with dated/measured attribution and no relaxed assertions. Fail-on-old sequentially with byte-identical restore sha256 evidence. Report `docs/reports/2026-12-23-boar-brain.md`, update PARITY.

## Constraints and rules

No unsafe code anywhere; safe APIs only. Keep changed/new files <=200 lines where possible (existing over-cap files minimal edits; new helper/test modules in new files); no unrelated module reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, demo files, unrelated visuals. Foreground targeted tests raw output (never pipe through a filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings, plus demo/app_view/battle/determinism. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. No banned tools (`sed`/`read` shell/`rg -rn`/`|| true`/bare `true`/echo separators); do not prefix shell commands with cd into repo root. Batch independent calls; finish in one turn with report and summary.
