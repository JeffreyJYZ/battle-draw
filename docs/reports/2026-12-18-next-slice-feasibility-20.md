# 2026-12-18: twentieth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-20.md`. One tree, no worktree,
static/source analysis only. At audit: HEAD `1399e99` on `fix/strike-random-gates`, `origin/main`
`c8c88e4`, PR #177 OPEN with head `1399e99` (`gh pr view 177`). `c3` =
`docs/research/assets/c3e6031.pretty.js`. No source, test, data, PARITY, asset, brief or existing
report was edited; no gate, test suite, build, capture, commit, push, sleep or background shell.

## 0. Factual checks and errors found

1. Brief lines 3, 7, 11, 12 and 26 check out. `PARITY.md:11-18,22,222` still gives 124 rows,
   81 match / 36 differs / 1 missing / 6 invented; of the 37 differs-or-missing rows, 23 accepted
   divergence / 10 accepted by rule / 4 deliberate additions, Open none. No count or bucket may
   move. `rg -o 'Projectile \{' src | wc -l` gives 63, matching brief line 11.
2. **No factual error found in the brief or a cited prior report.** Feasibility-19 is not wrong at
   its own HEAD, but its rank-1 dispatch line is superseded: PR #177 (`1399e99`) landed that rank,
   and its "size-gated" false-comment finding is fixed in the current `arms_combat.rs:11-16`, which
   reads `random` and names the event draw. Its WaterShock caveat still stands.
3. Leads from brief line 11 were re-verified as infrastructure or unreachable: `Puff` has only
   Dust/Splash/Steam/Trail (`battle/effects/kinds.rs:10-26`), so wall Spark (`c3:6411-6418`,
   `:11249`) needs a new kind and draw arm; `rg -n 'deflects|wild|flinch' src` finds none of the
   three fields, so deflect (`c3:3501`, `:3531`, `:6300`), duck (`c3:24201-24203`) and the full
   `alight` field need state across the 63 `Projectile` literals; `Throw`, `Lightning` and
   `ChestBeat` still have no `Sfx` emitter (`audio/sfx.rs:10-81`, `audio/catalog.rs:91-127`).
4. **New bounded correctness mismatch: the `Shot` arm ignores the bundle's Sniper name row.**
   `c3:7453-7454` selects `shot-sniper` for a Sniper and `shot-rifle` otherwise; `c3:7206-7207`
   gives them different rows (`0.2645/2/4/0.08` vs `0.35/1/6/0.05`). `audio/route.rs:162` routes
   every `Shot` to `Preset::Shot` at the rifle row. `PARITY.md:131` already records the priority
   gap; unlike WaterShock, no rationale accepts it, so it is a plain bounded fix.

## 1. Assessment

A bounded, code-reachable slice remains, and it is not another gain fold: every reachable direct
arm now folds its bundle gain/rate (Bounce, BulletHit, Ricochet, Steam, HatOff, ArrowHit, small
Splash, Ui, Strike; `route.rs:164-171,179-220`). What remains in audio is name-row identity. The
Sniper shot is the smallest such case because the bundle's own switch names it by brush and the
difference is audible (priority 6 vs 4, volume 0.35 vs 0.2645, one start per 0.1 s vs two).
WaterShock's count-from-magnitude change is bounded but overrides a documented accepted choice,
so it is not justified without the owner's word. Rows 4/11/28/36/44/58/75/78 and the larger leads
stay accepted or infrastructure. Do not call this a byte-exact sound fix: every clip is a synthesis.

## 2. Ranked next three candidate slices

### 1. Route a Sniper's `Shot` to the bundle's `shot-sniper` row (recommended)

- Bundle: `c3:7453-7454` (`b === Sniper ? l("shot-sniper") : l("shot-rifle")`) and `c3:7207`
  (`v(0.35, 1, 6, 0.05)`); rifle stays `c3:7206` (`v(0.2645, 2, 4)`).
- Production: `audio/route.rs:158` already receives `who`; `:162` is
  `Shot => self.plays(Preset::Shot)`. Add `Voice::ShotSniper` to `audio/voice.rs:12-65` and
  `:70-90` (preset `Shot`, not empty), give it a row in `audio/names.rs:54,58-70,77-149,161-184`
  and a `gate()` arm at `:189-203`, and branch `Shot` on `who.brush == Brush::Sniper` to
  `Named::new(Layer::new(Voice::ShotSniper)).route(who)`. Non-Snipers keep `plays(Preset::Shot)`,
  `Key::Event(Shot)` and the rifle row.
- Reachability: `sim/attack_fire.rs:139-148` emits `Sfx::Launch` at size 1 with `who` from
  `sim/voices.rs:26-34`; `Brush::from_name("Sniper")` is `audio/source.rs:56`, and a Sniper has a
  magazine/projectile in `assets/data/unit-stats.json:4`. Risen bases resolve back through
  `risen_from` in the same helper.
- Live change: a Sniper's launch plays at priority 6, volume 0.35, jitter 0.05 and a one-start
  named window instead of priority 4, 0.2645, 0.08 and a shared rifle-window; the preset is still
  `Shot` and the layer count stays 1. Every other brush, all emitter sizes, sim RNG and the golden
  digest do not move.
- Tests: new `src/audio/tests/shot_sniper_row.rs`, wired at `audio/tests.rs:195`. Seed the mixer
  (`set_state(0)`, `set_recording(true)`), call `play_event_from(Event::Shot,
  Who::new(Brush::Sniper), 1.0, 0.5, 1.0, 0.0)`, then assert `started_voices()[0].voice.is_some()`,
  `live_priorities() == vec![6]` and gain in `0.35 * 0.85..=0.35 * 1.15`. Controls: `Who::NONE`,
  `Brush::Soldier`, `Brush::Grenadier` keep `voice.is_none()`, priority 4 and the 0.2645 band;
  `route.rs` still returns one `Preset::Shot` layer for each.
