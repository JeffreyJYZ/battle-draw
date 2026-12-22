# Remaining visual and march gaps: verified blockers and record corrections

2026-12-23 · branch `fix/remaining-visual-march` · brief
`docs/briefs/2026-12-23-remaining-visual-march.md` · bundle
`docs/research/assets/c3e6031.pretty.js` (28233 lines)

One tree, no worktree. Every bundle line below was re-read at the cited line this
session; prior reports were checked against the bundle, not trusted. No sim or draw
behaviour changed, so there is no fail-on-old run and the golden digest is unchanged.
Doc-only corrections landed in `src/visuals/mood_marks.rs`,
`src/visuals/tests/mood_gaps.rs` and `PARITY.md`.

## 1. Daze unit-rotation wobble

**Status: blocked as an exact port; no code change.**

The bundle adds the daze wobble to the unit's own draw angle `Jt`:

- `:26169` `const Qt = Math.max(0, Math.min(1, (B[i] - 0.15) / 0.35));` (the published daze).
- `:26170` `if ((Qt > 0 && (Jt += 0.18 * Math.sin(9 * V + i) * Qt), B[i] > 0)) {`.
- `:26171-26172` the stun velocity tilt in the same block:
  `const t = u.vx[i] * wt; Jt += Math.max(-0.45, Math.min(0.45, t / 300)) * wt;`.
- `Jt` also carries the throw spin (`:26174`), `slipTilt` (`:26175`), `Jt += Bt`
  (`:26176`), the hit jolt (`:26199`), the Ant Hill zero (`:26200`) and the cough
  tilt (`:26204`), then `Y[he + 2] = Jt` (`:26249`).
- `V` is the world clock in seconds (`:26418` uses it as `sin(2.4 * V + ...)`), and
  `i` is the unit's array index.
- The rotation pivot is the unit position `a_pos`, not the body centre: the vertex
  shader does `p = a_corner * a_size; world = a_pos + vec2(p.x*c - p.y*s, p.x*s + p.y*c)`
  (`:22207`), so `Jt` turns the whole quad about the feet.

Production has no unit rotation channel: `Frame` holds `feet, r, mx, shear,
stretch, squash, duck` (`src/visuals/frame.rs:24-40`) and `Frame::at`
(`:107-115`) applies shear, stretch, duck, squash, the facing mirror and the feet
only. `Part::turn` (`:183-191`) is a per-layer transform about a layer pivot, not
the unit angle. `Motion` (`src/visuals/motion.rs:63-135`) has no lean or turn
field, and nothing carries the bundle's unit index `i` (the Giant's `dart_seed` is
`(0.618034 * index) % 1`, not the index).

A daze-only rotation would therefore be one term of a composite `Jt`, and its
phase would need an index no channel publishes. Porting the whole `Jt` needs the
jolt/slip/cough springs, throw spin and barrel/gator overrides, which is not a
bounded change. The previous blocker stands and is exact.

## 2. Beast-specific daze eye branches

**Status: blocked; no code change.**

The only beast daze eye branch is the Snake's. Exact code in the snake block
(`:22213`), with `SNAKE_EYE = 0.27` and `SNAKE_EYE_AT = vec2(0.22, -0.2)`:

```glsl
float dazed = v_pose.w;
...
vec2 e = pu - SNAKE_EYE_AT;
if (v_pose.z > 0.5) {
  paint(hd, sdSegment(e, vec2(-0.22, 0.02), vec2(0.22, 0.02)) - 0.05, INK, aq);
} else {
  inked(hd, sdCircle(e, SNAKE_EYE), vec3(0.98, 0.97, 0.93), inkW * 0.6, aq);
  float white = sdCircle(e, SNAKE_EYE) + inkW * 0.6;
  if (dazed > 0.2) {
    vec2 sq = rot(e, u_time * 6.0);
    paint(hd, max(abs(length(sq) - SNAKE_EYE * 0.5) - 0.04, white), INK, aq);
    paint(hd, max(sdCircle(sq - vec2(SNAKE_EYE * 0.2, 0.0), 0.05), white), INK, aq);
  } else { ...pupil and glint... }
  ...lid...
}
```

Two facts the brief's wording glosses over: the shut line tests `v_pose.z`, which
is the published daze `Qt` (`:26291`), while the spinning rings test `dazed =
v_pose.w`, which is `z.signature` (`:26292`), not the daze channel. `dazed > 0.2`
appears exactly twice in the shader, both in this snake block (the eye and its
stars), so no other beast has a daze eye branch.

