# 2026-12-18: twenty-fifth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-25.md`. One tree, no worktree. Static/source analysis only. No production file, test, data, PARITY, asset, brief or existing report edited. No gate, test, build, capture, commit, push, sleep, polling loop or background shell was run.

## 0. Factual checks and errors found

1. Brief line 3 checks out. `git log -1` is `4f8c132 fix: add remaining reachable bundle audio name rows` on branch `fix/remaining-name-rows`; `HEAD^{tree}` matches `4f8c132`. `gh pr view 182` gives `state=OPEN`, `headRefOid=4f8c132…`, `mergeCommit=null`; `gh pr checks 182` shows Linux `pending`, macOS `skipping` (run `50215979588`). Brief line 7 is correct: `src/audio/names.rs:54` has `COUNT = 32`, with the eleven rows from feasibility-24 at `:248-324`, `:380-401`, `:431-441`.
2. PARITY counts unchanged and brief line 28 correct. `PARITY.md:11-18,22,48,52,54` gives 124 rows, 81 match / 36 differs / 1 missing / 6 invented; of 37 differs-or-missing, 23 accepted divergence / 10 accepted by the rule / 4 deliberate additions, Open none. Rows 4, 11, 28, 36, 44, 58, 75, 78 stay `differs` in their accepted buckets (`:224-228`). Every candidate below is wording-only in row 80.
3. **Factual error in feasibility-24 line 10 and line 36.** It says the three `hit-solid` arms are reached with `Who::NONE` and that "three route arms and the limiter key must change". Bundle `T(e)` (`c3:7409-7414`) requires `t >= 0 && c.c[t].prop`, so `Who::NONE` (`source.rs:117-122`, `e = -1`) takes the false branch. The `hit-solid` arms at `c3:7457` (BulletHit, `T(e)`) and `c3:7527` (ArrowHit, `T(e)`) are unreachable here: every live Impact and ArrowHit emitter passes `Who::NONE` (`projectile_step.rs:163-164`, `projectile_arrow.rs:80-90,100-106,113-126`, `projectile_expire.rs:85-86`). Only `c3:7461` (Ricochet, `e < 0`) is live, via `projectile_step.rs:72-78` and `:156-164` and `projectile_flame.rs:141-143`. One route arm changes, not three. Its routing-class (1b) classification stands.
4. Stale numbers in feasibility-24 lines 45 and 70: it quoted `names.rs` at 324 lines, but current `names.rs` is 445 lines after PR #182. The `mod` table is in `src/audio.rs:450-476`, not a file named `src/audio/audio.rs`; `audio.rs:472` is indeed `mod cheetah_zombie_spear_rows`, so its wiring anchor is still valid.
5. Brief line 13 leads re-verified. `rg -o 'Projectile \{' src --glob '*.rs' | wc -l` is 63; no `deflect` or `flinchAt` field exists in `src`; `Puff::ALL` has Dust/Splash/Steam/Trail only (`battle/effects/kinds.rs:11-26`); `shock.rs:17-22` confirms the accepted WaterShock count deviation.

## 1. Assessment: four reachable routing/key fixes remain

No simple name row remains. All 32 gated rows are in `names.rs`; all 27 preset representatives match (`presets.rs:116-247`). The four residual fixes are direct arms that name a bundle sound but carry `Key::Event` with a preset representative instead. Each bundle name has a non-empty bank (`AUDIO.md:74-79`: `hit-solid` 3, `flop` 2, `arrow-hit` 1, `hat-off` 1), so each change is audible. All four need the same shape: a new `Voice` variant and preset arm (`voice.rs`), one gate row plus five `names.rs` blocks (COUNT, `Id`, `Rows`, `GATES`, `Voice::gate()`), one route-arm change, and a mixer-level fail-on-old test.

| Name / bundle line | Own row (vol/max/prio/jitter) | Current port behavior | Live delta |
|---|---|---|---|
| `flop` `c3:7283`, named `c3:7688` | `0.18/1/1/0.15` | `route.rs:229` `plays_with(Thud, 0.8, 1)`, `Key::Event(Flop)`, Thud rep `0.20/3/4/0.10` (`presets.rs:123-124`) | -0.9 dB, priority 4 to 1, window 6 to 2 starts/0.1 s, jitter 0.10 to 0.15. Gain 0.8 and rate 1 stay |
| `arrow-hit` `c3:7213`, named `c3:7528` | `0.16/2/2/0.12` | `route.rs:176` `plays_with(Arrow, min(1,n+0.3), 1)`, `Key::Event(ArrowHit)`, Arrow rep `0.20/2/3/0.08` (`presets.rs:135-136`) | -1.9 dB, priority 3 to 2, jitter 0.08 to 0.12, key Event to Voice. Size gain, rate, delay stay |
| `hat-off` `c3:7233`, named `c3:7496` | `0.22/2/4/0.15` | `route.rs:178` `delay::delayed(HatOff, Arrow, min(1.2,0.6+0.4n), 0.08)` (`delay.rs:13-15`), `Key::Event(HatOff)`, Arrow rep `0.20/2/3/0.08` | +0.8 dB, priority 3 to 4, jitter 0.08 to 0.15, key Event to Voice. Gain fold and 0.08 s delay stay |
| `hit-solid` `c3:7210`, named `c3:7461` only | `0.15/2/2/0.12` | `route.rs:174` `plays_with(Hit, min(1,n+0.2), 1)`, `Key::Event(Ricochet)`, Hit rep `0.25/2/3/0.10` (`presets.rs:117-118`) | -4.4 dB, priority 3 to 2, jitter 0.10 to 0.12, key Event to Voice on wall and shield Ricochets only |

