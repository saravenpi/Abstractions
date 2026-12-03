# Audit of the particle emitters

Branch `track-z-particles`, from `fix-caves-leaves`. Each row gives where the emitter is, what it drew before this branch, what it draws now and what it should still become. Line numbers are at the branch tip.

## Families

| Family | Drawn as | Blending | Over its life |
| --- | --- | --- | --- |
| Cool gas: dust, smoke, steam, mist | Soft round sprite of the soft sheet, `Look::Gas` | Lit, premultiplied alpha | Grows, alpha falls, depth fade at its ground |
| Hot gas: flame, plasma, muzzle fire | Soft sprite or `Trail::glowing`, `Look::Hot` | Emissive, additive (alpha 0 in the premultiplied draw) | `ramp`: white-yellow, orange at 30 percent, dim red at the end; rises |
| Sparks and embers | Streak of the soft sheet, `Look::Spark` | Emissive, additive | Stretched along screen velocity (`STRETCH`, `STREAK_MAX`), tail at 25 percent alpha; falls, skips off the ground |
| Drops and spray | Streak, `Look::Drop(wet)`, or sea drop stretched by `drops::face` | Lit, glossy (roughness 0.15) | Falls, dies at its ground; sea spray carries a lit mist puff |
| Solids: rock, wood, chips | 4 irregular chips cut from an icosahedron (`fleck::pool::chip`) | Lit, opaque | Tumbles, bounces, rests |
| Leaves and petals | Diamond, lit opaque | Opaque | Flutters (unchanged) |

## Emitters

| Where | Before | Now | Should still |
| --- | --- | --- | --- |
| `src/ship/wake/plasma.rs:163` entry wake | Nothing of its own; the "rectangles fleeing the ship" were the boot motes frozen in the world when the pilot boarded (Scene reset to dt 0) | Tapered `Trail::glowing` from the nose, hot gas puffs and spark embers, rate from `Heat`, a third under reduce motion | Probe check against the sheath |
| `src/render/heat/sheath.rs:95` entry sheath | Raymarched glow in a sphere bound | Unchanged; the sphere is only a bound | Nothing |
| `src/gear/fx/motes.rs:112` boot sparks, dust, spray | Unlit `Rectangle` quads, own pool, froze on boarding | Soft sheet: sparks as Spark streaks, dust and spray as Gas puffs; no entities | Nothing |
| `src/gear/fx/kit.rs:40` boot flame | Additive cone in the nozzle | Unchanged: a shaped jet fixed to the nozzle (allow-listed) | Nothing |
| `src/effects/pool.rs:143` ambient pool (snow, pollen, ash, leaves) | Opaque `Rectangle` squares for non-leafy kinds | Soft discs, alpha-blended; leaves and petals stay diamonds | Nothing |
| `src/effects/fleck/pool.rs:116` fleck chunks | One UV-sphere "rock" | 4 irregular icosahedron chips by slot | Nothing |
| `src/effects/fleck/streak.rs:29` fleck sparks and untagged drops | UV spheres | Spark and Drop streaks of the soft sheet | Nothing |
| `src/effects/fleck/pool.rs:152` tagged blood drops | UV sphere | Unchanged: stays a fleck so `Landed` lays its stain | A stretched drop mesh if the owner still sees balls |
| `src/effects/combat/spark.rs:44` sparks of a blow | Canvas `Form::Streaks` lines | Spark streaks out of the struck surface | Nothing |
| `src/effects/combat/dust.rs` dust of a blow | Gas puffs | Gas puffs (field renamed to `look`) | Nothing |
| `src/effects/water/drops.rs:134` sea spray | Opaque octagon flecks facing the camera | Glossy flecks stretched along screen velocity; bubbles stay round | Nothing |
| `src/effects/water/throw.rs:182` spray mist | None | One lit white Gas puff per source per frame over the spray | Nothing |
| `src/effects/water/throw.rs:127` foam wake | Foam strip | Unchanged | Nothing |
| `src/craft/gun/flash.rs:42` muzzle flame | Additive `Cone` | 3 Hot puffs along the muzzle, a few frames | Nothing |
| `src/craft/gun/flash.rs:80` gunsmoke | Gas puffs | Unchanged | Nothing |
| `src/craft/gun/shoot.rs:84` tracer | `Cuboid` with a new material per shot | Unchanged: a projectile, not a particle; out of the source scan | One shared material per load, or a Spark streak |
| `src/avatar/puffs.rs:79` footstep dust | Lit `Rectangle` cards, 56 slots | Same pool on soft round discs | Move to soft Gas puffs and delete the pool |
| `src/fauna/attack/boss_fx/mod.rs:86` boss spit glob | Glossy UV sphere | Unchanged (allow-listed): a ball of liquid; its drops are now Drop streaks | Stretch along velocity |
| `src/fauna/attack/boss_fx/splash.rs:142` spit splash | Wet mark, drops as sphere flecks | Laid mark; drops are Drop streaks via the fleck routing | Nothing |
| `src/fauna/attack/wave/mod.rs:118` stomp and quake dust ring | Procedural ring mesh, a new mesh and material per ring | Unchanged: track X owns `src/fauna/` | One shared material, and Gas billows along the crest |
| Roar, pounce | Camera shake, dust of a blow | Dust through `effects::combat`, now Gas and Spark | Nothing |
| `src/ship/wake/cone.rs:65` vapour cone | Cone at Mach 1 | Unchanged (allow-listed) | Nothing |

## Budget

- Soft sheet: 256 sprites (was 128) and 8 trails of 8 segments, 320 quads, 1280 vertices, one draw call. Pooled; nothing allocated per frame.
- Fleck pool 192, ambient pool 160, sea drops 256, avatar dust 56: unchanged.
- Entry wake: about 14 embers and 8 hot puffs alive, at most 4 owed per frame, one trail entity.
- Sea mist: one puff per churning source per frame. Muzzle: 3 hot puffs per shot.
- Reduce motion keeps a third of the entry wake. Blood flecks keep their existing gate in `effects::fleck::fly` and the blows in `effects::combat::hear`. The muzzle flame reads no setting, as the cone it replaces did not; the flashes setting does not gate it.

## Rule

`src/effects/tests_source.rs` fails when code that throws particles builds a `Rectangle`, `Cuboid`, `Sphere`, `Plane3d`, `Cone`, `Circle`, `Capsule3d` or `RegularPolygon` outside its allow-list.