Production: the Snake's active layers carry `eye.disc`, `eye.glint` and
`eye.pupil` tags (`assets/data/unit-geometry.json`, brush 14), and the daze face
only handles `eye`/`rider.eye` and `pupil`/`rider.pupil`
(`src/visuals/daze_face.rs:78`, `:96`; `src/visuals/draw.rs:106-116`). The
signature channel is not published for a Snake (`SnapMotion::raise` is the Mage's,
`src/sim/snapshot_motion.rs:93-95`). The ring and dot are procedural SDFs, not
extracted layers. The shut line is also not a clean overlay: the shader draws it
in its head-local `pu` frame, where the eye is at `SNAKE_EYE_AT` x `0.22`, while
the drawn `eye.disc` circle is centred at x `-1.280` (bbox `-1.5488..-1.0112` by
`-0.4688..0.0688`, radius `0.2688`); the disc is a circle, so it hides any
rotation between the frames, and the segment cannot be placed exactly from the
layer geometry. Ported: nothing. Recorded as a blocker.

## 3. Ape lying mood offset

**Status: already exact; the brief's premise is a factual error. No behaviour
change; one comment corrected.**

The Ape's call is `moodMarks(acc, g, vec2(1.0, mix(0.25, 1.15, lying)), 0.0,
pose.z, aa)` (`:22213`). `lying` is `v_spring.y` (`lying = v_spring.y`, same
line), and `v_spring` is the fourth pose texel. The bundle writes it at
`:26412`:

```
(Y[he + 21] = 0),
```

unconditionally, for every unit. `Y[he + 20]` is `this.sway[i] * wt` (the port's
`v_spring.x`), `Y[he + 22]` the waterline and `Y[he + 23]` the swimming depth, so
`v_spring.y` really is the shader's `lying` and it is always 0. There is no
lying/vertical spring state to publish: `mix(0.25, 1.15, 0) = 0.25`, which is
exactly what `head_offset` returns for the Ape (`src/visuals/mood_marks.rs:91`).
The old comment said the channel was "not published", implying a live value was
missed; it now records the `:26412` write.

## 4. Heard-march audio and the Roman footstep skip

**Status: blocked (recorded audio assets absent); no code change.**

- Beds `amb-march` (volume 0.191) and `amb-march-crowd` (0.166, rate 0.94) at
  `:7341` and `:7348`.
- The Roman footstep skip: `if (this.marchHeard && u.type[i] === h.e.Roman && g
  >= 0 && 1 === l.marching[g] && 0 === l.charging[g]) continue;` (`:8417-8424`).
- The heard count `A` (the brief's `:8628-8639` is the threshold block; the count
  is `:8613-8627`): living Romans in marching, non-charging cohorts.
- `marchHeard = A >= 4 && amb-march buffer length > 0`, then the two beds at
  `A >= 4` and `A >= 11` (`:8628-8639`).

Production synthesises no march voice: `src/audio` has no `amb-march` name, and
`src/audio/voice.rs:123-124` lists only `amb-water`/`amb-gallop` among the ambient
families. With no `amb-march` buffer, `marchHeard` can never be true, so the
footstep skip cannot apply. This is an accepted audio divergence, not a missing
sim rule; porting the skip alone would silence Roman steps where the bundle does
not.

## 5. `contactSince` group-contact reactions

**Status: blocked (broad AI movement); no code change.**

- `contactSince` is a per-group `Float32Array` (`:2732`, `:2778`), zero-initialised
  (a `Float32Array`, so not `1/0`; `:2822` sets `contactAge[g] = 1/0`, a different
  field) and set only by `reportContact(g, x, y, time)`:
  `this.contactAge[g] > 2 && (this.contactSince[g] = n);` (`:2851`), called from
  the brain at `:6088` with the target position and `t.time`. `contactAge` ages in
  `groups.update` (`:2917`); `contactSince` does not age.
- Readers: the movement helper `m` (`:11849-11878`, used at `:12937`) and the
  holds-ground Alert reaction (`:12918-12936`), which compares
  `time - contactSince[g] >= reactTime[i]` and `contactAge[g] < contactMemory`.

Production has `contact_age`, `contact_x/y`, `in_contact` on `Cohort`
(`src/sim/world.rs:95-117`) but no contact time, no `intel_since` and no
`contact_memory`. `react_time` and `tick_reaction` exist (`src/sim/ai.rs:86-102`,
called `src/sim/step.rs:215`), and Advance/Engage movement walks the real target
through standoff and flock (`src/sim/step_move.rs:121-165`), not the contact point.
Filling this needs the contact/intel/velocity goal law in the shared movement path
plus a re-keyed holds-ground reaction, which changes broad AI movement and the
golden, not a bounded gap. `src/sim/formation_wheel.rs:50-51` is accurate.

## 6. PARITY sweep

Corrected with evidence:

- Section 7: `v_spring.y` is annotated "the shader's `lying`, written `0` for
  every unit at `c3:26412`, so nothing changes".
- Section 9: the Ape sentence now says its standing 0.25 is exact because
  `v_spring.y` is written 0, not because a variable is unpublished. The Mage
  staff sentence, superseded later in the same section, now points at the two
  Mage reports. The Roman formation paragraph gets a note that the current
  golden is `0x148fa57c4e25376f` (`src/sim/determinism_tests.rs:93`), as the
  later final-sweep reports also record; its `0x1f0ee02892c57583` figure no
  longer matches the tree.

Other records re-checked and found current: the daze report's `Jt` blocker, the
remaining-divergences report's `contactSince`, march and `nav.direction`
sections, and the stampAt/Mage records. One correction to the remaining-divergences
report (not editable): it says `contactSince` starts at infinity citing `:2822`,
but `:2822` is `contactAge[g] = 1/0`; `contactSince` is a zero-filled
`Float32Array`.

## Tests and checks

No behaviour changed, so no new test and no fail-on-old run is claimed. Targeted
runs, raw:

```
cargo fmt --check          (no output, exit 0)

