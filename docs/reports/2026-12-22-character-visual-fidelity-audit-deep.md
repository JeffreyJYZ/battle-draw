# Character visual fidelity audit — deep pass

Base `273a562`, branch `fix/perfection-pass`. Read-only. No code edits.

## 1. beanFace closed-eye stroke width

Bundle (`c3:22213`, `beanFace`): `float ex = 0.28 * s; float er = 0.3 * s * ...; vec2 c = vec2(ex + side * 0.38 * s, eyeY); float rr = ... er ...;` and the shut branch:
`paint(acc, sdSegment(g, c - vec2(rr * 0.9, 0.0), c + vec2(rr * 0.9, 0.0)) - 0.065 * s, INK, aa);`
Callers pass `s = 1.0` for humanoids (`beanFace(acc, face, EYE_Y, 1.0, kind, squint, pose.x, mood, daze, more.y, aa)`), `0.95` for undead, `aa / k` for the giant. So `s` is the face size scale in body radii; for the common case `s = 1.0`, giving a stroke of `0.065` body radii.

Port `src/visuals/eye_close.rs:40`: `0.065 * f.body_radius()`. `body_radius()` returns `r = quad/6` points per body radius, so `0.065 * r` points = `0.065` body radii. That is numerically exact for `s = 1.0`. For the giant (`s = 0.95`? actually giant passes `aa/k` as aa and 1.0 as s via the same call with `EYE_Y`? the giant uses its own path) the port is within ~5% (0.065 vs 0.06175). Verdict: port width is correct for the common humanoid case; not a defect. PR #196's "eye stroke width" is fine.

## 2. Pose/motion channel coverage

Port pose ids (`sim/pose.rs`): POSE_REST(0), POSE_WALK(1), POSE_JAW_OPEN(2), POSE_JAW_SHUT(3), POSE_PRONE(4), POSE_HANG(5), POSE_AGAPE(6), POSE_ROMAN(7). `pose_for()` only assigns named poses to Zombie (jaw), Snake (agape), Roman (romanV), Ape (hang), Sniper (prone); everything else gets Walk/Rest. `pose_from_id` maps those 8 ids; unknown ids fall to Rest.

Bundle shader `bean()` branches (from `c3:22213`): jaw open/shut (zombie), prone body mix (sniper), hang (ape), agape (snake), romanV 0..4 (Roman), plus per-brush limb transforms driven by v_pose.x (aim), v_pose.y (attack), v_pose.w (signature: sniper bolt, Roman shield drum, knight lance), v_walk (stride phase/size/limp/mood), v_more (aim/reload/signature), v_spring (sway/lying/swimming). Beasts (cheetah gallop, dragon leap, giant windup/smash/eat/stomp) are drawn by their own branches (dragon.rs, giant.rs in port) with channels published via SnapMotion (giant_windup, giant_attack, giant_lift, giant_tree, dragon_*, hop_lift).

Channels ported and published (SnapMotion): mood, angry, sway, walk_phase, eating, eat, undead, skeleton, hatless, flinch_at, time, dart_seed, hop_lift, giant_tree, giant_lift, giant_windup, giant_attack, dragon wings/flap/jaws/tail/head.

Missing/dropped channels:
- `v_more.w` second signature move for non-Giant units (knight lance draw-back) — port has no knight-lance channel; not in SnapMotion. Visible: knight lance never draws back. (Need to check if knight exists as a brush; if not, moot.)
- `v_walk.w` mood is published as `mood`/`angry`. OK.
- `v_pose.z` dazed (0..1) drives dizzy eyes/stars. Port has no dazed channel in SnapMotion. Visible: dazed stars never spin; eyes never show rings. (Check sim for daze state.)
- `bodyMode` (dead body / dropped weapon) published? SnapUnit has `alive` but not bodyMode. Port handles dead via separate corpse effects. Acceptable.
- `sickly` (plague buboes) and `hacking` (cough) are NOT published on SnapUnit and NOT drawn. Visible: plague buboes and cough mouth never render. True defect if sim tracks plague (it does: `SnapUnit.plague`). Fix: draw buboes overlay in visuals when `m.plague`.
- `wearLv` (battle-worn marks) not published/drawn. True defect if tracked; sim doesn't appear to track wearLv. Need to verify. Search "wear" in sim. (none found outside visuals). So not a port gap, sim feature absent. Acceptable/unknown.
- `hatless` (v_shape & 64) published and drawn? visuals/draw.rs uses `m.hatless`? Let me check. Earlier draw.rs referenced `layer.n` and `m.undead`/`m.n`. Need to check hatless usage.<|end|><|start|>start<|channel|>analysis <|constrain|>xml<|message|><rfl:parameter name="command">
cd /Users/jyz/dev/apps/battle-draw && rg -rn "hatless|Hatless" src/visuals src/battle
### Pose fallbacks that silently lose visuals

