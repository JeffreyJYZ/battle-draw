# Unit animation and pose fidelity audit (read-only)

Deep-dive the remaining character-feel gap from `docs/reports/2026-12-22-unit-geometry-diff-audit.md` §4 on branch `fix/perfection-pass` (base `273a562` + uncommitted fixes; do not edit files). Compare production animation/pose code (`src/visuals/motion.rs`, `walk.rs`, `pose.rs`, `desc.rs`, `giant*.rs`, `dragon*.rs`, `legs.rs`, `frame.rs`, `skeleton.rs`, `silhouette*.rs`, `tools/geom/poses.ts/walk.ts`) against bundle shader `c3:22213` and JS sim motion (`docs/research/assets/c3e6031.pretty.js`, direct `read` line ranges; never `sed`/`grep`).

## Required findings

- Check exact bundled animation curves and inputs: `jab()`, `recoil()`, `swordSwing()`, `walk` footStep/stride/bob/gallop/crouch, `beanFace` eye dart/blink (`eyeDart`/`dart_seed`/`mood`/`angry`), aim/attack (`v_pose.x/y`, `heading`), hit flash/squash, death/corpse; compare production formulas/constants/order per frame. Identify concrete wrong formulas, missing channels, wrong signs/orientations, missing easing, missing per-brush effects.
- Check port code paths actually consume published `SnapMotion`/unit fields for all unit kinds (Soldier/Roman/Cavalry/Archer/Sniper/Grenadier/Flamethrower/Ninja/Boar/Ape/etc.), including weapon/arm transforms, draw order, layer rules, team colors.
- Watch for exact bugs causing characters to look/herky-jerky compared to official: foot sliding, wrong facing/flip, wrong shoulder/weapon angle, missing recoil, jitter, sway amplitude/phase mismatch, missing dart/blink, wrong size/scale across brush radius, duplicate transforms.
- Deliver ranked concrete fixable defects with file:line, bundle citation, expected visible change, deterministic test/capture plan, fail-on-old against `273a562`, estimates; distinguish known accepted approximations (vector primitives/unpublished channels) vs true defects. If clean, say so with evidence and identify remaining approximation limits. Flag prior report factual errors.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base committed main `273a562` + current uncommitted tree; do not touch production/tests/data/PARITY/assets/briefs/existing reports; write only `docs/reports/2026-12-22-unit-animation-fidelity-audit.md`.
- No commits/pushes/tags/PRs. `rg` never `grep`/`find`; `read` for files/bundle; no `python3`, `sed -n`, `tail` piped tests, `|| true`/bare `true`, `echo` separators, sleep loops, blocked `du`/`find`.
- Scope `rg`/`fd` to explicit paths; direct path/`--no-ignore` for gitignored `docs/research/`; never modify/commit it. No GUI launch/probe; no gate/test/build/background shell.
- Finish with report path and concise summary.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