cargo test --lib mood
running 6 tests
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1921 filtered out; finished in 0.01s

cargo test --lib determinism
running 2 tests
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1925 filtered out; finished in 0.02s

cargo test --lib daze
running 9 tests
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1918 filtered out; finished in 0.00s

cargo test --lib visuals::tests::layers
test result: ok. 169 passed; 0 failed; 3 ignored; 0 measured; 1755 filtered out; finished in 0.11s

cargo clippy --all-targets
    Finished `dev` profile [optimized + debuginfo] target(s) in 2.38s
```

## Fail-on-old

None: no behaviour changed, only comments and PARITY prose. sha256 after the
edits:

```
e0c04103684395882dba3b40fcd71971f3580b894035d354b67ac1672554aab0  PARITY.md
cafd6cf7f7eb74e4f5de5340930bbb9381e0cb69da931c7f44a6471367c88ca2  src/visuals/mood_marks.rs
bf4571a733932159c96571a2cf2ed48270cbfa1134a7b545399a85f9546100a2  src/visuals/tests/mood_gaps.rs
```

## Golden

Unchanged: `cargo test --lib determinism` passed both tests, including
`sim::determinism_tests::golden_trajectory_is_the_same_on_every_platform`, against
`GOLDEN = 0x148f_a57c_4e25_376f` (`src/sim/determinism_tests.rs:93`). Nothing was
re-recorded.

## File sizes

```
309 PARITY.md
145 src/visuals/mood_marks.rs
108 src/visuals/tests/mood_gaps.rs
```

## Changed files

- `src/visuals/mood_marks.rs` (comment only)
- `src/visuals/tests/mood_gaps.rs` (comment only)
- `PARITY.md` (sections 7 and 9 prose)
- `docs/reports/2026-12-23-remaining-visual-march.md` (new, this report)

## Remaining blockers

1. Daze wobble: no unit rotation channel; `Jt` is composite; phase needs unit index `i`.
2. Beast daze eye: rings need the unpublished Snake signature (`v_pose.w`); the
   shut line's `pu` frame is not the drawn layer frame.
3. Ape lying: none; `v_spring.y` is always 0.
4. Heard march: no `amb-march`/`amb-march-crowd` audio voices, so `marchHeard`
   never becomes true.
5. `contactSince`: no contact time/memory and the consumers are the bundle's
   shared movement helper and holds-ground reaction.

The full gate (`scripts/gate.sh`) was not run here, per the brief; it is left to
the coordinator.
