# 2026-12-18: twenty-third residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-18-next-slice-feasibility-23.md`. One tree, no worktree.
Static/source analysis only. No source, test, data, PARITY, asset, brief or existing report edited.
No gate, test, build, capture, commit, push, sleep, polling loop or background shell was run.

## 0. Factual checks and errors found

1. Brief line 3 checks out. `git log -1` gives `e7bed80 fix: Boar Ignite gain and Boar/Rat named
   rows`; `gh pr view 180` gives `state=OPEN`, `headRefOid=e7bed80…`, no merge commit. `gh pr checks
   180` shows `Build and test (Linux) IN_PROGRESS`, macOS `SKIPPED`, so "PR #180 CI runs" is live
   but only the Linux job gates. `git status --short` shows `M docs/reports/2026-12-14-hud-pass.md`,
   `?? crops/`, `?? docs/briefs/…23.md`. None was touched. Main is `8ade039` as stated.
2. Feasibility-22's three ranks are all landed in `e7bed80` (`git show --stat e7bed80`): the
   `boar-hit` Ignite gain 1.1, and the `boar-hit` / `rat-bite` name rows. Its "dispatch rank 1
   alone" and §2 are superseded. No error in its bundle lines or fail-on-old recipe at its HEAD.
   Feasibility-21's three ranks are PR #179 (`8ade039`), also landed.
3. **Factual error in a prior report.** `docs/reports/2026-12-15-sound-set-audit.md:164` claims
   Hurt's `boar-hit`, `cheetah-hit` and `giant-hit` are `OK` because "all three gate rows are exact
   (`names.rs:99-104`, `:168-169`)". `cheetah-hit` has never had a gate row: `git log -S
   'CheetahHit' -- src/audio/names.rs` is empty, both `cbdc298` and `711c64d^` gate only
   `GiantHit`, and current `src/audio/names.rs:58-77` has no `CheetahHit` variant. False then and
   now; it hid the cheapest remaining slice.
4. Feasibility-22 §1 lines 41-44 call `boar-hit` and `rat-bite` "the cheapest audible examples"
   of preset-representative voicing. It omitted `cheetah-hit` (`c3:7231`), whose bundle row is
   byte-identical to `boar-hit` (`c3:7230`) and whose `Voice` variant already exists. Incomplete,
   not wrong at its own HEAD. No other factual error found in feasibility-20/21/22.
5. Brief line 13 leads re-verified. `rg -o 'Projectile \{' src | wc -l` is 63; `rg 'deflect|wild|
   flinch' src` finds no field (one test name contains `flinches`,
   `bullet_near_miss_tests.rs:150`), so deflect/duck/full-`alight` need state on all 63 literals.
   `Puff::ALL` has only Dust, Splash, Steam, Trail (`battle/effects/kinds.rs:11-26`), so wall Spark
   needs a new kind and draw arm. WaterShock stays accepted (`PARITY.md:191`).
6. PARITY counts unchanged: `PARITY.md:11-18,22,48` gives 124 rows, 81 match / 36 differs / 1 missing / 6 invented; of 37 differs-or-missing, 23 accepted divergence / 10 accepted by rule / 4 deliberate additions, Open none. Every candidate is wording-only in PARITY.

## 1. Assessment

A bounded slice remains, the exact twin of the fix that just landed. Exhaustive audit of the bundle table (`c3:7205-7356`, arms `c3:7419-7698`) against `voice.rs`, `presets.rs`, `names.rs`, `route.rs` and the three arm modules: 109 names, 85 non-empty (`AUDIO.md:63-85`), 27 presets (`presets.rs:49`), 18 gated names (`names.rs:54`). Every `l(...)` gain, rate, delay and gate literal
in the switch now matches production; the only `l` gain fixed in the last wave was `boar-hit` 1.1
(`c3:7548`, `arms.rs:116`). What remains is name-row identity.

`mixer.rs:128-139` reads a layer's own row only when `Voice::gate()` returns an `Id`; otherwise it
reads its preset's representative. Thirteen reachable named voices still use that representative:
`cheetah-hit`, `zombie-bite`, `spear`, `cheetah-bite`, `snake-bite`, `snake-snap`, `club`,
`ape-smash`, `boar`, `horse`, `gorilla`, `gator`, `zombie`. Three reachable events are unnamed and
carry a different row from their bundle name: `Flop` (`c3:7283`), `ArrowHit` (`c3:7213`) and
`HatOff` (`c3:7233`); these need a new `Voice` plus a test-visible `Key` change. Unreachable or
silent names (`splash-big`, `ice-*`, `tongue`, `slip`, `tree-uproot`, `chest-beat`, `bow-draw`,
`throw`, `shuriken-throw`, `grenade-pin`, `hit-solid`, `thunder`, empty banks) are not candidates:
no `Sfx` reaches their arm (`sfx.rs:10-81`, `catalog.rs:91-127`), or the bank has no samples. Big
`Splash` is unreachable because every `Sfx::Splash` emitter is size 0.35-0.7, never `> 1.2`.

