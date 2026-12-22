# Fix missing character overlays: sickly buboes and kindled visual

Implement the exact-bundle visual defects from `docs/reports/2026-12-22-character-visual-fidelity-audit-deep.md` (addendum) on branch `fix/perfection-pass` (base `273a562` plus uncommitted draw-drag jitter fix files; do not touch those files), without guessing.

## Verify first

- Read bundle `docs/research/assets/c3e6031.pretty.js` around `c3:22213` with `read` line ranges (never `sed`/`grep`) to verify the sickly/plague formula and exact `kindled` visual rendering (if any). Read current `src/sim/snapshot.php`/`snapshot.rs`/`snapshot_rebuild.rs`, `src/battle/field.rs`, `src/visuals/draw.rs`, `desc.rs`, `layers.rs`, `frame.rs`, `layer_rules.rs`, `src/visuals/skeleton.rs`/similar overlays. Flag any factual error in the deep audit (it had rough field names; verify actual `Unit::kindled`/`SnapUnit.plague` etc.).
- Implement `sickly` plague buboes matching bundle: hash cell grid `0.62`, hash constants, spot threshold `h.y>0.45`, radius `0.09+0.07*h.x`, dark colour `mix(brush*0.35, vec3(0.3,0.12,0.28),0.55)`, clipped/limited to body skin area as bundle does (`skin = 1 - smoothstep(0.14,0.24, length(c - v_color.rgb))`? verify what `c`/`v_color` mean in shader — if that is deformation coord not skin mask, map coordinates correctly). Use vector fills/polygons best-effort within Rune Shape; match spot placement/scale in unit-local coords. If exact mapping is ambiguous, stop and report exact blocker rather than invent wrong dots.
- Implement kindled visual only if bundle actually draws kindled units differently. Determine exact bundle state/channels (`u.kindled` vs fire particles/tint) and port what is exact. If bundle draw does not tint kindled bodies (e.g. burning/flames only come from other effects), report that plainly and do not invent a tint; if it does, publish missing snapshot field and draw exact overlay with tests.
- Keep all other visuals unchanged. No contact shadow/geometry changes here. Files <=200 lines (new helper modules encouraged); do not touch draw-drag jitter files, Cargo/vendor, reports/briefs (only new report), HUD report/crops. Do not reorder unrelated mod lines.

## Proof

- Deterministic tests (new <=200 module or existing with room, registered inside owning module or <=200 module): plague units draw buboes/extra geometry vs non-plague identical unit; controls unaffected; if kindled drawn, kindled changes geometry/tint vs non-kindled and non-kindled controls same. Execute fail-on-old: temporarily disable overlay, run targeted test red capture exact output, restore production byte-identically with sha256 before/after. Report exact evidence.
- Run foreground targeted visual/field tests + `cargo fmt --check`; no full gate/background shell/commits/pushes. State golden/determinism impact (draw-only should not move sim digest unless snapshot adds fields).
- Update PARITY wording only if needed (counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37). New report `docs/reports/2026-12-22-visual-overlays-fix.md` with bundle lines, production summary, tests, fail-on-old, exact `wc -l`, changed files, full gate left coordinator. If a blocker prevents exact implementation, stop after investigations and report it clearly.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
