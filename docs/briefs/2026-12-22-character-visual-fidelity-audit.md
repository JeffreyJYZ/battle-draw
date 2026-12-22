# Character visual fidelity audit (read-only)

User reports characters are "so not perfect compared to real game". Audit current branch `fix/perfection-pass` (base `273a562`) for major visible character/unit art mismatches against the bundle shader/geometry (`docs/research/assets/c3e6031.pretty.js`, read direct with `read` line ranges) and local reference screens (`docs/research/screens/`, `docs/research/` captures if any, read with `ls`/`read` for image if appropriate).

## Required findings

- Compare unit rendering pipeline in `src/visuals/*` and `src/battle/field.rs`/`field_unit_tests.rs` against bundle shader `c3:22213` and bundle unit shape/SDF definitions: proportions, body/head/eye/limb shapes, team tint, outline/ink weights, contact shadow, poses (walk/attack/crouch/gallop/hatless/kindled/blind/dead), and known accepted divergences vs true bugs.
- Identify the most visually noticeable current mismatches/bugs with exact bundle lines and production file/function references; distinguish (a) exact fixable geometry/color/transform bugs in port, (b) approximations due to Shape primitives (no erase/radial gradient) that need alternative best-effort, (c) unknown unpublished channels. Check existing reports (`docs/reports/2026-12-16-visuals-fixes*.md`, `2026-12-14-*`) for what was verified and what remains.
- Check for regressions from recent PRs #191-#197 affecting unit visuals (hat draw, eye close, peel, alight, etc.).
- Deliver ranked concrete fixes with expected visible change, bounded implementation/test/capture plan against `273a562`, and flag report factual errors. If several issues, separate into parallelizable groups by file ownership.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base merged main `273a562`.
- Do not modify production code, tests, data, PARITY, assets, briefs, or existing reports; write only `docs/reports/2026-12-22-character-visual-fidelity-audit.md`.
- No commits, pushes, tags, PRs.
- `rg` never `grep`/`find`; `read` for files/bundle; no `python3`, `sed -n`, `tail` piped tests, `|| true`/bare `true`, `echo` separators, sleep loops, blocked `du`/`find`.
- Scope `rg`/`fd` to explicit paths; direct path/`--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- No GUI launch/probe; static/source analysis only. No gate/test/build/background shell. Note repo rule: captures only opt-in; do not launch.
- Finish with report path and concise summary.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
