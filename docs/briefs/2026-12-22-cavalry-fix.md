# Fix Cavalry idle/charge behavior (current main)

Implement the Cavalry fix from `docs/reports/2026-12-22-cavalry-behavior-audit.md` (including `## Exact fix recipe` and `## Stall trace verification`) on branch `fix/cavalry-behavior`, cut from current `main` after the Roman formation and Rune upgrade merges. One tree, no worktree. Do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs.

## Required behavior (verify bundle yourself)

- Read bundle `docs/research/assets/c3e6031.pretty.js` with `read` ranges: Cavalry def/brain (`15606-15720`), generic state/movement/attack/charge/trample helpers and state enum/transitions around `state` constants; verify exact state behavior (Alert vs Advance vs Charge vs Engage, timer resets, movement speeds, goals, lead, substate, trample gate, wet/burn/startle/fire/idle branches) and current production `state.rs`, `step.rs`, `step_move.rs`, `attack.rs`, `trample.rs`, `motion.rs`, `ai.rs`, `cohort_intel.rs`, `flock.rs`. The cavalry report recipe is tentative; verify every constant/order and whether ALERT really causes stopping. User symptom: Cavalry "stand there don't do nothing"; find actual stall paths, not guesses.
- Fix exact production mismatches in bounded scope:
  - ALERT/non-holds movement: make Cavalry not brake/stand when it should approach per bundle state table; verify generic Alert behavior against bundle and only change Cavalry if generic differs by design; ensure no test regressions for other units.
  - Cavalry Charge: port bundle Charge state/entry/exit, lead goal calculation, speed 290 / minSpeed 130, subState timer `0.8 * rng.range(0.8, 1.25)`, wet/burn/startle/fire gates, and allow trample/attack in Charge as bundle does. Port `state::CHARGE` entry rather than leaving dead arm. Use new `src/sim/cavalry.rs` <=200 if it keeps existing files clean; keep every changed/new file <=200 lines (existing over-cap files cannot grow much) and avoid unrelated mod-line reorder.
  - If bundle has other missing Cavalry brain branches that cause visible dumb/standing behavior, implement them if bounded; report larger missing generic AI if out of scope. Roman formation files are now merged and may be touched only if required; report why.
- Preserve determinism otherwise; new RNG draws only exactly where bundle consumes them (record deterministic test expectations). Golden digest may move; run foreground `cargo test --lib determinism`, re-record only with dated attribution/measured need, never relax assertions. Fix real existing test changes honestly.

## Proof

- Deterministic tests in new <=200-line module: Cavalry line/target engagement moves within N ticks and reaches/tramples/attacks vs old stall; ALERT moves rather than brakes when appropriate; Charge entry/lead/timer/trample speed behavior; wet/burn controls; other-unit ALERT/unaffected controls. Execute fail-on-old: temporarily restore old behavior (e.g. revert charge/ALERT edits), run targeted test red and capture exact output, restore production byte-identically with sha256 before/after. Report exact evidence.
- Foreground targeted tests (`cavalry`, `trample`, `state`, `step_move`, `determinism` as relevant) + `cargo fmt --check`; no full gate, no background shells, no commits/pushes.
- Update `PARITY.md` wording only if needed (keep counts accurate). Write new report `docs/reports/2026-12-22-cavalry-behavior-fix.md` with bundle lines, production summary, tests, fail-on-old, golden result, exact `wc -l`, changed files, full gate left coordinator. If blocker, stop and report exact evidence.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through `head`, `tail`, `rg` or any filter; print test output raw or redirect to a file and read it.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
