# Roman shield block 0.65 data fix

Implement the bounded rank-1 slice recommended by `docs/reports/2026-12-17-next-slice-feasibility-9.md` on merged main `9a62ab2`.

## Bundle behavior

- Report finding: bundle `c3:5549` gives Roman `block: 0.65`, but `assets/data/unit-stats.json` says `0.5`. Bundle damage `m = 1 - R` (`c3:10995-10998`, `:11028-11039`), so a shield-facing Roman should take 35% damage, not 50%.
- One data line, no new state. Verify exact bundle line, current JSON entry, damage/pass-through tests and affected sound branches before editing; flag any factual error if the report is wrong.
- Report also notes `projectile_step.rs:138-141` cites arrow block as Ricochet while arrow emits `Sfx::Block` (`c3:3899`) and bullet emits Ricochet (`c3:6401`); that sound follow-on stays deferred here. With 0.65 the existing `< 0.5` block sound branches become live; verify tests but do not implement unrelated sound changes.
- Keep all other unit stats and mechanics unchanged.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Current branch is `fix/roman-shield-block` at `9a62ab2`.
- Read `docs/reports/2026-12-17-next-slice-feasibility-9.md` first for exact bundle lines, code paths, test targets, corrected facts, and fail-on-old recipe.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep` or `find`), `read` for files, no `python3`, no `sed -n`, no `tail` piped test runs, no `|| true`, no bare `true`, no sleep/polling loops, no `agent-desktop`, no GUI launch or probes.
- Scope every `rg`/`fd` to an explicit path under this repo.
- Every changed or new source/test file must stay <=200 lines; split instead of trimming. Do not reformat unrelated JSON data.
- Run `cargo fmt` and `cargo fmt --check`; formatting must be clean (import order included).
- Do not touch `docs/reports/2026-12-17-next-slice-feasibility-9.md`, prior reports/briefs, or unrelated source files. New deliverable report: `docs/reports/2026-12-17-roman-shield-block.md`.
- Do not implement arrow/bullet block sound follow-on, submerged predicate, or other divergence rows.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at targeted tests plus fail-on-old. The coordinator runs gates in the main session.

## Deliverable

1. Minimal production data fix: Roman block value 0.65 matching bundle `c3:5549`; keep all other stats untouched.
2. Deterministic tests in existing/new <=200-line test module covering shield-facing Roman takes 0.35 damage (not 0.5) and unrelated block values unchanged; keep existing tests green without relaxing assertions.
3. Executed fail-on-old proof compiling against `9a62ab2`: temporarily restore old 0.5 data, run targeted new test(s), capture exact failing output, then restore data byte-identically with checksum before/after. Never leave reverted data.
4. Update `PARITY.md` affected row(s) and bucket wording to record corrected Roman block 0.65; counts must stay script-checked: 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-17-roman-shield-block.md` with production summary, bundle lines, targeted test results, fail-on-old evidence, PARITY wording and scripted counts, performance notes, and a line stating full gate is left to the coordinator (do not run it). Verify line caps with `wc -l` on source/test files and list all changed files in the final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
