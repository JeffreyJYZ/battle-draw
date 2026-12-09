# Brief: audio mixer invariants

## Goal

Break `src/audio/` without a window or a real device, driving the mixer through its test backend.

## Cases

- Every routed event name in the catalog: fire it, render a block, and assert no panic, a bounded voice count, finite samples, and the expected gate, layer and pan change.
- Mixing extremes: thousands of simultaneous voices, every voice on one sample, all voices panned hard left then hard right, mute toggled mid-block.
- Signal range: samples never NaN or infinite, never beyond full scale after the master stage, and a burst does not clip past the limiter.
- Gates: a gated name is silent while its gate is closed and audible when open, in both orders (fire then gate, gate then fire).
- Filter and pan: extreme cutoff and pan values stay finite and in range.
- Voice stealing: at the cap a new voice replaces the oldest without corrupting the mix.
- Silence: with nothing firing, the block is exactly silent, all zeros, with no dither or DC offset.

## Scope

Fix real defects: NaN, clipping past the limiter, a voice that never frees, a mute that does not silence. Report perceptual choices instead of changing them.

New test files under `src/audio/tests/`, wired from `src/audio/tests.rs`, owned by this lane. Fast and deterministic.

## Report

Coverage, every defect with evidence, final test counts.