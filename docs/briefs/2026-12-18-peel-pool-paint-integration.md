# Peel pool paint/edit integration audit

Read-only follow-up to `docs/reports/2026-12-18-peel-pool-mapping-audit.md` while duck eye-close is implemented in other files. Determine the exact concrete edit recipe for PeelPool population from production stroke painting/editor paths now that no existing terrain data preserves bundle paint inputs.

## Required findings

- Inspect production terrain painting/editor code on merged base `f1c621c`: how a brush stroke enters (mouse/gesture points, brush id Banana/26, radius), how terrain cells/stamps are written, where stroke endpoints/segments are known before rasterization, undo/clear/load/rebuild paths. Read bundle `docs/research/assets/c3e6031.pretty.js` directly with `read` around `paintPeels` call sites (brush stroke painting/editor/level load) to confirm inputs `t,e,n,o,r,l` and grid formula; exclude prior report uncertainties.
- Propose exact minimal production change to call a `peel_pool::paint(stroke endpoints, radius, ...)` equivalent at the same points: new fields/params, deterministic grid/crowded/capacity/angle/dropped behavior, snapshot/editor serialization and restore. Determine whether `paint` needs stroke sampling in `terrain` paint path or can be driven from existing cells; give exact files/functions/line estimates and splits <=200 lines. State if still too large/unbounded and why; do not invent a silent approximation.
- Verify draw integration: existing Peel shape/art in `src/visuals` or terrain draw (`Peel` shape, peel layers/shader extra=angle+(afloat?20:0)); can pool draw reuse existing shape path (`visuals` layer API/terrain shader) or needs new writer; what capture check verifies.
- Verify afloat splash integration: bundle water threshold 0.75 verified matches production; exact splash puff/sound constants (size S=0.35?), avoid double splash with existing `terrain_peel.rs` terrain Banana float code; exact files/functions; which existing path should be replaced/kept.
- Verify blast erase/clear sites: summary says blast fling only; editor eraser calls erase? level clear/restart calls clear; exact production equivalents and tests.
- Tests <=200-line module: paint grid spawn count/positions/cap/crowded/dropped angles, erase/clear/free reuse, snapshot roundtrip, blast fling, collision kick/stun at verified thresholds (`6+radius`, speed gate 20, cool 0.6, stun 0.9), step damp/spin/clamp/solid stop, afloat splash; fail-on-old against `f1c621c`; golden digest/RNG impact.
- File ownership/line estimates, PARITY row 58 wording (counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37), blockers/owner gates, capture plan. Flag factual errors in prior reports (including population audit's `m.d=1.5` error noted by mapping audit).

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base committed main `f1c621c` (duck eye-close may be mid-edit elsewhere; do not touch/report transient state there).
- Do not modify production code, tests, data, PARITY, assets, briefs, or existing report; write only `docs/reports/2026-12-18-peel-pool-paint-integration.md`.
- No commits, pushes, tags, or PRs.
- Use `rg` (never `grep`/`find`), `read` for files/bundle line ranges, no `python3`, no `sed -n`, no `tail` piped tests, no `|| true`, no bare `true`, no `echo` separators, no sleep loops, no blocked `du`/`find`.
- Scope every `rg`/`fd` to explicit paths; direct path or `--no-ignore` for gitignored `docs/research/`; never modify/commit it.
- No GUI launch/probe; static/source analysis only. No gate/test/build/background shell.

## Deliverable

Write `docs/reports/2026-12-18-peel-pool-paint-integration.md` (<=150 lines) with exact bundle/production citations, concrete edit recipe or plain blocker, tests/fail-on-old/golden/capture plan, estimates/blockers. Finish with report path and concise summary.

DO NOT WASTE TURNS: do as much as possible in one turn/response; batch every independent call, chain dependent steps, never yield between them.
