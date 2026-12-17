# Arrow shield block emits Sfx::Block

Implement the bounded arrow block-sound follow-on recommended by `docs/reports/2026-12-17-next-slice-feasibility-9.md` on merged main `274c12d`.

## Bundle behavior

- Report finding: `src/sim/projectile_step.rs:138-141` cites the arrow block arm as "ricochet", but bundle `c3:3898-3904` emits `Sfx::Block` (`c3:3899`) for arrows, while the bullet arm emits `Sfx::Ricochet` (`c3:6401`).
- With Roman shield block now 0.65, the block branches are live. Verify exact bundle lines, current sound dispatch branches, magnitudes/pitch, and affected tests in the feasibility-9 report and source before editing; flag any factual error if the report is wrong.
- Keep Roman block/damage behavior and all other projectile mechanics unchanged. Ranked/larger follow-ons (arrow `submerged` predicate, flame grid-cell hit order) stay deferred.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/arrow-block-sound` at `274c12d`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-9.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming.
- Run `cargo fmt` and `cargo fmt --check`; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-9.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-arrow-block-sound.md`.
- Do not implement arrow submerged predicate, flame grid-cell hit order, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production fix so blocked arrows emit the bundle `Sfx::Block` with exact bundle behavior/citations, while bullets keep their bundle sound and unrelated mechanics stay unchanged; correct the misleading comment/citation.
2. Deterministic tests in existing/new <=200-line test module covering blocked arrow sound (Block, not Ricochet), blocked bullet sound, and non-block/unblocked control; keep existing tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `274c12d`: temporarily restore old production behavior, run targeted new test(s), capture exact failing output, then restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` affected row(s) and bucket wording to record this landed sound fix; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-arrow-block-sound.md` with production summary, bundle lines, targeted test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