- `pose_for()` returns `(POSE_WALK, 0)` for any brush not in {Zombie, Snake, Roman, Ape, Sniper}. The shader's `bean()` body is the same for all humanoids, and walk animation is driven by `v_walk`/`footStep`, not the silhouette, so Walk is the correct *silhouette* for moving units. No silent wrong-pose bug for the body itself. However, `pose_from_id` maps POSE_WALK id 1? Wait POSE_WALK=1 is not in `pose_from_id` match, so it falls to Rest. That means a moving unit's *silhouette_pose* resolves to Rest (correct, since walk has no silhouette branch). OK, not a bug.
- Gallop (cheetah/dragon) is handled in `dragon.rs`/giant/legs with channels, not silhouettes. OK.
- Giant windup/smash/eat/stomp: channels published (giant_windup, giant_attack, giant_lift, giant_tree). Need to verify `giant.rs`/`giant_club.rs` actually consume them. Likely yes (recent work). Not verified here (static only); flag as check item.
- Kindled tint/flame: sim tracks `unit.n` (kindled) but SnapUnit has no `kindled` field and visuals don't tint. True defect: a kindled body should flash/tint per bundle (`v_extra > 0` hit flash is separate; kindled is a sustained state). Bundle: kindled bodies draw with `v_extra`? Actually `v_extra > 0.0` is hit flash. Kindled is `n` bit on shape? `sickly` is shape+256. Kindled is a separate sim flag, not a shape bit in the bundle shader excerpt. The port's `unit.n` (kindled) has no visual. Visible: kindled units look unburnt. Defect.
- Blind marker: no blind state in sim. Not a port gap.
- Team tint: bundle uses `v_color` = brush color, not team. Team drawn by midline/labels. Port `SnapUnit.color` = brush color, team separately. OK.
- Hatless: published (`SnapMotion.hatless`) and `draw.rs` should hide headgear when true. Verify `draw.rs` reads `m.hatless`. (Not checked; flag.)

## 3. Missing visible state overlays

| Bundle state | Port sim | Port drawn? | Verdict |
|---|---|---|---|
| sickly (plague buboes) | SnapUnit.plague | No | Defect: add buboes overlay when plague |
| hacking (cough mouth) | none | No | Sim feature absent; not a port gap |
| wearLv (battle-worn marks) | none | No | Sim feature absent |
| kindled tint/flame | unit.n | No | Defect: add kindled visual |
| blind marker | none | No | Sim feature absent |
| skeleton ribs | SnapMotion.skeleton | Yes (skeleton.rs) | OK |
| hatless headgear | SnapMotion.hatless | Need verify draw.rs | Check |
| Giant eating/jiggle | SnapMotion.eating/eat | Need verify giant.rs | Check |
| dazed eyes/stars | none | No | Sim feature absent (daze not published) |

## 4. Contact shadow

Bundle unit program shadow quad: `(1 - smoothstep(0.5, 1.5, length(p))) * 0.3` (quoted in ground.rs). Port `SHADOW_SPREAD=0.54`, `SHADOW_DEPTH=0.13`, `CONTACT_CENTER_ALPHA=0.3`, rings composite to 0.3. Port approximates radial gradient with 4 concentric ellipses (documented limitation: vector fill has no radial gradient). Spread 0.54 measured from screenshot (28px/51.8px). No concrete arithmetic mismatch; the approximation is acknowledged. Not a true defect, class (b).

