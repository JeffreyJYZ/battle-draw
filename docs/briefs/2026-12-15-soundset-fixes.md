# 2026-12-15 — the sound set's three wrong families and the direct-arm gain loss

## Why

The sound-set audit (docs/reports/2026-12-15-sound-set-audit.md) found three audible family contradictions and one
systematic loss:

1. **`gator-hiss` is voiced by Roar**, a 680 ms falling growl, where the reference is a hiss.
2. **`scream` sits on the grunt row**: 6.8 dB quiet, priority 3 instead of 6, 158 ms.
3. **`lightning-water` / `lightning` are voiced by the spell chime**, though the bundle's own index says their source
   is `lightning`.
4. **Direct-preset arms drop the arm gain and `R(n)` rate.** A reachable peel splash at size 0.35 plays gain 1 and
   rate 1 against the bundle's 0.61 and 1.25 — the same class of error as the mixer's double size fold, but in route
   construction instead of playback.

Four further family choices are inert today (no `Sfx` reaches `chest-beat`, `dragon-land`, `hat-off`, `bow-draw`);
record them in row 80 rather than churn them.

## What to change

1. Move each wrong name to the family the reference's index gives it, with the arm's gain/rate/delay where the table
   has them: `gator-hiss` to a hiss-family preset; `scream` to its own row with the bundle's priority (6) and level
   (the audited +6.8 dB); `lightning-water`/`lightning` sourced from `lightning`, not the spell chime.
2. **Fold the arm gain and `R(n)` rate into direct-preset arms at construction**, the same way size is folded, so a
   direct route cannot lose them. Keep the mixer's product rule: volume × gain × attenuation × jitter.
3. Update row 80 in both tables with the audit's text: the three fixes, the four inert family choices, and what
   remains unrecoverable (mp3 timbre/duration from a filename-only index).

## Proof

- A test per corrected name: preset family, gain, rate, priority, expected level (the old mapping fails each).
- A test that a direct-preset route carries its arm gain and rate: the peel splash at size 0.35 renders at gain 0.61,
  rate 1.25 (from the bundle's `l(...)`), not 1/1.
- The inert four: one test that no `Sfx` currently maps through them (so the record's claim is pinned), or a note if
  a test cannot know.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-soundset-gate.log`;
  report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/audio/catalog.rs`, `presets.rs`, `names.rs`, `src/audio/route/*.rs`, their test modules, and
  `PARITY.md` row 80. Do **not** touch the mixer's core files, `src/ui/**`, `src/editor/**` or `src/visuals/**`.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`,
  no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`.

## Report

`docs/reports/2026-12-15-soundset-fixes.md`: each corrected name with before/after family and numbers, the direct-arm
fold, the tests, the four inert entries, and the row.
