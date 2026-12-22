# Unit geometry and character art diff audit (read-only)

User reports characters are "so not perfect compared to real game". Do a concrete geometry/art correctness audit on branch `fix/perfection-pass` (base `273a562` plus uncommitted fixes; do not touch files). Compare `assets/data/unit-geometry.json`, `tools/geom/gen.ts` (and any generated source), `src/visuals/*.rs` layer rendering against bundle shader `c3:22213` (`docs/research/assets/c3e6031.pretty.js`, read via `read` line ranges; never `sed`/`grep`) and available reference screens `docs/research/screens/`.

## Required findings

- For each of 29 brushes, check the generated geometry/kit: primitives present (body, feet, face/eyes, helmet/hat/headgear, arms/weapons, cape/robe/bandolier/sash, tails/wings/horns, special shapes), local coordinates, radii/widths, colors/palette, layer order, and outline/ink handling versus the shader's SDF constants. Focus on visibly wrong items (wrong weapon side/size/angle, missing or extra parts, wrong hat, mis-scaled eye/body, wrong color) rather than acceptable vector-vs-shader approximations.
- Check `tools/geom/gen.ts` transcriptions and whether `unit-geometry.json` is generated/current; cite exact bundle lines and geometry keys. Check runtime layer positions/rotations/poses in `src/visuals/*` that could misplace or miss shapes (arms, weapons, harpoon, bow, rifle, shield, roman crest, cavalry horse/hat, etc.).
- Check colors: `src/data.rs` brush colors vs bundle look tables (`c3` look color/palette), team tint, ink/outline, skin/fur/beak/etc.; identify exact color mismatches that a player sees.
- Check character animation/pose differences that make characters feel off: walk stride/foot step, aim/attack pose, recoil, shield/block pose, death/corpse, blink/eye dart, bounce/squash; distinguish missing bundle channels vs concrete bugs in port formula.
- Deliver ranked concrete fixes (exact file:line, bundle lines, expected visible change, estimate, deterministic tests/capture plan, fail-on-old against `273a562`). State clean areas and accepted approximations. Flag factual errors in prior reports.

## Rules

- Work in `/Users/jyz/dev/apps/battle-draw`, one tree, no worktree. Base merged main `273a562` + current uncommitted tree; do not touch production/tests/data/PARITY/assets/briefs/existing reports; write only `docs/reports/2026-12-22-unit-geometry-diff-audit.md`.
- No commits/pushes/tags/PRs. `rg` never `grep`/`find`; `read` for files/bundle; no `python3`, `sed -n`, `tail` piped tests, `|| true`/bare `true`, `echo` separators, sleep loops, blocked `du`/`find`.
- Scope `rg`/`fd` to explicit paths; direct path/`--no-ignore` for gitignored `docs/research/`; never modify/commit it. No GUI launch/probe; no gate/test/build/background shell.
- Finish with report path and concise summary.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
