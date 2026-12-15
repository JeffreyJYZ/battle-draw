# 2026-12-15 — the audio mixer: are our gates and levels the bundle's numbers?

## Why

`PARITY.md` row 79 records the audio mixer and gates as differing, citing `audio/mixer/play.rs:83-95`,
`gates.rs:143-159`, `names.rs:22-36` against the bundle's `c3:7205-7356`, `:7704-7729`, `:8150-…`. Sound cannot be
judged from a still, but a mixer is arithmetic: limiter thresholds, ducking, per-channel gains, gate conditions and
name mappings are numbers and rules that can be compared line by line. This session has found six rows whose
"sentence about our code plus citations" hid a real defect; the audio rows have never had that treatment.

## What to establish for row 79 (and row 80 where it overlaps)

1. **The bundle's mixer.** Read `c3:7205-7356`, `:7704-7729` and the `:8150` region: the master and bus gains, the
   limiter/compressor curve and threshold, how simultaneous plays are summed, any ducking or priority, the pan rules,
   and the max-voices behaviour. Quote constants with lines.
2. **Ours.** Read `play.rs`, `gates.rs`, `names.rs` and the mixer's limiter: the same constants and rules.
3. **The comparison.** For each part (master gain, limiter threshold/ratio, voice cap and stealing, distance
   attenuation curve, pan, gate conditions), say match, deliberate simplification, or mismatch — with both numbers.
   For any mismatch, say whether it is audible at default volume (e.g. a few dB in a quiet passage vs a limiter
   difference that only clips on large battles).
4. **Verdict.** Either a concrete fixable mismatch with the exact constant(s), or the measured reason each difference
   is inaudible/structural, with numbers.

## Rules

- **Read-only.** One report; no source edits, no new captures, **no `cargo` and no build** — a PR is in CI.
- Do not edit `PARITY.md`; propose row 79's (and any row-80) text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-audio-mixer-audit.md`: the bundle's constants and rules with lines, ours, the per-part
comparison with audibility notes, and the verdict.