- Fail-on-old: **compiles against `1399e99`.** The test names no new symbol; `Event::Shot`,
  `Who::new`, `Mixer::play_event_from`, `started_voices`, `live_priorities` and `last_voice` exist.
  On old code the Sniper `voice.is_some()` and priority-6 assertions go red; all controls stay
  green. Do not name `Voice::ShotSniper` in the test or fail-on-old will not compile.
- PARITY: row 80 (`PARITY.md:131`) and its section-3 clone (`:187`) get wording only. No status,
  count or bucket moves.

### 2. Name rows for `BulletHit` and `Ricochet`

- Bundle: `c3:7208-7210` (`bullet-hit v(0.3,2,4)`, `ricochet v(0.12,1,1,0.15)`,
  `hit-solid v(0.15,2,2,0.12)`) and `c3:7455-7462`. All emitters pass `Who::NONE`
  (`projectile_step.rs:72-78,156-164`, `projectile_flame.rs:143-145`), so the reachable arms are
  `bullet-hit` and `hit-solid`; the prop/unknown branches are unreachable.
- Production: `route.rs:164-165` uses `Preset::Hit` (row `0.25/3/2/0.10`, `presets.rs:117-118`).
  Two named voices plus two `GATES` rows and a `Key::Event` to `Key::Voice` move are needed, so
  this is a larger version of rank 1. Live change: body hits at 0.3 volume/priority 4; ricochets
  at 0.15/priority 2 instead of 0.25/priority 3.
- Tests: new priority/gain assertions for both events; controls keep Shot, Bow, ArrowHit, HatOff
  and Bounce. Fail-on-old compiles against `1399e99` if the test avoids the new `Voice` variants.
  Queue after rank 1: both edit `route.rs`. It is not part of rank 1's job.

### 3. WaterShock count from magnitude (bounded but **not justified now**)

- Bundle: `c3:7468` `t = min(8, 3 + floor(n/8))`; `route.rs:172` passes `random`, and
  `shock.rs:45-49` derives 3..=8 from that draw. `shock.rs:15-22` records the deviation with a
  stated rationale, and `PARITY.md:140,188` accepts it.
- Code: `water_shock(size, random)` with `(3 + (size / 8.0) as usize).clamp(3, 8)`, keeping the
  Park–Miller seed from `random`. Tests to rewrite: `tests/shock.rs:19-47,53-70`,
  `tests/shock_emit.rs:78-83`, `route/layer.rs:193`, `tests/params.rs:136`. Fail-on-old can
  compile if assertions drive `Event::WaterShock.route(Who::NONE, n, random, 0.0)` rather than
  naming the new signature.
- Verdict: it changes the layer count of a common sound against an accepted, reasoned choice.
  Treat as owner-approved work, not a plain correctness fix; do not dispatch with rank 1.

No third plain correctness slice was found. If all three are declined, the cheapest larger phase
is the deflect/`wild` chain (`c3:3501,3531,6300`, state across 63 `Projectile` literals), then the
wall Spark puff (`c3:6411-6418,11249`, new `Puff` kind and draw arm); each needs its own brief.

## 3. Recommendation

Dispatch **rank 1 alone**, one lane, one job. One writer owns `audio/route.rs:162`,
`audio/voice.rs:12-90`, `audio/names.rs:54,58-70,77-149,161-203`, a new
`audio/tests/shot_sniper_row.rs`, `audio/tests.rs` (one `mod` line), and the two PARITY wording
lines. No second writer, no worktree, no emitter change, no new `Sfx`/`Preset`, no capture, no
route refactor for the pre-existing overage. Line-cap estimate: `route.rs` 240 -> ~244 (overage
unchanged in kind), `voice.rs` 113 -> ~115, `names.rs` 206 -> ~211 (overage unchanged in kind),
`tests.rs` 195 -> 197, new test about 45-60 lines. Proof before any completion claim: a pinned
red-then-green log with only the production files restored byte-identically for red, an unpiped
full gate log from the coordinator, and assertions that the Sniper emitter still passes size 1 and
`Who` from `sim/voices.rs`, non-Sniper `Shot` keys/gains, every other event's layer count, sim RNG
and the golden digest are unchanged.

## 4. Blockers and facts for the coordinator

- Confirm HEAD, branch and `git status --short` at dispatch. The shared tree carries
  `M docs/reports/2026-12-14-hud-pass.md` and `?? crops/` plus the untracked feasibility-20 brief;
  never revert them.
- PR #177 is still OPEN at `1399e99`; fail-on-old is pinned there, and the same change must land
  cleanly after the merge to `c8c88e4`. Do not assume the PR is merged.
- One lane runs no gate: targeted tests only, full gate by the coordinator. No GUI launch, no
  `--snap-state`, no capture in this slice.
- Keep ranks 2 and 3 out of this dispatch. Rank 2 also edits `route.rs`; rank 3 needs owner
  approval for overriding an accepted deviation.
- PARITY counts and buckets are fixed: 81 match / 36 differs / 1 missing / 6 invented, buckets
  23/10/4 and Open none. This slice changes wording only.
- No gate, test suite, build or capture was run in this audit; no completion claim is made.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-20.md`.
Summary: a bounded slice remains. The cheapest is routing a Sniper's `Shot` to the bundle's own
`shot-sniper` row (`c3:7207`, `:7453-7454`) via a named voice and row, with a fail-on-old test that
compiles against `1399e99`. Gain folds are exhausted; name rows are the remaining audio class.
WaterShock's count change is bounded but overrides an accepted choice, so it is not justified now.
No factual error was found in the brief; feasibility-19's dispatch line is superseded by PR #177.
