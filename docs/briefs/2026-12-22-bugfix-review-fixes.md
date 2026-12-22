# Fix spawn/canvas/overlay review findings

Implement findings 4-6, 8 (coverage for them), and 9 docs fixes from `docs/reports/2026-12-22-bugfix-diff-review.md` on the current uncommitted tree (do not revert unrelated fixes; formation review lane may be done by dispatch time).

## Required fixes (verify bundle via `read` line ranges)

1. **Correlated stroke RNG streams**: `stroke_seed` first-point-only makes distinct strokes sharing first point/width/brush/spacing get identical RNG sequences, unlike bundle sequential/global `J.paint` (`c3:8803-8858`). Find a prefix-stable seed scheme that distinguishes distinct strokes without moving prior stamps on append: e.g. per-segment seed keyed on first point + segment index/anchor plus stable stroke identity if Stroke has an id; or seed each stamp by its anchor/segment deterministic hash; verify prefix stability and that two different strokes sharing a start differ. Preserve completed-stroke determinism/golden behavior honestly; update `spawn_prefix_tests.rs` with curved/width/brush/spacing cases, two same-start strokes differ, append keeps earlier stamps. If a real design limitation remains, report exact divergence; fix what is possible.
2. **Plague overlay mask/compositing**: `src/visuals/sickly.rs` paints opaque buboes without skin mask/alpha, covering eyes/outline/non-body pixels. Verify bundle `sickly` formula (`c3:22213`): `skin = 1 - smoothstep(0.14,0.24,length(c - v_color.rgb))`, alpha mix `mix(acc.rgb, dark*acc.a, a)`. Implement closest vector approximation that does not paint over non-body/outline/eyes (e.g. clip spots to body skin layer/geometry or composite alpha/mask; reuse existing body layer/color-mask path if available) and explain approximation accurately. Extend `sickly_overlay.rs` test asserting outline/eyes/background unchanged in addition to extra buboe fills; fail-on-old.
3. **Canvas cache key**: include active palette/canvas color in key (or invalidate on theme change), fix stale doc comment about pointer identity; add test that palette change invalidates and identical content reuses cache. Keep behavior exact.
4. **Docs/report accuracy**: update `docs/reports/2026-12-22-draw-drag-jitter-fix.md` to disclose correlated-stream divergence if any remains and exact tests/wc; update `docs/reports/2026-12-22-visual-overlays-fix.md` with mask/compositing divergence/approximation; update `docs/reports/2026-12-22-roman-formation-fix.md` stale counts and stray `EOF` if still present; PARITY wording only (counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37). Fix determinism golden attribution comment if still ambiguous across uncommitted features (explain formation + spawn combined).
5. Keep changed/new files <=200 lines (split helpers/tests); no unrelated mod reorder, Cargo/vendor, existing briefs (new report file allowed), HUD report/crops.

## Proof

- Foreground targeted tests (`spawn`/prefix, visuals/sickly, canvas/editor, determinism as relevant) + `cargo fmt --check`; execute fail-on-old for main fixes (temporarily restore old seed/mask/cache key, targeted red exact output, restore byte-identically sha256 before/after). No full gate/background/commits.
- New report `docs/reports/2026-12-22-bugfix-review-fixes.md` with bundle lines, fixes/approximations, tests, fail-on-old, golden result, exact `wc -l`, changed files, full gate left coordinator.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
