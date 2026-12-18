# Duck eye-close renderer layer

## Bundle lines
- `c3:22213` `beanFace`: `closed = daze > 0.2 ? 0.0 : hacking ? 1.0 : sickly ? max(shut, 0.5) : shut`; `if (closed > 0.75)` paints horizontal ink segment `c - vec2(rr*0.9,0)` to `c + vec2(rr*0.9,0)`, width `0.065*s`, colour INK, `continue`; else `h *= 1.0 - closed`.
- `c3:24198-24207`: duck factor (`shut`).
- `shut = duck`; no production daze/hacking/sickly state equivalents, so `closed = duck.clamp(0,1)` only.

## Production summary
- `src/visuals/draw.rs`: eye layers (`eye`, `rider.eye`, `eye.*`) skipped when closed > 0.75, with horizontal INK segment appended per loop (0.13*r width); otherwise eye vertical coords scaled by `1 - closed` around loop centroid via `layer_path`/`dragon::layer_path`/`leg_path` new `eye_scale` param.
- `src/visuals/frame.rs`, `legs.rs`, `dragon_warp.rs`, `silhouette.rs`, `skeleton.rs`: threaded `eye_scale`.
- No daze/hacking/sickly states invented.

## Foreground tests
- `cargo test --lib duck_eye`: 4 passed (melee closes, below threshold scales, non-melee unchanged, expired unchanged).
- `cargo fmt` / `cargo fmt --check`: clean.

## Fail-on-old
- Temporarily removed eye-close wiring (skip + scale), ran `melee_unit_eye_closes_in_window`: FAILED `eye white still drawn when closed`.
- Restored `src/visuals/draw.rs` byte-identically: sha256 `9fadff87d8373466a73965ac9091f428ba6e8f3ade33b5dde3538fca6cf0d3e0`.

## Golden/RNG
- No RNG changes; draw order unchanged except closed-eye skip. Golden digest impact none expected.

## Capture
- Coordinator-only (no GUI launch).

## PARITY
- Row 4 wording updated to ported; counts unchanged: 124 rows, 81/36/1/6, buckets 23/10/4 = 37.

## Changed files
- src/visuals/draw.rs
- src/visuals/eye_close.rs (new)
- src/visuals/frame.rs
- src/visuals/legs.rs
- src/visuals/dragon_warp.rs
- src/visuals/silhouette.rs
- src/visuals/skeleton.rs
- src/visuals/mod.rs
- src/visuals/tests/layers.rs
- src/visuals/tests/duck_eye.rs (new)
- src/visuals/tests.rs
- PARITY.md
- docs/reports/2026-12-18-duck-eye-close.md

## Line caps (wc -l)
- src/visuals/draw.rs: 192
- src/visuals/eye_close.rs: 41
- src/visuals/frame.rs: 200
- src/visuals/legs.rs: 130
- src/visuals/dragon_warp.rs: 135
- src/visuals/silhouette.rs: 188
- src/visuals/skeleton.rs: 151
- src/visuals/mod.rs: 155
- src/visuals/tests/layers.rs: 84
- src/visuals/tests/duck_eye.rs: 84
- src/visuals/tests.rs: 137