The cheapest fix is `cheetah-hit`: `c3:7231` `v(0.2,2,3,0.08)`, identical to `boar-hit` at
`:7230`, named by the same `Hurt` arm (`:7511`), selected at `arms.rs:63-64`, and voiced at Roar's
`0.5/10/1/0.05` (`presets.rs:151-153`, `voice.rs:84-85`) because it is ungated. Its bank is
non-empty (`AUDIO.md:82`) and `Sfx::Hurt` is emitted from the victim's brush (`voices.rs:44-52`), so
a live Cheetah reaches the arm.

## 2. Ranked next three candidate slices

### 1. Give `cheetah-hit` its own gate row (recommended)

- Bundle: `c3:7231` `cheetah-hit: v(0.2, 2, 3, 0.08)`, no budget; named at `:7511`. `v()` order
  is volume / max / priority / jitter (`:7194-7203`), so row = volume 0.2, window 2, priority 3,
  jitter 0.08.
- Production: `src/audio/names.rs` only - `COUNT` 18 -> 19 (`:54`), `Id::CheetahHit` (`:58-77`),
  `Rows::CHEETAH_HIT` (`:84-210`), `gated(Rows::CHEETAH_HIT, None, false, false)` in `GATES`
  (`:222-259`) and one arm in `Voice::gate()` (`:261-287`). No change to `voice.rs`, `route.rs`,
  `arms.rs`, `presets.rs`, sim, emitter or RNG.
- Live change: a Cheetah's hurt call starts at priority 3, volume 0.2, a two-start 0.1 s window
  and jitter 0.08 instead of priority 10, volume 0.5, one start and jitter 0.05 (-8.0 dB). The
  `min(1.2, 0.7+2n)` size fold (`arms.rs:73`), preset, rate, delay, layer count and every other
  brush stay byte-identical.
- Tests: new `src/audio/tests/cheetah_hit_name_row.rs`, wired by one `mod` block appended after
  `audio.rs:468`. Mirror `tests/boar_rat_audio_rows.rs:50-59`: `Event::Hurt` with
  `Who::new(Brush::Cheetah)` at size 1.0 asserts one layer, `Some(Voice::CheetahHit)`, priority 3
  and gain inside `0.2*1.2*[0.85,1.15]`; controls keep Boar 3/0.2, Giant 5/0.25, Soldier grunt
  3/0.055 and the `size < 0.4` drop gate.
- Fail-on-old: **compiles against `e7bed80`.** The test names no `Id`, `Gate` or `Rows` symbol;
  `Event`, `Who`, `Brush`, `Voice`, `Mixer` and `play_event_from` all exist. Only the priority and
  gain assertions go red; every control stays green. Red must restore `names.rs` byte-identically.
- PARITY: row 79/80 wording (`PARITY.md:134-135`, section 3 `:191`); 18 -> 19 gated names. No
  status, count or bucket moves.

### 2. Give `zombie-bite` its own gate row

- Bundle: `c3:7249` `v(0.17, 2, 3, 0.08)`; named at `:7564` for an undead Zombie or person Strike.
- Production: the same five `names.rs` edits as rank 1 (COUNT 19 -> 20 if rank 1 landed), no other
  file. Reached through `arms_combat.rs:17-22` from `Sfx::MeleeHit`.
