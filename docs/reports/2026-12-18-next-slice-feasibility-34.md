# Next-slice feasibility audit 34

Base `62aaead` (PR #194) / docs `882ef57`. Static source + bundle only; full alight mid-edit untouched.

## Findings

### 1. Peel collision never tosses the victim (high)
- `src/sim/peel_pool_runtime.rs:156-172` kick + stun only.
- Bundle `c3:119-123` `T(t,e,n,r)` calls `Object(o.y)(t,e,n,r,w,x)` = toss with `w=70`, `x=260` (`c3:40-41`), then `stun=max(stun,0.9)` only if `z<=0 && vz<=0`.
- Port omits toss, so a peel hit only slips/stuns, never launches. Fix: call `super::toss::toss(w, r, ux, uy, 70.0, 260.0)` before stun max; keep stun floor 0.9 after. ~6 lines.

### 2. Flying hat drawn on the ground, not at height (medium)
- `src/battle/effects/hats.rs:45,71-88`: vertical centre uses `mm` (ground y) in all points.
- Bundle `c3:27166-27167,27188`: `M = o.y+o.vy*w`, hat pushed at `M - x` (x = height). Shadow correctly uses `M` (`:27173`).
- Fix: introduce `yh = mm - xh` for hat quad points; keep shadow on `mm`. ~2 lines.

### 3. Hat shadow radius missing factor 2.2 (low)
- Port `src/battle/effects/hats.rs:49`: `0.7*c*(1-0.5.min(xh/(8c)))`.
- Bundle `c3:27170`: `0.7*c*tn*(...)` with `tn=2.2` (`c3:25190`). Fix: multiply by 2.2. ~1 token.

### 4. Closed-eye ink stroke 2x bundle width (low)
- Port `src/visuals/eye_close.rs:39`: `0.13*f.body_radius()`.
- Bundle `c3:22213` beanFace: `0.065*s`. Fix: `0.065*f.body_radius()`. ~1 token.

## Report factual errors
- `flying-hats.md` says "hat_chance gate sim/explosion.rs:183"; actual roll is `explosion.rs:176`.
- `peel-pool.md` line caps list `peel_pool.rs 197` but file is 197? measured 197 yes; `peel_pool_runtime.rs` report 180 vs file 180. OK.
- `duck-eye-close.md` claims bundle line `c3:22213` beanFace; correct but that line is a 203 KB minified string, cite as range not single line.

## Verified clean
- Hat pool ring add/slot/clear matches bundle `c3:2556-2610`.
- Hat spawn arithmetic matches `At` `c3:11284-11312` (rng order, spin sign, vz).
- Peel pool alloc/free/ring, step damping, crowded, kick angle all match bundle constants.
- Peel afloat splash threshold/transition matches `c3:54-66`.
- Flinch stamp and duck curve constants match `c3:11228`, `c3:24198-24207`, `$=0.06`, window 0.61.
- Eye-close closed threshold 0.75 and segment endpoints match bundle.

## Recommended next action
Fix finding 1 first (gameplay behaviour change), then 2-4 in one draw pass. No gate run needed.