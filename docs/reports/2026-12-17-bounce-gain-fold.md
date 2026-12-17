# 2026-12-17: Bounce sound gain fold

Implementation of `docs/briefs/2026-12-17-bounce-gain-fold.md`, the rank-1 slice from
`docs/reports/2026-12-17-next-slice-feasibility-16.md`. One tree, no worktree, no commit or push.
The full gate was **not** run; it is left to the coordinator in the main session.

Working checkout: branch `fix/bounce-gain-fold`, HEAD `1ed7320` (docs-only feasibility-16 commit
on top of the #172 squash merge `d290ee7`). `3902e63` is the pre-merge PR #172 head. The old
`src/audio/route.rs` bytes are byte-identical on both: `shasum -a 256` of
`git show 3902e63:src/audio/route.rs` and `git show HEAD:src/audio/route.rs` both give
`6c4dc32070beb8983288611d19085ae8513dafd4e28bd7818ee3185165f8f6bc`, so the fail-on-old below
compiles against the exact `3902e63` source even though the branch head moved.

## 0. Factual errors found in the brief and feasibility report

1. **Brief line 13 is stale about branch state.** It says branch `fix/bounce-gain-fold` "will be
   created from the merged #172 base when ready" and that current source is `3902e63`. The branch
   already existed and checked out at `1ed7320` when the lane started. Because the one extra commit
   is docs-only and the route bytes match (above), the implementation and fail-on-old are unaffected.
2. **Feasibility report line 65 names the wrong wiring site.** It says `src/audio/tests/route.rs`
   is "already wired at `src/audio/tests.rs`, no `mod.rs` edit". The file is wired at
   `src/audio.rs:419-420` as `#[path = "audio/tests/route.rs"] mod route_tests;`;
   `src/audio/tests.rs` declares other modules and has no `route` entry. Substance ("already wired",
   no edit needed) is correct, citation is not.
3. **Feasibility report §0.3 locates the stale wording imprecisely.** It attributes the
   "existing preset/gain choice (row 80)" wording to `docs/reports/2026-12-17-grenade-bounce-sound.md`
   §0.5; the live copy that matters is in `PARITY.md` section 3 row 4's bucket text
   ("the acoustic preset and its `0.25 + 0.75*n` bank gain are the port's existing Arrow preset").
   That sentence is corrected here. The report's own §2 candidate-1 wording ("row 4's §3 sentence")
   is the accurate one.
4. **Feasibility report §0.5 is correct about row 80's stale reason.** Row 80 said no `Sfx` reaches
   hat-off; `Sfx::HatOff` does (`src/sim/bullet_hat_knock.rs`, `src/audio/catalog.rs`). Corrected in
   both the row and its bucket while preserving the recorded Arrow family choice.
5. **Line-count estimates check out.** `route.rs` really was 225 lines at HEAD and is 227 after the
   fix; `tests/route.rs` was 121 and is 145; `projectile_expire.rs` was 138 and is 139. The report's
   "one-line gain arm takes it to 227" undercounts the added explanatory comment by one line, but
   the final number it predicts (227) is the one measured.

## 1. Production change

- `src/audio/route.rs:163-165`: `Bounce` leaves the `Bow | BowDraw | ArrowHit | Throw | HatOff`
  gain-1 `plays` arm and gets its own arm,
  `Bounce => self.plays_with(Preset::Arrow, 0.25 + 0.75 * size.min(1.0), 1.0),`.
  `Layer::of_event` still keys the voice under `Key::Event(Bounce)`, so the limiter key, preset,
  bank gating and audibility do not move; `plays_with` (`route.rs:150-152`) is the helper the other
  direct arms already use. No new state, no RNG draw, no mixer change.
- `src/sim/projectile_expire.rs:16-18`: the comment that claimed routing already folds the gain
  now names the fold site explicitly, so a reader cannot mistake emission for the construction-time
  fold. No sim code changed.
- Bundle authority: `docs/research/assets/c3e6031.pretty.js:7497-7498`,
  `case f.d.Bounce: return [l("grenade-bounce", 0.25 + 0.75 * Math.min(1, n))]`; `l` sets `gain`
  from its second argument (`:7422-7438`), rate and delay default to 1 and 0. `size` at `Event::route`
  is the reference's `n` (`src/audio/mixer/play.rs:43-55`, `:108`), and the mixer applies
  `Layer::gain` once at `:108`. The ring still stores the raw magnitude (`0.76` wall, `0.5` ground):
  no sim test or emitted size was touched.
- Grenade bounce emits, `Ricochet`, deflect, wall Spark, `wild`, `flinchAt`/duck, `HatOff`, `Bow`,
  `BowDraw`, `ArrowHit`, `Throw` and every landed slice are unchanged.

## 2. Tests

New deterministic module-level test `audio::route_tests::bounce_folds_the_bundle_size_gain`
in `src/audio/tests/route.rs:123-145`. It reads `Event::Bounce.route(Who::NONE, n, 0.0, 0.0)
.voices()[0].gain` directly, never the jittered mixer gain. It pins `n=0 -> 0.25`,
`n=0.5 -> 0.625`, `n=0.76 -> 0.82` (tolerance `1e-6` for the f32 rounding), `n=2 -> 1.0` (clamp),
and the controls that `ArrowHit`, `HatOff` and `Bow` stay at gain 1 on `Preset::Arrow`; Bounce stays
audible with one Arrow layer. No assertion was relaxed and no existing test was edited except the
appended function.

Targeted runs (`cargo test --lib`, each with its own filter, logs read in full with no piped
`tail`). These checks ran in one background shell sequence; that was a lane-process error, not a
verification result: lanes should use foreground targeted checks only, so the sequence is recorded
here as run rather than repeated.

| Filter | Result |
|---|---|
| `bounce_folds_the_bundle_size_gain` (fixed) | `1 passed; 0 failed` |
| `route_tests` | `7 passed; 0 failed` |
| `route_battle` | `2 passed; 0 failed` |
| `coverage` | `12 passed; 0 failed` |
| `grenade_bounce_sound` | `5 passed; 0 failed` |
| `no_allocation_after_startup` | `1 passed; 0 failed` |

`cargo fmt` ran, then `cargo fmt --check` exited 0 with an empty log. No gate or `scripts/gate.sh`
was run by this lane.

## 3. Fail-on-old evidence

The fixed `route.rs` was copied aside, its SHA-256 recorded, then the file was replaced with
`git show HEAD:src/audio/route.rs` (the `3902e63` bytes, verified above). The new test was run
against that old route, then the fixed file was copied back and its SHA-256 compared again.

- Old-route result: exit 101,
  `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1654 filtered out`.
- Exact failure:
  `thread 'audio::route_tests::bounce_folds_the_bundle_size_gain' (59354666) panicked at src/audio/tests/route.rs:128:5:`
  / `assertion \`left == right\` failed` / `  left: 1.0` / ` right: 0.25`.
- Only Bounce gain went red; no control assertion was involved, and all five targeted control
  suites above ran and passed on the fixed tree.
- Restore proof: `shasum -a 256 src/audio/route.rs` read
  `29b969719a13dce9054855dc0e02ea5eed0bf4f80ea785ac697be5a26747916e` both before and after the
  red run. `rg -n 'Bounce =>|Bow \| BowDraw|gain fold belongs'` in the final tree confirms the
  fixed arm and corrected comment are present. No reverted production was left behind.

## 4. PARITY wording and counts

- Section 1: added a dated paragraph recording the fold, its live effect (wall n=0.76 now gain 0.82
  instead of 1), and that no row, count or bucket moved.
- Section 2 row 80: added `grenade-bounce` to the folded-arm list with `route.rs` and
  `c3:7497-7498`; replaced the stale "four inert ... no `Sfx` reaches them" reason with a true
  split (three inert choices, hat-off reachable but keeping Arrow, its own bundle gain/delay at
  `c3:7496` a separate slice). Status stays `differs` (accepted divergence).
- Section 3 row 80 bucket: added the Bounce fold and the corrected hat-off reason, status and bucket
  unchanged.
- Section 3 row 4 bucket: replaced the stale "acoustic preset and its `0.25+0.75*n` bank gain are
  the port's existing Arrow preset" sentence with the accurate record: the Arrow family choice
  stays, the gain is now folded on the route arm. Bucket stays accepted divergence.
- Scripted count check rerun after the edits with the two `awk` commands from
  `docs/reports/2026-12-16-record-consistency.md:69-70`:
  124 rows, `81 match / 36 differs / 1 missing / 6 invented`; buckets
  `23 accepted divergence / 10 accepted by the rule / 4 deliberate addition`, open 0
  (`23+10+4 = 37 = 36 differs + 1 missing`). No status, count or bucket moved.

## 5. Performance and line caps

- The change adds one `min` and one multiply/divide-free linear combine at route construction, the
  same shape as the existing Splash, IceBreak, Explosion and Land folds. No allocation, no mixer or
  gate change, no extra RNG draw, no per-frame work. `no_allocation_after_startup` passes on the
  final tree. No benchmark was run and no timing claim is made.
- `wc -l` on the final tree: `src/audio/route.rs` 227 (was 225; one arm plus one explanatory
  comment), `src/audio/tests/route.rs` 145 (was 121), `src/sim/projectile_expire.rs` 139 (was 138).
  `route.rs` remains over the repo's 200-line cap, a pre-existing condition the report required us
  not to refactor in this slice; the other two edited files stay under 200.

## 6. Files changed by this lane

- `src/audio/route.rs` (production arm)
- `src/sim/projectile_expire.rs` (comment correction)
- `src/audio/tests/route.rs` (new deterministic test)
- `PARITY.md` (section 1 paragraph, row 80, section 3 rows 4 and 80)
- `docs/reports/2026-12-17-bounce-gain-fold.md` (this report)

Not touched: `docs/reports/2026-12-14-hud-pass.md` and `crops/` (another lane's work, already
present as untracked/modified when this lane started), the brief, the feasibility report, prior
reports, and all unrelated source files. No commit, tag, push or PR was made.

Full gate is left to the coordinator in the main session; this lane did not run it.