- Live change: the first undead bite starts at priority 3, volume 0.17 (-4.9 dB vs Bite's 0.3/6)
  and jitter 0.08; the optional `zombie` call, gain/rate and layer count stay.
- Tests: new `tests/zombie_bite_name_row.rs`: `Event::Strike` on an undead Zombie asserts voice,
  priority 3 and `0.17*[0.85,1.15]`; controls keep Alligator `gator-bite` 6/0.3, Rat 2/0.14 and
  the `random < 0.2` extra-call gate. Compiles on old code.
- PARITY: row 80 wording only. Serialize after rank 1 (same file, same `COUNT`).

### 3. Give `spear` its own gate row

- Bundle: `c3:7248` `v(0.187, 2, 3, 0.08)`; named at `:7568` and `:7572` for Roman, Cavalry and
  Ninja strikes (Ninja passes gain 0.9, rate 1.1 at `:7572`).
- Production: the same `names.rs` edits (COUNT 20 -> 21 if 1 and 2 landed). Reached through
  `arms_combat.rs:25-26`; bank has 5 samples (`AUDIO.md:72`).
- Live change: those strikes start at volume 0.187 (-2.5 dB vs Hit's 0.25) and jitter 0.08;
  priority 3, window 2, the Ninja 0.9/1.1 fold and layer counts stay.
- Tests: new `tests/spear_name_row.rs`: `Event::Strike` with `Brush::Roman` asserts priority 3,
  gain in `0.187*[0.85,1.15]`, and a Ninja control keeps gain `0.187*0.9`; Alligator/Bite controls
  unchanged. Compiles on old code.
- PARITY: row 80 wording only. Serialize after ranks 1-2.

`cheetah-bite` (`c3:7274`), `snake-bite`/`snake-snap` (`:7275-7276`), `club`/`ape-smash`
(`:7266`, `:7268`) and the five Roar-family calls (`:7285-7290`) are the same `names.rs` edit and
rank below these three. `Flop`, `ArrowHit` and `HatOff` are dearer because they change a named
`Key` and existing tests pin `Key::Event` (`tests/arrowhit_gain.rs:23`, `tests/hatoff_gain_delay.rs:31-32`).

## 3. Recommendation

Dispatch **rank 1 alone**: one lane, one job, one writer. Ownership: `src/audio/names.rs` (five
small blocks), a new `src/audio/tests/cheetah_hit_name_row.rs`, one `mod` block appended after
`audio.rs:468`, and the row-79/80 wording lines in `PARITY.md`. No second writer, no worktree, no
`voice.rs`, `route.rs`, `arms.rs`, sim, emitter, RNG, preset, capture or `--snap-state`. Line-cap
estimate: `names.rs` 288 -> 294 (already over cap), `audio.rs` 468 -> 471 (already over cap), new
test about 35-50 lines. Proof before any completion claim: a pinned red-then-green log with only
`names.rs` restored byte-identically for red; an unpiped full gate log from the coordinator; and
assertions that the Cheetah call keeps one layer, the `0.7+2n` fold, Roar preset, rate, delay,
Boar/Giant/Soldier rows, Hurt's `size < 0.4` drop gate, sim RNG and the golden digest unchanged.

## 4. Blockers and facts for the coordinator

- Confirm HEAD, branch and `git status --short` at dispatch. PR #180 is still OPEN at `e7bed80`
  with only the Linux job running; never revert the HUD report edit, `crops/` or the briefs.
- One lane runs no gate: targeted tests only; full gate and CI watch belong to the coordinator.
- Ranks 1-3 all edit `names.rs` and the same PARITY lines, so serialize them. A different-file lane
  may run alongside rank 1 only if its file set is disjoint.
- Do not re-dispatch feasibility-21's or -22's ranks: Bounce/Raise/Teleport/BulletHit and the
  Boar Ignite gain / Boar/Rat rows are already in this tree.
- Keep Spark, deflect, duck, full `alight`, WaterShock, rows 4/11/28/36/44/58/75/78 and the
  unnamed-arm `Key` changes out of this dispatch: infrastructure, an accepted choice or a larger
  test rewrite, not a bounded literal fix.
- PARITY counts and buckets are fixed: 124 rows, 81/36/1/6; buckets 23/10/4 with Open none.
- No gate, test suite, build or capture was run in this audit; no completion claim is made.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-23.md`.
Summary: one bounded slice remains and it is new. `c3:7231` gives `cheetah-hit` `v(0.2,2,3,0.08)`,
but `Voice::CheetahHit` is ungated at `voice.rs:40,84-85` and plays at Roar's `0.5/10/1/0.05`
(`presets.rs:151-153`, `mixer.rs:128-139`). Add one gate row in `names.rs` with a fail-on-old test
that compiles against `e7bed80`. Feasibility-21/-22 ranks are all landed. The 2026-12-15 sound-set
audit's "all three gate rows are exact" claim about `cheetah-hit` is false and hid this slice.
Twelve more reachable name rows and three unnamed-arm rows remain, all more expensive; no
infrastructure phase is justified now.
