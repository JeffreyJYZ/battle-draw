# 2026-12-18: twenty-first residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-21.md`. One tree, no worktree.
Static/source analysis only; no source, test, data, PARITY, asset, brief or existing report was
edited. No gate, test, build, capture, commit, push, sleep, polling loop or background shell.

## 0. Factual checks and errors found

1. **Brief line 3 is stale about CI and HEAD.** PR #178 is `MERGED` as merge `34a2f29` (`gh pr view
   178`); its head is `8558a02` and `c8d4844` is the merge's first parent, all as named in the
   brief. `git rev-parse HEAD^{tree}` and `8558a02^{tree}` are both `3b8bbd1`, so the production
   tree is correctly pinned, but HEAD is the merge commit, not the PR head, and no CI is running.
   Current branch `post-178`; status shows `M docs/reports/2026-12-14-hud-pass.md` and `?? crops/`
   plus the untracked brief. None was touched.
2. **No factual error found in feasibility-20 or the Sniper implementation report.** Their bundle
   lines, code paths, counts and fail-on-old recipes still check out. Feasibility-20's "What remains
   in audio is name-row identity" is true but its three-candidate survey is incomplete: it ranked
   Sniper, BulletHit/Ricochet and WaterShock, and missed the reachable name rows on `Bounce`,
   `Raise`, `Teleport`, `Flop`, `ArrowHit` and `HatOff`. Its rank-1 line is fully superseded by PR
   #178, which landed the Sniper row.
3. Leads from brief line 11 re-verified as infrastructure or unreachable: `Puff` has only
   Dust/Splash/Steam/Trail (`src/battle/effects/kinds.rs:11-26`), so wall Spark (`c3:6411-6418`,
   `:11249`) needs a new kind and draw arm. `rg -o 'Projectile \{' src` still gives 63, and `rg` finds
   no `deflect`, `wild` or `flinch` field, so deflect (`c3:3501`, `:3531`, `:6300`) and duck
   (`:24201-24203`) need state on all 63 literals. The full `alight` field and arrow kindled arm
   are the same 63-literal change. WaterShock's count stays from the ring draw (`route.rs:179`,
   `route/shock.rs:15-22,45-49`) against `c3:7468`; `PARITY.md:140` accepts it with a stated
   rationale, so changing it is not justified as a plain correctness fix.
4. PARITY counts confirmed unchanged: `PARITY.md:11-18,22,222` gives 124 rows, 81 match / 36
   differs / 1 missing / 6 invented; of the 37 differs-or-missing rows, buckets are 23 accepted
   divergence / 10 accepted by rule / 4 deliberate addition, Open none. Rows 4, 11, 28, 36, 44, 58,
   75 and 78 stay accepted or test-only.
5. **Rule slip in this audit:** one shell call ended in a bare `true` (after an invalid `head -0`).
   It did no work and changed nothing, but it violated the brief's shell rule; recorded here rather
   than hidden.

## 1. Assessment

A bounded, code-reachable slice remains. Every reachable direct arm now folds its bundle gain/rate
(`route.rs:171-178,186-227`), and the Sniper name row landed as PR #178. What is left is the
per-name *row* on direct arms whose bundle sound name is not the preset's representative. The
cheapest is `grenade-bounce`: the bank is non-empty (`AUDIO.md:76,101`; `place-mine` aliases it at
`c3:7312`), the arm has one emitter (`sim/projectile_expire.rs:19-27`) and no brush branch, and no
existing test pins its `Key` or unnamed identity. Bundle `v(0.1215, 2, 2, 0.1)` at `c3:7224` is
currently voiced at the Arrow representative `0.2 / priority 3 / window 2 / jitter 0.08`
(`presets.rs:135-136`, `mixer.rs:126-139`), about +4.3 dB and one priority step loud.

`Raise`/`Teleport`, `BulletHit`, `Flop`, `ArrowHit` and `HatOff` have the same class of row
mismatch. `ArrowHit` and `HatOff` are slightly dearer because tests pin `Key::Event`
(`tests/arrowhit_gain.rs:23`, `tests/hatoff_gain_delay.rs:31-32`) and would need those assertions
rewritten; `Flop` reaches only the toss path (`sim/toss.rs:131-138`). Big `Splash`, `IceCrack`,
`IceBreak`, `Slip`, `Tongue`, `TreeUproot`, `Descend` and `ChestBeat` are unreachable here: every
`Sfx::Splash` emitter is size 0.35/0.6/0.7 (`terrain_peel.rs:28`, `attack.rs:106`,
`projectile_arrow.rs:28`, `water_life.rs:33`) and none of the other `Sfx` values is emitted.

## 2. Ranked next three candidate slices

### 1. Voice `Bounce` on its own `grenade-bounce` row (recommended)

- Bundle: `c3:7224` `grenade-bounce: v(0.1215, 2, 2, 0.1)`; `:7497-7498`
  `l("grenade-bounce", 0.25 + 0.75 * min(1, n))`. `v()` order is volume / max / priority / jitter
  (`:7194-7203`), so row = volume 0.1215, max window 2, priority 2, jitter 0.1.
- Production: `route.rs:178` is `Bounce => self.plays_with(Preset::Arrow, 0.25 + 0.75 * size.min(1.0), 1.0)`.
  Add `Voice::GrenadeBounce` to `voice.rs:12-67` mapped to `Preset::Arrow` at `:72-93` and not in
  `empty()` (`:100-115`); add `Id::GrenadeBounce`, `Rows::GRENADE_BOUNCE`, a no-budget `GATES` row
  and the `gate()` arm in `names.rs:54,58-71,81-159,171-218` (COUNT 12 -> 13); make `:178`
  `Named::new(Layer::new(Voice::GrenadeBounce).gain(0.25 + 0.75 * size.min(1.0))).route(who)`.
- Reachability: `sim/projectile_expire.rs:19-27` emits `Sfx::Bounce` with Who::NONE at size
  `scale * min(1, speed/200)`; `catalog.rs:100` maps it to `Event::Bounce`. Bank non-empty.
- Live change: a wall or ground rebound starts at priority 2 and base gain 0.1215 times the existing
  fold (n = 0.76 -> fold 0.82) with jitter 0.1, instead of priority 3 and base 0.2 with jitter
  0.08; preset, gain law, rate 1, delay 0, layer count and both max-window 2 stay. No sim RNG,
  emitter magnitude, other event or digest moves.
- Tests: new `src/audio/tests/bounce_name_row.rs`, wired at `tests.rs:197`. Seed mixer (`set_state(0)`,
  `set_recording(true)`), call `play_event_from(Event::Bounce, Who::NONE, 0.76, 0.5, 1.0, 0.0)`,
  assert `started_voices()[0].voice.is_some()`, one layer, `live_priorities() == vec![2]`, gain in
  `0.1215 * 0.82 * 0.85..=0.1215 * 0.82 * 1.15`; controls `Bow`, `ArrowHit`, `HatOff` and
  `BulletHit` keep their current voice/gain/preset. `tests/route.rs:127-147` and
  `tests/hatoff_gain_delay.rs:68-70` keep their gain folds untouched.
- Fail-on-old: **compiles against `8558a02`.** The test names no new symbol; `Event::Bounce`,
  `Mixer`, `play_event_from`, `started_voices`, `live_priorities` and `last_voice` exist. On old code
  `voice.is_some()`, priority 2 and the gain band go red; the controls stay green. Do not name
  `Voice::GrenadeBounce` or `Id::GrenadeBounce` in the test.
- PARITY: row 80 wording only (`PARITY.md:131`, `:187`). No status, count or bucket moves.

### 2. Name `Raise` and `Teleport` on their own rows

- Bundle: `c3:7217` `raise: v(0.25, 1, 7, 0.04)`; `:7218` `teleport: v(0.3, 2, 6, 0.08)`;
  `:7556-7559` names them from the switch. Production `route.rs:183` lumps them with `Spell` on
  `Preset::Spell` (`0.3 / priority 5 / window 1 / jitter 0.08`, `presets.rs:156-157`).
- Reach: `sim/necromancer.rs:98` emits `Sfx::Raise` at 1.0; `necromancer_seek.rs:97` emits
  `Sfx::Teleport` at 1.0; `catalog.rs:116-117` maps both. Two named voices, two rows, no budget.
  `tests/coverage.rs:243-245` still passes because both keep `Preset::Spell`.
- Live change: Raise plays 1.6 dB quieter at priority 7 and jitter 0.04; Teleport keeps 0.3 but
  priority 6 and a 2-start window. Fail-on-old compiles if the test uses only `Event::Raise` /
  `Event::Teleport`, `Who::NONE`, mixer reads and the row bands. Same four files as rank 1, so
  queue it after rank 1 lands.

### 3. Name `BulletHit` on `bullet-hit` (feasibility-20's old rank 2, minus Ricochet)

- Bundle: `c3:7208` `bullet-hit: v(0.3, 2, 4)`; `:7455-7458` names it for a non-prop body. Production
  `route.rs:171` folds the bundle gain on the unnamed `Preset::Hit` arm (`0.25 / 3 / 2 / 0.10`).
- Reach: `sim/projectile_step.rs:161-164` and `projectile_flame.rs:145-148` emit `Sfx::Impact` with
  `Who::NONE`, so `T(e)` is false and `bullet-hit` is the live name. `tests/route.rs:150-189` and
  `tests/coverage.rs:233` keep their gain/preset assertions with the new voice mapped to `Preset::Hit`.
- Live change: body hits play ~1.6 dB louder at priority 4 and jitter 0.08; gain fold, rate, delay,
  layer count and every other arm stay. Fail-on-old compiles with no new symbol in the test. Queue
  after rank 1 (same files). Ricochet stays deferred because its bank name is empty upstream.

## 3. Recommendation

Dispatch **rank 1 alone**, one lane, one job. One writer owns `src/audio/route.rs:178`,
`src/audio/voice.rs`, `src/audio/names.rs`, a new `src/audio/tests/bounce_name_row.rs`, one `mod`
line in `src/audio/tests.rs`, and the two PARITY wording lines. No second writer, no worktree, no
emitter, `Sfx`, `Preset` or gain-law change, no capture, no RNG change. Line-cap estimate:
`route.rs` 247 -> ~248 (already over 200), `voice.rs` 116 -> ~118, `names.rs` 219 -> ~225 (already
over 200), `tests.rs` 197 -> 199, new test 50-65 lines. Proof before any completion claim: pinned
red-then-green log with only `route.rs`, `voice.rs` and `names.rs` restored byte-identically for red,
an unpiped full gate log from the coordinator, and assertions that the emitter still passes size
`scale * min(1, speed/200)` and Who::NONE, the gain fold stays `0.25 + 0.75 * min(1, n)`, every
other event's layer count/key/gain, sim RNG and the golden digest are unchanged.

## 4. Blockers and facts for the coordinator

- Confirm HEAD, branch and `git status --short` at dispatch. `post-178` at `34a2f29`; never revert
  the HUD report edit, `crops/` or the brief.
- PR #178 is merged; there is no CI run to wait for. The fail-on-old pin is the PR head `8558a02`,
  whose tree equals HEAD's. Do not treat the brief's "CI runs" wording as a live gate.
- One lane runs no gate: targeted tests only, full gate and CI watch by the coordinator. No GUI
  launch, `--snap-state`, capture or background shell in this slice.
- Keep ranks 2 and 3 out of this dispatch: all three edit `route.rs`, `voice.rs`, `names.rs`,
  `tests.rs` and the same two PARITY lines, so serialise them.
- PARITY counts and buckets are fixed: 124 rows, 81 match / 36 differs / 1 missing / 6 invented;
  buckets 23/10/4 with Open none. This slice changes wording only.
- WaterShock, Spark, deflect, duck and full `alight` stay deferred; they need owner approval or
  infrastructure, not a bounded lane. No gate, test suite, build or capture was run in this audit;
  no completion claim is made.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-21.md`.
Summary: a bounded slice remains. The cheapest is naming `Bounce` on the bundle's `grenade-bounce`
row (`c3:7224`, `:7497-7498`, `AUDIO.md:76`) via `route.rs:178` plus one voice, one row and a
fail-on-old test that compiles against `8558a02`. Sniper PR #178 is merged, so the brief's CI claim
is stale; feasibility-20's name-row survey was incomplete but not wrong at its own HEAD.
