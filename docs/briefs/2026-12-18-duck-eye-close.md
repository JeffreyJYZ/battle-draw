# Duck eye-close renderer layer

Implement the bounded recipe from `docs/reports/2026-12-18-duck-eye-close-recipe.md` to complete the duck pose.

## Bundle behavior

- Duck factor at `c3:24198-24207` already computed as `Motion::duck` (`c3:23778` 0.06, window 0.61, clamp `c3:23763`, melee gate `j.f(c)`).
- `beanFace` (`c3:22213`, shader/JS): `closed = daze > 0.2 ? 0.0 : hacking ? 1.0 : sickly ? max(shut, 0.5) : shut`. When `closed > 0.75`: paint horizontal ink segment from `c - vec2(rr*0.9, 0)` to `c + vec2(rr*0.9, 0)` with width `0.065*s`, colour INK, and skip pupil/eye fill. Otherwise scale eye height `h *= 1 - closed`. Treat `shut = duck`; inspect whether production models daze/hacking/sickly unit states and map only exact existing equivalents, cite evidence; do not invent absent states.
- Production recipe (verify exact lines on base `f1c621c`): eyes are static layer geometry tagged `eye` / `eye.pupil` in `src/visuals/draw.rs` (~129-139) / layer colour code; `Frame::duck` (`frame.rs:95-99`) only scales sizeY. Add shut/duck eye handling in `draw.rs` layer loop (skip eye/eye.pupil layers when closed > 0.75 and append horizontal ink segment path via new helper in `geo_shapes` or draw), otherwise scale eye vertical coordinates around eye centre by `1 - closed`. Reuse existing eye centre/radius/line colour constants if discoverable; verify geometry so the shut line matches bundle. Keep all new/changed files <=200 lines; extract helper into a new <=200 module if needed.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Branch `fix/duck-eye-close` is based on merged #192 `f1c621c`.
- Read both flinch/duck reports + eye-close recipe first; verify every cited line against current tree/bundle `docs/research/assets/c3e6031.pretty.js` via `read`; flag any factual error in reports.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep`/`find`), `read` for files/bundle line ranges, no `python3`, no `sed -n`, no `tail` piped tests, no `|| true`, no bare `true`, no `echo` separators, no sleep loops, no `agent-desktop`, no GUI launch/probes.
- Run every shell command foreground only; never start a background shell for fmt/check/tests/fail-on-old.
- Scope every `rg`/`fd` to explicit paths; note gitignored `docs/research` needs direct path/`--no-ignore`; never modify/commit docs/research.
- Run `cargo fmt` and `cargo fmt --check` foreground; clean formatting including import order.
- Do not touch existing reports/briefs, HUD report, or crops. New deliverable report: `docs/reports/2026-12-18-duck-eye-close.md`.
- Do not implement peel pool, full alight, oil ignite, WaterShock, or other accepted divergences.
- **Do not run the full gate or `scripts/gate.sh`**; lanes stop at foreground targeted tests plus fail-on-old. Coordinator runs gates in main session.

## Deliverable

1. Minimal production fix closing/scaling eye layers from `Motion::duck` through exact bundle geometry, with daze/hacking/sickly only if existing port states match exactly; no unrelated changes.
2. Deterministic tests in new `src/visuals/tests/duck_eye.rs` (<=200): melee in-window eye points/layers differ from rest; non-melee/expired controls identical; closed >0.75 skip eye layers and emit ink segment, < threshold scales eye height; existing visual tests green without relaxing assertions.
3. Executed fail-on-old proof: temporarily remove eye-close wiring, run targeted test(s), capture exact failing output, restore production byte-identically with checksum before/after. Never leave reverted production.
4. Update `PARITY.md` row 4 wording only; counts script-checked 124 rows, 81/36/1/6, buckets 23/10/4 = 37.
5. Write `docs/reports/2026-12-18-duck-eye-close.md` with bundle lines, production summary, foreground test results, fail-on-old evidence, golden/RNG finding, capture note (coordinator only), PARITY wording/counts, line-cap notes, and full gate left to coordinator. Verify `wc -l`, list all changed files in final message.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