All four emitters are live: `Sfx::Flop` from a Piranha landing on dry ground (`toss.rs:130-138`); `Sfx::ArrowHit` from body, prop and dry-landing paths (`projectile_arrow.rs:84,101,117`, `projectile_step.rs:159`, `projectile_expire.rs:86`); `Sfx::HatOff` from hat knock and blast (`bullet_hat_knock.rs:27-28`, `explosion.rs:186-187`); `Sfx::Ricochet` from wall and shield steps. No sim RNG, voice bank, emitter size or layer count moves.

No other bounded mismatch was found. Each remaining lead needs state the port does not carry: oil field and crack/speed/footstep grip (row 28), peel velocity and flying-hat pool (row 58), separate `face`/`heading` (row 28), unpublished pose channels (rows 35-36), live corpse meat ramp (row 44), underfoot ratio and `nt` filters (row 11), full projectile `alight` bool and arrow kindled arm (row 4), Spark puff kind (`kinds.rs:5-9`), deflect on 63 `Projectile` literals, a `flinchAt` render consumer, and the accepted WaterShock count. A bounded slice remains, but it is audio routing, not sim/data/motion.

## 2. Ranked next three candidate slices

### 1. Give `flop` its own gate row (recommended)

- Bundle: `c3:7283` `v(0.18, 1, 1, 0.15)`, no budget; named at `c3:7688` `l("flop", 0.8)`.
- Production: `src/audio/voice.rs` (`Voice::Flop` variant and `Flop => Preset::Thud` in `preset()`, `:79-101`); `src/audio/names.rs` (`COUNT` 32 to 33 at `:54`, `Id` at `:58-91`, `Rows::FLOP` at `:101-325`, `gated(Rows::FLOP, None, false, false)` at `:337-402`, `Flop => Id::Flop` at `:407-443`); `src/audio/route.rs:229` to `Named::new(Layer::new(Voice::Flop).gain(0.8)).route(who)`. No `delay.rs`, preset, sim or RNG change.
- Live change: a Piranha landing on dry ground starts at priority 1, gain `0.8 * 0.18` base and jitter 0.15, with a 2-start/0.1 s window, instead of Thud's priority 4, `0.8 * 0.20`, jitter 0.10 and 6-start window. Family stays Thud; rate 1 and gain fold 0.8 stay.
- Tests: new `src/audio/tests/flop_name_row.rs`, wired by one `#[cfg(test)] #[path = "audio/tests/flop_name_row.rs"] mod flop_name_row;` after `src/audio.rs:476`. Drive `Event::Flop.route(Who::new(Brush::Piranha), 0.35, 0.0, 0.0)` through `Mixer::set_state(0)` and assert the started voice is named, priority 1, gain inside `0.8 * 0.18 * [0.85,1.15]`, rate 1, preset Thud and key `Key::Voice(_)`. Controls: `Event::Death` and `Event::Land` keep Thud and their own rows (`params.rs:36-42,103-118`, `coverage.rs:235-236`); no assertion is weakened or deleted.
- Fail-on-old: **compiles against `4f8c132`.** The test names no `Id`, `Gate`, `Rows` or `Voice::Flop` symbol; it uses `voice.is_some()` and `matches!(key, Key::Voice(_))`. On old code the layer is unnamed with priority 4, so only the new assertions go red; every control stays green. Red restores `names.rs`, `voice.rs` and `route.rs` byte-identically.

### 2. Give `arrow-hit` its own gate row

- Bundle: `c3:7213` `v(0.16, 2, 2, 0.12)`, no budget; named at `c3:7528`.
- Production: same five `names.rs` blocks, `Voice::ArrowHit` and `ArrowHit => Preset::Arrow` in `voice.rs`, and `route.rs:176` to a named `Layer::new(Voice::ArrowHit).gain(min(1,n+0.3))`. `tests/arrowhit_gain.rs:23` pins `Key::Event(Event::ArrowHit)` and `:22` pins the preset; `:14-26` pins the gain fold, rate and delay.
- Live change: every live ArrowHit starts at priority 2, volume 0.16 and jitter 0.12 instead of 3/0.20/0.08. The `min(1, n+0.3)` fold and Arrow family stay.
- Tests: new `tests/arrowhit_name_row.rs` asserting named, priority 2 and `0.16 * fold * [0.85,1.15]` across n = 0, 0.5, 1, 1.5; update the stale key line in `arrowhit_gain.rs:23` to assert `voice.is_some()` and `matches!(key, Key::Voice(_))`, keeping all gain/rate/delay assertions. Fail-on-old **compiles against `4f8c132`** (no new symbol named); red is the named/priority assertions. Serialize after rank 1 (same `names.rs` and `COUNT`).

