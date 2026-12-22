# Final sweep review follow-ups: threat props, contact range, contactSince, marching

Address findings 2, 4, 5, 6 and 7 of `docs/reports/2026-12-22-sweep-fix-review.md` on branch `fix/sweep-review-followups`, cut from current main content after the Cavalry Engage follow-up (one tree, no worktree). Verify bundle lines yourself; flag factual errors.

## Required work (bounded fixes first; do not guess)

1. **Finding 4, `ai::threat` prop filter**: `src/sim/ai.rs:196` skips `u.is_prop()` while bundle `zt` (`c3e6031.pretty.js:4356-4381`) walks the faction mask with no prop test and hills are targetable after finding 6. Remove the prop exclusion if bundle-conformant and add a deterministic test proving an enemy hill contributes threat/odds (and own-team hill does not), with no regressions in ai/battle tests.
2. **Finding 5, `in_contact` range**: `src/sim/formation_sync.rs:20` uses `charge::CHARGE_RANGE` (90 px) as `in_contact`, but bundle `markEngaged` fires at `d <= radius[i] + radius[n] + 14 + 10` (`:5631-5633`; for two 8.63 radii ~41 px). Confirm exact formula and update `in_contact` bookkeeping to that distance (keep charge emit range 90 untouched in `src/sim/charge.rs`). Update wheel/marching tests whose fixtures rely on the old ring and add a boundary test (~41 px contact vs outside).
3. **Finding 6, `contactSince`**: bundle `reportContact` sets `contactSince = time` when `contactAge > 2` (`:2851`), read at `:11858` and `:12926`. Inspect whether production has the corresponding reaction/alert timing paths; if bounded and behaviorally meaningful, port the field/update/consumer with tests; if production lacks those reaction systems entirely, do not add dead state: correct the `report_contact` doc comment to say `contactSince` is not ported and record the divergence in PARITY and the new report. Verify with `rg` before deciding.
4. **Finding 2, `marching` consumers**: field is written by `formation_wheel.rs` and cleared while charging, but bundle reads it at `:5683` (Roman Advance/Idle/front facing), `:8421` (heard-march skip), `:8622` (Roman count), `:23838-23845` (stamp timing), `:23938` (stride phase). Investigate each against current production. Implement any bounded, clearly user-visible consumer with tests if it fits cleanly without destabilizing other systems; for any consumer not ported (likely the whole Roman heard-march brain if large), state it plainly in PARITY/new report as an explicit divergence and do not imply `marching` is fully consumed. At minimum add a test or doc note that the field is currently internal state for wheel parity.
5. **Finding 7, report wording**: do not edit the prior report; in the new report add one sentence correcting the `nearest_enemy` faction wording (`spawnUnit` overrides definition faction with team when not Props/Strays; hill is targetable because masks exclude only Props/Strays).

## Constraints and proof

- Keep every changed/new file <=200 lines where possible; existing over-cap files minimal edits; no unrelated mod reorder; do not touch HUD report, crops, Cargo/vendor, existing reports/briefs, or unrelated animation/snapshot/cavalry files.
- New tests in <=200 modules; execute fail-on-old sequentially with byte-identical restore sha256 before/after for behavior changes; capture exact red output.
- Foreground targeted tests (`ai`, `combat`, `formation`, `flock`, `charge`, `battle`, `determinism` as relevant) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings in touched code. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move only if sim behavior truly changes; run determinism, re-record only dated/measured need, never relax assertions.
- New report `docs/reports/2026-12-22-sweep-review-followups.md` with bundle evidence, production changes/skipped rationale, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
