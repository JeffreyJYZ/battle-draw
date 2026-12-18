# 2026-12-18: ice-crack and ice-break voice names

## Production summary

Named `IceCrack`/`IceBreak` voices following the Slip/Splash/Steam pattern. No sim, RNG, bank, preset family, gain/rate fold, delay, layer count, or digest change.

- `src/audio/voice.rs`: added `Voice::IceCrack`, `Voice::IceBreak`; both `Preset::Splash`; neither empty.
- `src/audio/names.rs`: `Id::IceCrack`, `Id::IceBreak`; `COUNT` 39 -> 41; `Rows::ICE_CRACK` (0.2, 4, 2, 0.08) and `Rows::ICE_BREAK` (0.4, 8, 2, 0.08); two `gated(..., None, false, false)` entries; `Voice::gate()` arms.
- `src/audio/route.rs`: two arms now `Named::new(Layer::new(Voice::IceCrack/IceBreak)...)` preserving gain/rate folds.
- `src/audio.rs`: registered `ice_name_row` test module.

## Bundle lines

- `c3:7304` `ice-crack v(0.2,2,4)`; `c3:7305` `ice-break v(0.4,2,8)`.
- Arms `c3:7485-7488`: IceCrack gain 1.2/0.8 vs 0.9/1.1; IceBreak `min(1.4, 0.8+0.2n)` + `R(n)`.
- Bank indices `c3:11635-11636` (33/34). Jitter default 0.08.

## Foreground tests

`cargo test --lib ice_name_row`: 6 passed, 0 failed. Existing audio tests green (targeted run).

## Fail-on-old evidence

Temporarily restored old `plays_with` arms in `route.rs` (checksum before `5fb8b1f9491dc41fbc6cee427416a8c9b3c822717ce66294cf0d1e346c6c3265`). Result: 4 failed, 2 passed. Failures:

- `ice_break_names_its_own_row_and_voice` panic `IceBreak has no named voice` (line 49).
- `ice_crack_names_its_own_row_and_voice` panic `IceCrack has no named voice` (line 20).
- `ice_crack_starts_at_its_own_priority_and_gain` assertion `IceCrack kept wrong priority` (line 78).
- `ice_break_starts_at_its_own_priority_and_gain` assertion `IceBreak kept wrong priority` (line 93).

Restored production byte-identically; checksum after `5fb8b1f9491dc41fbc6cee427416a8c9b3c822717ce66294cf0d1e346c6c3265`. Re-run: 6 passed.

## PARITY wording

Rows 4, 52, 80 stay `differs`. Wording updated only; counts/buckets unchanged: 124 rows, 81 match / 36 differs / 1 missing / 6 invented; buckets 23/10/4 = 37.

## Line caps

- `src/audio/voice.rs`: 140 lines.
- `src/audio/names.rs`: 524 -> 560 lines (repo allows large files here).
- `src/audio/route.rs`: 282 lines.
- `src/audio/tests/ice_name_row.rs`: 109 lines (<=200).

## Full gate

Left to coordinator; not run here.