### 3. Give `hat-off` its own gate row

- Bundle: `c3:7233` `v(0.22, 2, 4, 0.15)`, no budget; named at `c3:7496`.
- Production: same five `names.rs` blocks, `Voice::HatOff` and `HatOff => Preset::Arrow` in `voice.rs`, and `route.rs:178` to `Layer::new(Voice::HatOff).gain(min(1.2,0.6+0.4n)).delay(0.08)`. `delay::delayed` (`delay.rs:13-15`, wired at `route.rs:23`) has this one caller, so the edit must also either extend that helper to take a named voice or drop `mod delay;` and `delay.rs` together, leaving no dead module. `tests/hatoff_gain_delay.rs:30-34` pins `Key::Event(HatOff)`; `:49-56` pins the real mixer start offset; `:17-35` pins the gain fold and delay.
- Live change: a knocked-off hat starts at priority 4, volume 0.22 and jitter 0.15 instead of 3/0.20/0.08. The gain fold, 0.08 s offset, Arrow family and pool slot stay.
- Tests: new `tests/hatoff_name_row.rs` asserting named, priority 4 and `0.22 * fold * [0.85,1.15]`; keep the existing gain/delay and mixer-wait tests; update only the stale key line to the generic named-key form. Fail-on-old **compiles against `4f8c132`**; red is the named/priority assertions. Serialize after ranks 1-2.

`hit-solid` is the same edit and ranks fourth: `route.rs:174`, `Voice::HitSolid` with `HitSolid => Preset::Hit`, `Rows::HIT_SOLID` `0.15/2/2/0.12`, and only the Ricochet branch (`c3:7461`). Its control `tests/name_rows_spell_hit.rs:75-77` asserts `ric.voice.is_none()` and must be re-pointed with the `c3:7461` citation; the non-prop BulletHit control at `:50-58` and preset control at `:68-69` stay. Fail-on-old compiles with the generic named-key form. Its -4.4 dB priority flip is the largest audible win but it is the only one whose old-behaviour control must change, so it is deferred behind the three cleaner rows.

## 3. Recommendation

Dispatch **rank 1 alone**: one lane, one job, one writer. Ownership: `src/audio/names.rs`, `src/audio/voice.rs`, `src/audio/route.rs` (only `:229`), new `src/audio/tests/flop_name_row.rs`, one `mod` after `src/audio.rs:476`, and the row-80 wording line in `PARITY.md:54`. No second writer, no worktree, no `delay.rs`, `arms*.rs`, preset, sim, emitter, RNG, capture or `--snap-state`. Line-cap estimate: `names.rs` 445 to about 456, `voice.rs` 124 to 126, `route.rs` stays 255, new test about 45 lines, `src/audio.rs` 476 to 479. Both edited tables already exceed the 200-line house cap, so this slice adds only the minimum blocks. Proof before any completion claim: a pinned red-then-green log in which only the three production files are restored byte-identically for red; an unpiped full gate log from the coordinator; and assertions that the Piranha landing keeps one layer, Preset::Thud, gain 0.8, rate 1, no delay and no sim RNG spend, and that Death, Land and every other direct arm stay unchanged.

## 4. Blockers and facts for the coordinator

- Confirm HEAD, branch and `git status --short` at dispatch. HEAD is PR #182's tip and that PR is still OPEN with Linux pending; branch from freshly merged `main` after it lands. Working tree carries `M docs/reports/2026-12-14-hud-pass.md`, `?? crops/` and this brief; never revert them.
- One lane runs no gate: targeted tests only; full gate and CI watch belong to the coordinator. Every CI mention carries its run URL.
- Ranks 1-4 all edit `names.rs`, `voice.rs` and the same PARITY line, so serialize them. A different-file lane may run beside rank 1 only with a disjoint file set. Rank 3 additionally owns `route/delay.rs` and the `mod delay;` line in `route.rs`; do not leave the helper orphaned.
- Keep Spark, deflect, duck, full `alight`, WaterShock, the two unreachable `T(e)` `hit-solid` arms, rows 4/11/28/36/44/58/75/78 and the 94 silent or absent names out of this dispatch.
- All audio rows and PARITY wording remain "accepted divergence"; no status, count or bucket moves are justified by a name or key fix. No gate, test, build or capture was run here.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-25.md`.
Summary: one bounded slice remains, and the cheapest is `flop`. `c3:7283` gives `v(0.18,1,1,0.15)` but `route.rs:229` plays an unnamed Thud representative at `0.20/3/4/0.10`; add one named voice and gate row with a fail-on-old test that compiles against `4f8c132`. Feasibility-24's `hit-solid` claim is wrong: only the `e < 0` Ricochet arm is reachable, not three `T(e)` arms.
