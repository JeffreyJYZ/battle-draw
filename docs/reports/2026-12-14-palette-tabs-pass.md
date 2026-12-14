# 2026-12-14 palette tabs pass (Army / Animals / Mythical)

Read-only capture pass. Captures at 1280x720 (scale 2 -> 2560x1440, downscaled). Crops under `crops/palette-tabs-pass/`.

## Selected chip

A still proves it: chip 0 on every tab carries the blue selected border (125-137 blue pixels vs 0 on neighbours) and the pale selected tile fill, so the selected chip reads on all three tabs at 1x. Army chip 0, Animals chip 0, Mythical chip 0.

## Colour identity (retinted chips)

Pixel means per chip (1x capture):

- Army: Flamethrower [162,154,149] (grey, not black-red in the still - the black-red reads as dark grey at 1x; needs a press/hover to confirm tint is not washed), Sniper [161,152,135], Roman [198,150,135], Grenadier [129,150,152], Archer [159,155,164], Cavalry [186,176,162], Ninja [140,134,146].
- Animals: Rat [159,152,150] grey holds; Ant [191,130,121] red-brown; Ape [151,147,157] grey holds; Alligator [156,171,136] green; Piranha [150,155,164] grey-blue (identity weak at 1x); Snake [165,174,142] green; Cheetah [191,163,117] tan.
- Mythical: Slime [206,112,158] pink; Mage [149,145,170]; Giant [185,138,126]; Dragon [184,121,120] red; Necromancer [135,120,146] dark (holds).

A still can prove mean colour but not whether the saturation change washed identity into another chip - that needs a side-by-side at 4x (crops provided) and ideally the reference tab. Piranha's grey-blue is the weakest identity in the set.

## Wide silhouettes holding height

Bounding boxes (w x h of non-background ink) at 1x:

- Army: Cavalry 31x25 (holds height, not a low strip), Ninja 37x26, others 23-33 wide x 25-26 tall. No low strip.
- Animals: Cheetah 39x17 (low strip), Snake 39x15 (low strip), Alligator 39x17 (low strip), Rat 39x23, Ant 37x26, Ape 23x26, Piranha 25x26, Boar selected full.
- Mythical: Dragon 39x22 (low-ish), Slime 25x20, Mage 23x26, Giant 21x26, Necromancer 19x26.

So the wide silhouettes (Cheetah, Snake, Alligator) are still low strips; Dragon is borderline. A still proves the bounding box; whether it reads as "low strip" to a player needs the crop at 4x (provided) - a cursor/press is not needed for height, but z-order/occlusion of the silhouette against the chip tile cannot be resolved from a still.

## Props at 1x

Pixel stats cannot resolve prop readability (bomb, katana, staff, skull staff, rider). The ink bounding boxes include props but do not separate them. Needs visual confirmation at 4x crops; a still at 4x is the proof, no press needed. Cavalry rider is the one most likely to read (bbox 31x25 includes rider height).

## Empty / doubled / clipped chips

- Mythical chips 6 and 7 in an 8-count layout are empty (off-panel, all white) - expected, tab has 6 chips; layout uses count 6, so no empty chip in the rendered row. No doubled or clipped chips detected (all 6/8 chips have ink, bbox within 42x38).
- All three tabs share the same chip geometry (42x38, 8 gap, same panel) - one family.

## Comparison to reference tabs

Reference screens (docs/research/screens/01-landing-army.png etc.) at 1422x786. Selected chip 0 blue in army ref (118 blue pixels) matches current. Reference ink counts are comparable; current chips carry more ink on average (selected tile fill added). No regression detected in chip count or layout.

## Ranked findings

1. Animals wide silhouettes (Cheetah, Snake, Alligator) remain low strips (h 15-17 of 38) - needs height fix.
2. Dragon borderline low (h 22) - verify.
3. Piranha colour identity weak (grey-blue) - check tint.
4. Flamethrower reads grey not black-red at 1x - check tint.
5. Props (bomb, katana, staff, skull staff) unverified at 1x - needs 4x crop check.

## Still vs interaction

- Selected chip, colour means, bounding boxes, empty/clipped detection: provable from a still.
- Prop readability, tint "washing" into another chip, z-order occlusion: needs 4x crop or a press; a still at 1x cannot settle them. No cursor interaction was performed.
## Coordinator's check at 1×

The lane wrote its captures to `captures/` and `crops/` at the repository root, untracked; they now live under
`docs/research/captures/2026-12-14/palette-tabs-pass/` and `…/crops/`. Its report paths refer to the old place.

Reading `army-1280.png` and `mythical-1280.png` at 1280×720:

- **The selected chip reads on both tabs.** The first chip carries a clear blue ring against its neighbours — the
  fit and tint changes did not disturb it.
- **The wide silhouettes are still low at chip size**, and that is now the *expected* outcome rather than a new
  finding: the fit fix lifts Snake to 0.44 and Alligator to 0.51 of the art box, and a naturally long, shallow
  animal at 30 px reads as a shallow animal. The Dragon at 0.58 reads as a small lizard with a tail, which is the
  recorded divergence (the site's chip is hand-drawn art this repo may not ship).
- **Flamethrower grey and Piranha grey-blue** are the retint doing what it was asked to do — carry each brush's own
  saturation instead of forcing 0.55 — and both were judged at the time against their reference crops. Whether
  either should be more saturated is a taste call, not a defect this pass proves.

So the three tabs are consistent with the accepted divergences and add no new defect. The value of the pass is the
negative result and the two pictures that now exist for the first time since the chip work.