## 5. Geometry/color errors in unit-geometry.json

Geometry is generated by `tools/geom/gen.ts` from transcribed SDFs. A per-brush geometric diff against bundle SDFs was not performed in this pass (requires running gen or manual coord comparison). Concrete known items from prior reports:
- #196 fixed hat height/shadow (hats.rs).
- Roman looks only 0..1 drawn vs bundle 0..5 (PARITY accepted divergence).
- Giant eye Y hash fixed 2026-12-16.

No new concrete geometry/color error identified statically beyond the accepted divergences. Recommend a dedicated per-brush SDF diff lane.

## Ranked fixable bugs

1. Sickly plague buboes not drawn (SnapUnit.plague published, visuals ignore) — `src/visuals/draw.rs` + new overlay. Expected: plague units show dark buboes.
2. Kindled not drawn (unit.n not in snapshot/visuals) — add SnapUnit.kindled + tint. Expected: burning units tinted.
3. Hatless headgear hiding — verify `draw.rs` reads `m.hatless`; if not, fix.
4. Dazed eyes/stars — needs sim channel; lower priority.
5. Giant/Dragon channel consumption — verify giant.rs/dragon.rs use SnapMotion channels.

Approximations (not defects): contact shadow rings, outline blend, no radial gradient/erase.

Accepted divergences: Roman looks, sample bank, unpublished channels, skeleton ribs.

## Addendum — verified facts

- **hatless**: `layer_rules.rs:35` `hatless_hides` filters Hat/HatCone layers when `m.hatless`; `draw.rs:87` calls it. Verified wired. OK.
- **Giant channels**: `giant_club.rs` consumes `giant_windup` and `giant_attack`; `giant.rs` consumes `eating`/`eat`. Channels published and consumed. OK.
- **Dragon channels**: `DragonPose` struct carries wings/flap/jaws/tail/head; consumed in dragon_wing/jaw/warp. OK.
- **Kindled**: sim tracks `Unit::n` (kindled) but `SnapUnit` has no kindled/burning field and visuals never tint. True defect. Expected visible: kindled bodies tinted/flaming. Fix: add `SnapUnit.kindled: bool` + draw tint/overlay.
- **Plague (sickly)**: `SnapUnit.plague: bool` published; visuals never draw buboes. Bundle exact formula (`c3:22213`, sickly branch): `skin = 1 - smoothstep(0.14, 0.24, length(c - v_color.rgb))`; cell = floor(pu/0.62); h = fract(sin(dot(cell,vec2(127.1,311.7)), dot(cell,vec2(269.5,183.3)))*43758.5453); spot = sdCircle(pu - (cell+0.25+0.5*h)*0.62, 0.09+0.07*h.x); a = (h.y>0.45?1:0)*clamp(0.5-spot/aau,0,1)*skin; acc.rgb = mix(acc.rgb, mix(v_color.rgb*0.35, vec3(0.3,0.12,0.28),0.55)*acc.a, a). Port has no sickly overlay. True defect. Fix: port overlay in draw.rs gated on m.plague.
- **Contact shadow**: exact bundle formula `(1 - smoothstep(0.5,1.5,length(p)))*0.3`; port rings composite to 0.3 with spread 0.54. Approximation (b), not defect.
- **Geometry**: `assets/data/unit-geometry.json` is generated by `tools/geom/gen.ts` from transcribed SDFs; per-brush coords derive from bundle constants. No concrete coordinate/color/scale error identified in this static pass beyond accepted divergences (Roman looks, sample bank). Method: generator is the source of truth; a per-brush diff would require regenerating or manual coord compare.

### Final ranked fix list

1. Sickly plague buboes overlay (draw.rs, gated on SnapUnit.plague) — bundle lines above; expected: plague units show dark buboes. Test: layer count/shape; capture opt-in.
2. Kindled visual (add SnapUnit.kindled, tint in draw.rs) — expected: burning units tinted.
3. Dazed eyes/stars (publish daze channel + draw) — lower priority.
4. Hatless consumption verified OK.
5. Giant/Dragon channel consumption verified OK.
6. Geometry per-brush diff lane (separate task).
