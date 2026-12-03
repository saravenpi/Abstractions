# Plan: monsters that fight like monsters

Owner request, 2026-12-03: "Bosses and monsters should have more attacks, like Monster Hunter. They feel so
easy to fight and I dodge everything. More attacks, coherent with their body, with nice animations, and
harder, but still realistic. Better particles and effects for their spit attacks and stomps, because they
look too pixel art, not realistic."

Added the same day: "It should work fine even when the fights happen on weird terrain." Every track below
treats slopes, cliffs and ledges, uneven rock, shallow water, caves (low roofs, chamber walls) and fights
next to trees and boulders as a requirement, with its own tests.

Read with `AGENTS.md`: physics first, values from physics, sizes from the planet, tuning in a `tune.rs`
with units, files of at most 250 lines and 8 functions, no comments in bodies, no compiling by agents.

## Base branch

Read at `fa4f1f71`. The cave requirement needs `fix-caves-leaves`: there, commit `8719948d` makes cave
creatures real `Beast`s on their chamber floor (`src/fauna/cave/mod.rs`: `CaveBound { floor_y, tilt,
center, radius }`, `CaveBound::floor`, `floor_or(cave, at, surface)`, `InCave`). `fa4f1f71` is an ancestor
of `fix-caves-leaves`. **Lead decision:** start every track from `fix-caves-leaves`, or from wherever it
lands. `CaveBound` has no roof height today (see Track M1).

## What exists

### Moves and which bodies get them

Plain moves are in `src/fauna/attack/fight/moves.rs` (`Move`, network codes 0 to 8). The part that strikes
is a `Kind` in `src/fauna/attack/kinds.rs`. `Kind::can` reads the body:

| Move | Kind | Body that makes it |
| --- | --- | --- |
| Trample | Trample | walks, mass over `TRAMPLE_KG` 500 kg |
| Sweep | Sweep | has a `FeatureKind::Tail`, tail whole |
| Swipe | Swipe | `claws(species)`, not lame |
| Lunge | Lunge | neck over `LUNGE_NECK` 0.6 of the body length, and a mouth |
| Bite | Bite | a mouth |
| Charge | Charge | walks and has a whole `Horn` |
| Snap | Bite | a mouth, body under `SNAP_LENGTH` 2 m |
| Rake | Swipe, 2 blows | claws |
| Grab | Bite, pulls | a mouth, over 60 kg, a hunter or the boss |

The boss also has three specials, `src/fauna/attack/boss_special.rs`: Stomp (rears, drops its forefeet,
sends a dust ring, `wave.rs`), Charge (`boss_charge.rs`, turns only as fast as its grip allows) and Spit
(`boss_acts.rs`, globs on a ballistic arc, `boss_arc.rs`, drawn by `boss_fx.rs`).

Bodies have more than the moves use (`src/life/body/mod.rs`): `PartKind::Wing`, `Fin`, `Tentacle`,
`Plate`, `Antenna`; `FeatureKind::Gland`, `Spike`, `Plate`; `Locomotion::Fly`, `Slither`, `Swim`; legs by
rank (six- and eight-legged bodies exist since 0.14.0). No move uses wings, spikes, plates, many legs,
a long low body or a gland, except the boss spit colour (`boss_fx::spit_of`).

### How a move is chosen

`src/fauna/attack/pounce.rs` `open`: among the moves whose body fits and whose `Kind::fits` accepts the
robot's place (in front within `cos > 0.5` and in reach, behind for a sweep, 2 to 8 body lengths ahead
for a charge), a clock `(time * ROLL + seed).fract()` picks one at random. Nothing reads what the player
does (dodging, healing, attacking, standing behind), except that the sweep needs the robot behind.

The boss picks a combo of 1 to 3 steps from 14 fixed strings in `fight/combo.rs`, by band (Near, Behind,
Mid, Far) and phase (wounded under half health gets phase 2), never the same twice running.

### Timing

`src/fauna/attack/timing.rs`: wind-up `0.25 + 2 sqrt(L / g)` seconds, times the move share
(`fight/tune.rs` `MOVES`). Under 9.8 m/s² that is 0.89 s at 1 m and 1.53 s at 4 m. Strike 0.18 s
(`STRIKE`), plus `FOLLOW` 0.12 s in which it still lands. Recovery 1.5 wind-ups. Floors: wind 0.4 s,
active 0.1 s, recovery 0.45 s. The boss clamps its wind-ups to 0.45 to 0.7 s (stomp up to 1.0 s) and
its rests to 0.8 to 1.4 s. The "Combat" setting multiplies every wind-up and wait by `GRIT`
1.3 / 1.0 / 0.8.

### Tracking

`fight/turns.rs` `shape`: the attacker is planted (`Stand.still`) from the first frame of the wind-up.
It keeps turning toward the robot only through the heading spring (`src/fauna/motion/root.rs` `travel`,
`motion/tune.rs` `heading`: 1.3 times the body frequency, so about 1.2 Hz for a tonne, near critical).
At `TRACK` 0.7 of the wind-up it commits to where the robot stood (`Stand.aim`). The boss leads by
`LEAD` 0.5 s of the robot's drift (`boss_plan.rs` `stand`). During the strike nothing turns.

### Damage and hit shapes

`land.rs` `advance` / `touching`: a blow lands once, when a part that carries the kind, as drawn, is
within `CONTACT` 0.15 m of the robot hurtboxes (`touch.rs`). A stomp uses `TREAD` 0.5 m. Energy from the
thrown part speed and `SHARE` of the mass (`land.rs` `landing`). The only area hit is the stomp ring
(`wave.rs`: crest 0.4 m high, runs at 14 m/s to 1.35 body lengths, strikes once where it passes).

### Packs

`fight/turns.rs`: `ATTACKERS` 1 per robot. The others circle on a ring and feint (`FEINT` every 3.2 s for
0.6 s) without harm. An attacker backs off `BACK_OFF` 1.4 s after its attack.

### The player

`src/combat/tune.rs`: dodge 0.5 s, untouchable for its first `DODGE_IFRAMES` 0.3 s, 7 m/s, 25 of 100
stamina, stamina back at 40 per s after 0.8 s. So four dodges in a row, refilled in about 3.3 s. Parry
window 0.2 s (`avatar/strike/deflect.rs`). Hit-stop in `combat/stop.rs`.

### How the attacks are drawn

`src/fauna/attack/brace.rs` maps each `Kind` to a `Brace` (`src/fauna/motion/brace.rs`: drop, shift,
pitch, yaw, neck, reach, lift, claw, lash, gape, dip, swell, only). `spans` drives it with a smoothstep:
load rises over the wind-up, the throw is a smoothstep over 0.18 s, then dies over the recovery. No
overshoot, no counter-movement, no hold at the peak, no settle. Each body part reaches its pose at the
same moment. A flinch and a jolt (`motion/jolt.rs`) exist for being hit.

### How spit, stomps and dust are drawn

- The game renders at most `REFERENCE_ROWS` 540 rows (`src/render/tune.rs`, `render/lowres.rs`), then
  scales up. A 0.12 m clod at 10 m spans about 5 rows.
- Spit glob (`boss_fx.rs` `spawn_spit`): a `Sphere` mesh, a new mesh asset and two new materials per spit.
  The ball is a lit `StandardMaterial`, roughness 0.15, emissive `GLOB_GLOW` 0.6 plus 4 times the gland
  glow. The trail is the same sphere scaled along the velocity, unlit, `AlphaMode::Blend`, alpha
  `TAIL.1` 0.45, `TAIL.0` 0.06 s long. Radius 2 % of the body length, 0.1 to 0.3 m. It ends only on the
  terrain height field or on the robot (`boss_arc::flight`): it flies through rocks, trees and cave walls.
- Spit splash (`boss_fx.rs` `splash`): 8 flecks (`FLECKS.2`) plus a `Quake` `Shock::Splash`, which the
  combat canvas draws as an 8-spike star and a flat ring for 0.25 to 0.4 s.
- Flecks (`src/effects/fleck/`): a pool of 192 opaque UV spheres (8 by 6 segments), lit, one material
  per colour, killed the frame they reach the ground (`fly.rs`), which they find from the terrain height
  field and the sea level only. They never settle, roll or slide.
- Stomp (`boss_acts.rs`, `boss_dust.rs`): 15 clods of `CLOD` 0.12 m in the soil colour
  (`ground_colour`, read from the surface locale), the `wave.rs` ridge mesh (96 segments, every vertex on
  the terrain height), and a `Quake` `Shock::Stomp` that the combat canvas
  (`src/effects/combat/moves.rs` `of_quake`, `floor.rs`) draws as a flat ring, 7 cracks laid on the
  plane across the axis (not on the ground), and 8 "puffs" that are flat-colour diamonds at alpha 0.55.
  The canvas material is unlit, `AlphaMode::Blend`, no texture (`canvas.rs` `material`). Camera shake by
  distance (`Quake::shake`, `render::CameraShake`).
- A depth prepass exists only while SSAO is on (`src/render/shade.rs`, `render/camera.rs`). Bevy 0.20
  has `prepass_depth` in `bevy_pbr-0.20.1/src/prepass/utils.wesl`.

### Why the dust reads as pixel art

Hard-edged flat quads (diamonds, spikes) with one colour and no alpha falloff alias into stair steps at
540 rows. They are unlit, so they glow the same at noon and at night. Clods and droplets are tiny opaque
spheres, a few rows each, with no motion stretch. The puffs cut a hard line where they cross the ground.

### Why fights are easy

1. **One readable tell per attack, long enough to wait out.** A 1 m animal winds up 0.89 s, a 4 m one
   1.53 s, with a crouch, a red glint and a bark. Human reaction is about 0.24 s (Dark Souls 3 analysis
   below). The player always has time, and the tell never lies.
2. **Committing early and planting the feet.** The body plants at the start of the wind-up, turns only
   by a slow heading spring, and stops tracking at 0.7 of the wind-up. A step sideways at any time beats
   every non-dash move.
3. **Thin hit shapes.** A blow lands only where one striking rod passes within 0.15 m. Nothing hits an
   area except the boss stomp ring, which a jump clears (crest 0.4 m).
4. **Almost everything hits in front.** Five of nine moves need `cos > 0.5`. Only the sweep covers the
   back, and nothing covers the flanks.
5. **No mixups.** No delayed attacks, no feints that hurt, no fast variants, no follow-ups for normal
   animals except the two-blow rake. The pick is random and blind to what the player does.
6. **One attacker at a time.** `ATTACKERS` 1 and a 1.4 s back-off: a pack is a queue.
7. **Long, fixed openings.** Recovery is 1.5 wind-ups after every move. The boss rests 2.0 s between
   combos (1.2 s wounded).
8. **Cheap dodges.** Four in a row from full stamina, refilled in 3.3 s, 3.5 m each.

## Practices found

Every source was read on 2026-12-03. Takeaways come from the fetched page text.

### Monster Hunter

- Animation and mechanics are designed together. The team first plans behaviour from the distance
  between hunter and monster and the logic of each action, and studies real animals. Emotional states
  (alarmed, enraged, exhausted) are tells, and a frenzied state goes past enrage to more aggressive
  behaviour. https://www.siliconera.com/challenges-designing-animating-monsters-monster-hunter/
- Monsters have five or more hitzones, with the head often the weakest, so the best reward sits where
  the danger is: in front. Almost every monster has a tail spin. Tail attacks are generally slower. Moves
  track the target little, so positioning before an attack still matters. Hitboxes often stay live over
  half a second, so a dodge must pick its angle and timing, not only react.
  https://hotpockethpe.neocities.org/essays/mhcohost

### Enemy attack design

- Five phases: opening pose, signal (wind-up, no hitbox), attack (hitbox live 2 to 4 frames), end pose,
  return. Return is the window to punish. Signal plus attack at least 340 ms; end pose at least 240 ms
  when used as bait. Reaction: perceive about 100 ms, think 70, act 70. Roll invulnerability is 433 ms.
  Mixups come from similar opening poses with different durations.
  https://www.gamedeveloper.com/game-platforms/anatomy-of-an-enemy-attack-in-dark-souls-3
- Doom 2016 attack tokens: each attack type (melee, ranged, charge) has a limited pool. A demon asks
  for a token before attacking and gives it back after. A better-placed demon can steal one. Token
  counts and accuracy scale with difficulty. Accuracy falls as the player moves faster. Head, chest and
  hips turn by IK to keep facing the player ("focus tracking"). Charges and lunges check the
  environment. https://www.gamedeveloper.com/design/cyber-demons-the-ai-of-doom-2016-
- A short delay before each attack makes being hit feel fair. A projectile tell: gather, a sound, a
  flash, then the shot. Difficulty comes from several clear questions at once, not from confusion.
  https://gamedeveloper.com/design/enemy-attacks-and-telegraphing

### Animation

- The longer the anticipation, the bigger the payoff the player expects. The wind-up uses twist, torque
  and a shift of weight. A big wind-up into a smaller or different action works when subtle.
  https://gamedeveloper.com/design/adding-weight-to-your-game-design-part-2-anticipation
- Overshoot and follow-through: no primary page on them was read (the one found failed, see below). The
  5 to 15 % overshoot in Track M3 is this plan's own starting value, to tune on the probe.
- Procedural animation with few keys and springs: the GDC Vault pages of David Rosen's "Animation
  Bootcamp: An Indie Approach" (https://www.gdcvault.com/play/1020583/Animation-Bootcamp-An-Indie-Approach)
  and "The Rain World Animation" (https://www.gdcvault.com/play/1023475/The-Rain-World-Animation) were
  read but hold only abstracts. Their techniques are not cited here.

### Effects

- Soft particles: multiply particle alpha by the clamped, scaled difference between scene depth and
  particle depth, so a sprite fades where it meets a surface instead of cutting a hard line. Low
  resolution particle buffers turn sharp edges blocky and shimmering when animated; soft edges survive
  low resolution. https://developer.nvidia.com/gpugems/gpugems3/part-iv-image-effects/chapter-23-high-speed-screen-particles
- Always use soft particles for sprites that clip into surfaces. Push the billboard toward the eye by its
  radius (in clip space, so it does not grow) and fade by a sphere-shaped depth (smoothstep on the squared
  distance from the centre), which gives the sprite volume. Flat, static planes look worst. Small fast
  sparks add depth. https://realtimevfx.com/t/vfx-for-vr-whats-still-working-and-what-does-not/2539
- Trails: a ribbon erodes per quad over its life; fade alpha at both ends so a panning texture does not
  clip; a steep alpha gradient makes a trail start behind the projectile.
  https://realtimevfx.com/t/shannon-berke-lol-fx-knowledge-share/1133?page=7
- A semi-realistic shockwave uses light, desaturated colours, randomised particle colour, size and
  shape, an anticipation effect before the hit, and camera shake.
  https://80.lv/articles/how-to-create-a-semi-realistic-shockwave-attack-effect-in-unreal-engine
- A stomp dust effect throws small rocks out with the dust (page read, little detail).
  https://80.lv/articles/impactful-anime-style-stomp-dust-vfx-created-with-unity

### What this means here

- Difficulty from variety, tracking and mixups, not from damage. Damage numbers stay.
- Tells stay readable: no wind-up under the Dark Souls floor of 0.34 s for signal plus attack. Fast
  moves get their speed from shorter recovery and chaining, not from unreadable wind-ups.
- Moves come from the parts the body has, and land with shapes the drawn parts make.
- Dust and spit: fewer, larger, soft, lit, depth-faded sprites. Droplets stretched along their motion.

## The weird terrain rule

It applies to all four tracks.

- **Ground is `floor_or`.** Any height an attack, a pose or an effect reads goes through
  `fauna::cave::floor_or(cave, at, surface)`, where `surface` is the existing height source
  (`fauna::ground::Heights`, `Terrain::height`). In a cave that is the chamber floor, never the hill
  above. An `effects` system cannot import `fauna` (layer rule), so the thrower passes the ground plane
  with the message (Track M4).
- **Moves check they fit before they start.** A charge needs a run of clear ground: the mind probes
  (`fauna/mind/probe.rs`: cliffs, deep water, banks) and the whiskers (`fauna/mind/whisk.rs`: rocks,
  trees, props) along its way. It stops at a wall or a drop, never runs off a ledge. A leap lands on
  ground it can reach (rise within its jump height, no roof under its arc, no drop). A move that needs
  room (rear, leap, spin) is not picked under a low cave roof or against a wall.
- **Hit shapes test real geometry.** Against the robot hurtboxes in 3D, the robot's real height, and the
  ground under the robot, not a flat plane at the animal's feet. Area shapes (slam disc, ground wave,
  tail arc) follow the ground height.
- **Nothing clips or floats.** Every drawn part stays above the floor and below the roof through every
  move. Planted feet stay on the ground.
- **Effects land where they land.** Dust and debris start on the ground under each foot, settle on it,
  and slide on a slope steeper than their friction angle. Spit splashes at its true hit: ground, rock,
  trunk, cave wall or robot, oriented to that surface.
- **Shallow water.** A stomp or slam in water throws spray, not dust (`world::Surface`, the water
  spray of `src/effects/water/`). Flecks already treat the sea level as ground.

Shared test fixtures (each track writes its own copy in its own test files, so no file is shared):
`hills(at)` as in `src/fauna/attack/tests_wave.rs`, a 25 degree plane, a ledge of 3 m, a cave `CaveBound`
with a tilt of 0.15 and a floor 20 m under the surface, and a pillar collider 1.5 m off the path.

## Tracks

Four tracks, one agent each, each in its own worktree from the base branch. No two own the same file.
The lead compiles, merges in the order M1, M3, M2, M4, and registers new probe stages in
`examples/probe/stages.rs` and `examples/probe/main.rs` (no track edits those two files).

### Contract between the tracks

Fixed here so the tracks can work without each other.

**New moves (Track M1).** Network codes 9 to 15 are free below `BOSS_ATTACK` 16
(`crates/net/src/wire/field.rs`), so no protocol bump:

| Code | Move | Kind | Body | Hit shape |
| --- | --- | --- | --- | --- |
| 9 | `Slam` | Trample | walks, mass over `TRAMPLE_KG`, torso longer than it is tall | disc of the torso footprint on the ground, plus a short ring |
| 10 | `Rear` | Trample | walks, has front legs, over `TRAMPLE_KG` | two forefoot discs, one after the other (left, then right, 0.2 to 0.35 s apart) |
| 11 | `Spin` | Sweep | tail at least half the body length | the tail rods swept over a full turn, at the tail tip height over the ground |
| 12 | `Leap` | Bite | walks, hunter, mass under 400 kg | the jaws and forefeet at the landing point |
| 13 | `Toss` | Charge | horns | the horn rods, short range, upward push |
| 14 | `Rush` | Bite | 6 or more legs, or a long low body (`Slither` or legs under 0.3 of the length) | the head rods along a fast straight run of 2 to 4 body lengths |
| 15 | `Dive` | Bite | `Locomotion::Fly` | the head and feet rods along a dive path |

**New boss specials (Track M1).** Codes 3 to 5 of `BossSpecial`, sent as 19 to 21:

| Code | Special | Body | What it does |
| --- | --- | --- | --- |
| 3 | `Roar` | any boss with a mouth | a cone ahead, 1.5 body lengths: the robot staggers 0.5 s unless guarding; a cave wall stops it |
| 4 | `Quake` | walks, over 2 t | rears high and drops both forefeet: two rings 0.4 s apart, the second faster |
| 5 | `Pounce` | walks | a leap onto where the robot will be, a disc on landing |

**Variants (Track M2 picks them, Track M3 draws them).** A new field on `Attacking`
(`timing.rs`, owned by M1): `hold: f32`, extra seconds held at the peak of the wind-up (a delayed
attack). A feint is a move with `hold` and no active span, `Attacking::feint: bool`. Both are set by
`fight::brain` (M2) through a constructor M1 provides: `Attacking::varied(mv, maker, world, (hold, feint))`.
On the network the hold is drawn from the animal key and the start time, so every machine gets the same.

**Poses (Track M3).** `fauna::attack::brace` (owned by M3) gains `pub fn moved(attack: &Attacking,
length: f32) -> Brace`, matching on `attack.mv` with the names above. Until M3 lands, `brace` keeps
`shaped(attack.kind, ...)`, so M1's moves are drawn as their kind.

**Effects (Track M4).** `effects::fleck::Fling` gains `ground: Option<(Vec3, Vec3)>` (a point and the
unit up of the ground under the throw, in render space). `effects::combat::Quake` gains the same field.
Throwers in `fauna` fill it from `floor_or`. M1 keeps using the existing shocks (`Step`, `Stomp`,
`Splash`) and writes `ground: None` until M4 lands; the lead fills them in at merge, or M4 does in its
second pass.

### Track M1: a body-coherent move library

**Goal.** Seven new moves and three boss specials, each from the parts the body has, each with wind-up,
active and recovery times from the body size and the gravity, and hit shapes from its drawn parts.

**Files it owns.**

- `src/fauna/attack/fight/moves.rs`, which becomes `src/fauna/attack/fight/moves/` (`mod.rs`, `tune.rs`
  with the beat table moved out of `fight/tune.rs`: `MOVES`, `CHAIN`, `SNAP_LENGTH`, and new entries,
  `fits.rs` for the terrain checks, `tests_moves.rs` moved here).
- `src/fauna/attack/kinds.rs`, `anatomy.rs`, `span.rs`, `touch.rs`, `land.rs`, `timing.rs`,
  `tune.rs` (the attack tune: new constants only, with units).
- `src/fauna/attack/boss_special.rs`, `boss_acts.rs`, `boss_charge.rs`, new `boss_roar.rs`,
  `boss_quake.rs`, `boss_pounce.rs`.
- New `src/fauna/attack/area.rs`: area hit shapes (ground disc, arc, cone) that test the robot
  hurtboxes against the ground under the robot.
- `src/fauna/cave/mod.rs`, only to add a `CaveBound::roof(at) -> f32` if the cave plan gives a chamber
  height (`world/caves/details.rs` reads `node.ry`); else a move needing room is refused in every cave.
- Tests: `tests_attack.rs`, `tests_reach.rs`, `tests_touch.rs`, `tests_blow.rs`, `tests_boss_beat.rs`,
  `tests_boss_body.rs`, new `tests_area.rs`, `tests_fit.rs`.

**Does not touch.** `fight/tune.rs` except to remove the three moved constants (one deletion hunk at its
top). `fight/turns.rs`, `fight/combo.rs`, `fight/plan.rs`, `pounce.rs`, `boss_plan.rs`, `boss_mind.rs`
(M2). `brace.rs` and `src/fauna/motion/` (M3). `boss_fx.rs`, `boss_arc.rs`, `boss_dust.rs`, `wave.rs`,
`src/effects/` (M4).

**Steps.**

1. Times from physics. Wind-up stays `timing::wind`. Each move's share follows its mass in motion: a
   slam or rear lifts the body's centre by a share of the hip height, so its wind-up is at least the
   rise time `sqrt(2 h / g)`; the fall is the free fall from that height, at least, as `FALL` does now.
   A leap's flight is `2 v sin(a) / g` with `v` from the hunter's top speed. A spin's turn time follows
   the tail's moment of inertia. Recovery for heavy moves stays long (the punish window); light moves
   recover in 0.6 to 1.0 wind-ups.
2. Hit shapes. Make the blow test the swept path of each striking rod between two frames (as
   `combat::sweep` does for blades), not one frame's position, so a fast tail or a leap does not
   tunnel. Area shapes in `area.rs` take the robot's hurtboxes and the ground height under the robot.
3. Fit checks in `moves/fits.rs`: a charge, rush or toss needs clear run room (mind probe and whisker
   distances, both on `Beast` already), a leap and a pounce need a landing point on `floor_or` within
   jump height and no drop or roof, a rear, quake or leap needs room under the roof, a spin needs no
   collider within the tail length.
4. Boss specials, each a file. Roar uses the line of sight (a cave wall stops it). Quake reuses
   `wave::Wave` through its existing spawn function. Pounce aims at the robot plus its drift, as
   `boss_plan` does.
5. `Attacking::varied` and the `hold` and `feint` fields for M2.

**Tests that prove it.**

- `fight::moves::tests_moves`: each new move is offered exactly to the bodies in the table (fixtures from
  `motion/fixtures*.rs`: quadruped, long low, six-legged, flyer, tailed, horned, 2 t boss).
- `attack::tests_area`: a slam disc hits a robot standing on the ground beside the torso, misses one
  0.8 m higher on a ledge and one behind a pillar; on the 25 degree plane it hits a robot downslope at
  ground level, not one at the animal's foot height.
- `attack::tests_fit`: a charge or rush toward the 3 m ledge is refused or stops 1 body length short; one
  toward a pillar stops at the whisker distance; a leap is refused onto ground higher than its jump
  height and under a cave roof lower than the arc; a spin is refused with a trunk within the tail
  length; every move offered in a tilted `CaveBound` keeps its drawn parts within the chamber.
- `attack::tests_touch`: a tail swept fast between two frames past the robot still lands.
- `attack::tests_boss_beat`: every wind-up is at least `WIND_FLOOR`; a 1 m and a 4 m body under 9.8 and
  22 m/s² give the beats stated in the tune docs.
- Roar: the stagger applies within the cone in the open and not through a cave wall.

**Probe.** `play-fight` and `play-pack` after merge; `zoo` for the bodies. The lead adds a stage
`play-moves` (file `examples/probe/playmoves.rs`, written by M1) that spawns one animal of each body in
the table and forces each move, on flat ground, on the 25 degree slope and in a cave, with shots at the
peak of the wind-up and at contact.

**Risks.** Hit shapes depend on M3's poses: test with the brace of the move's kind. `Kind` keeps its six
values, so `SHARE` and `COMMIT` stay valid. Network replay of non-boss moves goes through the existing
`Attack.kind` byte: `net/hunt/field/attacks.rs` decodes with `Move::of_code`, so new codes pass once `Move::CODES` lists them.

### Track M2: the fight brain

**Goal.** Animals pick the right move for where the player is and what the player does, track during the
wind-up then commit late, string moves, punish from behind and the flanks, mix in delays and feints,
grow enraged, and share attack tokens in a pack. The "Combat" setting scales all of it.

**Files it owns.**

- New `src/fauna/attack/fight/brain.rs` (and `brain/` if it grows: `pick.rs`, `read.rs`, `rage.rs`,
  `tune.rs`): scoring of moves by distance, angle, the player's state and the ground.
- `src/fauna/attack/fight/tune.rs` (all but the three constants M1 removes), `fight/turns.rs`,
  `fight/combo.rs`, `fight/plan.rs`, `fight/beat.rs`, `fight/mod.rs`.
- `src/fauna/attack/pounce.rs` (`open` calls the brain), `boss_plan.rs`, `boss_mind.rs`, `poised.rs`
  (the enrage trigger on poise breaks).
- `src/fauna/mind/stand.rs`, `src/fauna/steer.rs` (look and keep during a fight), and
  `src/fauna/motion/root.rs` (the turn of a planted body toward its aim).
- Tests: `fight/tests_turns.rs`, `fight/tests_combo.rs`, new `fight/tests_brain.rs`,
  `fight/tests_track.rs`, `tests_pounce.rs`, `tests_close.rs`, `tests_rest.rs`.
- New probe file `examples/probe/playboss.rs`.

**Does not touch.** Move definitions, hit shapes and timing (M1). Poses (M3). Effects (M4).
`src/combat/tune.rs` (player dodge and stamina: owner decision 3).

**Steps.**

1. **Pick by situation.** Score each move that fits: reach against distance, the robot's angle (front,
   flank, behind), the move's coverage (a spin or a slam covers a robot behind or beside), how many
   times the move was used lately (variety), and the player's state from `combat::Evade` (dodge count in
   the last 3 s), `combat::Swing` (the robot winding up a heavy blow) and stamina low. Pick by weighted
   roll, so it stays unpredictable. Turn-and-punish: a robot behind for more than 0.6 s draws a sweep,
   a spin, a rear-kick turn or a hop to face it.
2. **Tracking.** While winding up, a planted body pivots on its feet toward the robot at a rate from its
   grip and size (a step turn: about one stride angle per stride time), faster than today's heading
   spring, up to a commit share that depends on the move: 0.85 for bites and swipes, 0.6 for charges,
   0.5 for slams and leaps (the big tells commit early, the light ones late). After commit, lunges and
   bites may still turn up to 15 degrees through the strike. The boss leads by the drift as now.
3. **Combos for every hunter.** Two to three steps for hunters and defenders over 30 kg, built from the
   moves they have (bite into swipe, swipe into rake, lunge into spin). The boss gets combos for the new
   specials (roar opener, pounce into quake, spin into charge). The last step keeps the long recovery.
4. **Delays and feints.** On Normal, 20 % of attacks hold at the wind-up peak for 0.2 to 0.5 wind-ups;
   more after the player dodged early twice. On Hard, feints that end in a real second attack. Never
   two holds in a row.
5. **Enrage.** After a share of health lost or a run of poise breaks: shorter waits between combos,
   more delays, phase 2 combos, voice and breath tell it (no glowing marks: "what the player sees is
   real"). It ends after a set time, then the animal is tired: slower, longer openings (Monster Hunter's
   exhausted state).
6. **Tokens.** Per robot: melee tokens and one ranged token (spit, roar). `ATTACKERS` becomes a table by
   setting: Relaxed 1, Normal 1 melee plus 1 ranged, Hard 2 melee plus 1 ranged. A waiter closer and in
   front may take a token from one that is still closing. Waiting animals circle on ground the mind
   probes accept (no ring point over a ledge, in deep water, or outside `CaveBound::hold`).
7. **Settings hook.** One table in `fight/tune.rs` per level: grit, delay odds, tokens, commit shares,
   enrage on or off. Relaxed keeps today's feel.

**Tests that prove it.**

- `fight::tests_brain`: with the robot behind, a tailed body picks a sweep or spin over a bite in most
  rolls; a body without a tail turns; a robot that dodged twice raises the hold odds; Relaxed never
  holds.
- `fight::tests_track`: a robot that steps 2 m sideways at 0.5 of the wind-up is still faced at commit
  for a bite, not for a slam; on the 25 degree plane and in a tilted `CaveBound` the pivot keeps the feet
  planted (no foot moves more than 2 cm while pivoting).
- `fight::tests_turns`: tokens by setting; a stolen token; waiters never placed over the ledge fixture
  or outside a `CaveBound`.
- `fight::tests_combo`: each boss combo is makeable by at least one boss body; the last step keeps the
  long rest; no wind-up under `WIND_FLOOR` at Hard.
- `tests_close`: a charging boss on the ledge fixture stops before the drop.

**Probe.** New `play-boss` stage (`examples/probe/playboss.rs`): a boss fight on seed 1 where the robot
strafes, stands behind, and dodges early; shots every 0.25 s through two combos, also on a hillside and,
with the cave base, in a chamber. Look for: the boss turning to face a strafing robot, a delayed swing,
a punish when the robot stands behind.

**Risks.** Two machines must pick the same delay: draw it from the animal key and start time. Faster
pivots must not slide planted feet (`motion/tests_legs.rs`, `tests_cross.rs` must hold). `root.rs` also
drives walking: change only the planted case.

### Track M3: procedural attack animation

**Goal.** Every move reads as weight: anticipation that pulls the other way, a fast strike, overshoot
past the target, follow-through of neck and tail, and a settle. Head leads a bite, tail leads a spin,
the whole body leads a slam. New poses for the new moves.

**Files it owns.**

- `src/fauna/attack/brace.rs` (the move to brace map, the new `moved`), new
  `src/fauna/attack/brace_moves.rs` if it outgrows 250 lines.
- `src/fauna/motion/brace.rs` (new fields: `rise` for a body lifted off its hind legs or in the air,
  `roll`, `turn` for a full spin, `hind` for hind feet in a buck), new `src/fauna/motion/curve.rs`
  (anticipation, snap and overshoot curves as damped springs), `motion/pose.rs`, `motion/strand.rs`
  (neck and tail lag), `motion/jolt.rs`, `motion/tune.rs`.
- Tests: `tests_brace.rs`, `tests_pose.rs`, `motion/tests_*` it touches, new `motion/tests_curve.rs`,
  `motion/tests_moves_ground.rs`.
- New probe file `examples/probe/poses.rs`.

**Does not touch.** `motion/root.rs` (M2). Move definitions and timing (M1). Effects (M4).

**Steps.**

1. Replace `spans`' smoothsteps with curves: a small counter-move at the start of the wind-up (head
   dips before it rears, weight forward before it shifts back), a hold at the peak (for `hold`), a strike
   that accelerates into contact, an overshoot past the strike pose that springs back, then the
   recovery. The spring is damped below critical, its frequency from the body (`motion/tune.rs` already
   scales 3 Hz at 1 kg to 0.9 Hz at a tonne).
2. Overlap: the neck and tail chains lag the body by a spring (`strand.rs`), so the tail whips after a
   spin stops and the head drops after a slam.
3. Poses for the new moves: slam (rise on the hind legs, fall flat, legs splay, torso squash), rear (body
   up on the hind legs, forefeet one after the other), spin (a full turn about the hips, tail leading,
   feet stepping), leap (crouch, arc, land with the legs taking the load), toss (head down then up),
   rush (low, fast legs), dive (wings folded), roar (head up then thrust forward, jaw wide, chest
   swelling).
4. Ground: lift and arc heights are clamped to `floor_or` and the roof. Feet that should stay planted
   stay on the ground; feet that land (slam, leap, rear) land on the height under them.
5. The feint and the delay: the peak pose held with a tremble, so a held attack still reads as loaded.

**Tests that prove it.**

- `motion::tests_curve`: overshoot past the strike pose is between 5 and 15 % and settles within one
  recovery; the wind-up starts with a counter-move of the opposite sign.
- `attack::tests_brace`: for every move, the striking part reaches its farthest point inside the active
  span, not before.
- `motion::tests_moves_ground`: for every move on flat ground, the 25 degree plane, `hills`, and a tilted
  `CaveBound` with a 3 m roof: every drawn part stays above the floor (2 cm slack) and under the roof at
  every frame, planted feet move less than 2 cm, and landing feet end on the floor.
- The existing motion tests hold: `tests_legs`, `tests_cross`, `tests_hill`, `tests_carcass`.

**Probe.** New stage `poses` (`examples/probe/poses.rs`): each body of the `zoo` makes each of its moves,
frozen at counter-move, peak, contact, overshoot and settle, on flat ground and on a slope. Look for
the tail and neck trailing the body, and no part in the ground.

**Risks.** Overshoot changes where parts are at contact: M1's hit tests and `tests_reach` may move. A
full spin through `yaw` must not twist leg IK (feet must step, not slide).

### Track M4: effects that look real

**Goal.** Spit is a glossy stretched projectile with a trail, droplets and a splash with a wet mark.
Stomps and slams throw soft lit dust, a ground ring, cracks laid on the ground, and debris that tumbles,
bounces and settles, in the soil colour. Everything reads at 540 rows: soft round sprites, not squares.

**Files it owns.**

- `src/effects/fleck/` (all): flecks gain motion stretch, a rock shape for debris, a bounce and settle
  and slide on slopes, and the `ground` plane field on `Fling`.
- `src/effects/combat/` (all): `Quake` gains `ground`; puffs become soft sprites; cracks are laid on the
  ground plane.
- New `src/effects/soft/` (material, `soft.wesl`, pool, tune): one pooled mesh of camera-facing soft
  quads with a radial alpha falloff, lit by the sun and ambient light of the scene, faded by the depth
  prepass where it exists (`prepass_depth`) and by height over the ground plane where it does not.
- `src/fauna/attack/boss_fx.rs`, `boss_arc.rs` (spit flight against colliders as well as the ground),
  `boss_dust.rs` (bursts on `floor_or`, the cave floor's colour), `wave.rs` (lay its vertices on
  `floor_or`).
- Tests: `effects/fleck/tests_fleck.rs`, `effects/combat/tests_*`, new `effects/soft/tests_soft.rs`,
  `fauna/attack/tests_boss_arc.rs`, `tests_wave.rs`.
- New probe file `examples/probe/fx.rs`.

**Does not touch.** Move logic, poses, the brain. `src/render/` (the camera shake and the low-res
target stay as they are).

**Steps.**

1. **Soft sprites.** A procedural radial alpha (no texture file: a smoothstep on the distance from the
   quad centre in the shader), the billboard pushed toward the eye by its radius, depth fade when the
   prepass is on, else alpha by height over the ground plane. Lit: the colour times the scene's sun and
   ambient light, not unlit. One draw call, a fixed pool, nothing allocated per frame.
2. **Stomp and slam dust.** 6 to 12 large sprites (0.5 to 2 m, scaled by the shock's reach), rolling out
   along the ground and rising, slowing by the planet's air, living 1.2 to 2.5 s, in the soil colour
   lightened. A low fast skirt of smaller sprites at the ring. The `wave.rs` ridge gets a soft top edge.
   Cracks: dark decals whose vertices lie on the ground plane, fading over 3 to 6 s. In shallow water,
   spray instead of dust.
3. **Debris.** 6 to 10 chunks of jittered low-poly rock (one shared mesh, several scales), spinning,
   one bounce with restitution 0.25, then settle; on ground steeper than the friction angle they slide
   down, then rest and fade. Sizes from the shock's reach, colour from the soil.
4. **Spit.** One shared glob mesh (no new asset per spit). The glob stretches along its velocity by its
   speed. The trail is a ribbon of 6 to 10 past positions, camera-facing, tapering, alpha fading to 0 at
   both ends. Droplets shed in flight fall under gravity, stretched by speed. The flight tests the
   ground, the robot, and colliders (a cast per step against `world::ANIMALS`-free solids, as
   `mind/whisk.rs` does, in its own avian-gated system). The splash: stretched droplets thrown along the
   reflected velocity, a wet mark laid on the hit surface (ground, wall, trunk) by its normal, glossy,
   fading over 6 to 10 s; on the robot, a wet sheen is out of scope, just droplets.
5. **Low resolution.** Every sprite at least 6 rows (`LEAST_ROWS` exists). Fewer, larger particles. No
   flat-colour hard quads for dust or splash (the hit stars stay, they are a chosen look).

**Tests that prove it.**

- `effects::soft::tests_soft`: alpha is 0 at the quad edge and highest at the centre; a sprite sitting
  on the ground plane has zero alpha where it meets it; the pool never grows.
- `effects::fleck::tests_fleck`: a chunk thrown on the 25 degree plane slides down and comes to rest; on
  flat ground it bounces once and rests; with a `ground` plane 20 m under the terrain (a cave) it lands
  on that plane, not on the terrain; a droplet's drawn length grows with its speed.
- `fauna::attack::tests_boss_arc`: a glob ends on a pillar collider before the ground behind it, on a
  cave wall, and on the floor of a tilted `CaveBound`; the splash normal is the surface's.
- `fauna::attack::tests_wave`: in a cave every ring vertex lies on the chamber floor.
- `effects::combat::tests_look`: crack vertices lie on the ground plane on the slope.
- A cost test: 4 stomps and 6 spits at once stay within one draw call per pool.

**Probe.** New stage `fx` (`examples/probe/fx.rs`): a stomp, a slam and a spit on sand, grass, a 25
degree slope, shallow water and a cave floor, by day and at night, shots at 0.1, 0.4, 1.0 and 2.5 s.
Look for: round soft dust with no stair-step edges, dust darker at night, no hard line where dust meets
the ground, debris resting on the slope, the spit trail tapering, the splash on the wall it hit.

**Risks.** Depth fade needs the prepass: without SSAO the fallback must still hide the ground line.
Sorting translucent sprites against the water and the grass blades. Overdraw of large sprites near the
camera: fade sprites within 2 m of the eye. The `Fling` field change breaks every thrower until filled:
M4 updates all callers in `fauna` it owns and lists the others for the lead (`grep -rn "Fling {"`).

## Owner decisions

1. **How much harder Normal gets.** Proposal: Normal gains the new moves, tracking, delays and one ranged
   token; Relaxed stays close to today; Hard adds feints, a second melee token and enrage.
2. **Damage.** Proposal: no change to damage. Difficulty from variety and timing only.
3. **The dodge.** 0.3 s untouchable, 25 stamina. Proposal: leave it. If fights are still easy after this
   plan, raise `DODGE_COST` before touching the i-frames.
4. **The roar.** A 0.5 s stagger that takes control away. Proposal: only within 1.5 body lengths, only
   for the boss, blocked by a raised guard.
5. **Depth prepass.** Soft dust looks best with depth fade, which needs `DepthPrepass` always on in
   gameplay (today only with SSAO). Proposal: try the height fallback first; switch the prepass on if the
   probe shows hard lines.
6. **Base branch.** Start from `fix-caves-leaves` so cave fights are testable (lead decision).
7. **Network.** New moves fit codes 9 to 15 and specials 19 to 21: no protocol bump. A later move past
   15 needs `BOSS_ATTACK` moved and the protocol bumped.

## Lead

1. Spawn the four tracks in parallel, each in its own worktree from the base branch.
2. Merge M1, then M3, then M2, then M4. Compile and run each track's tests and the probe stages it names.
   Resolve the `fight/tune.rs` hunk between M1 and M2 at merge. After M4, fill `ground` in any `Fling`
   and `Quake` writer still at `None`.
3. Register the stages `play-moves`, `poses`, `play-boss`, `fx` in `examples/probe/stages.rs`.
4. Owner playtest: a pack of hunters, a tailed grazer that stands its ground, the boss on a hillside, a
   cave fight.

## Sources

Read:

- https://www.siliconera.com/challenges-designing-animating-monsters-monster-hunter/
- https://hotpockethpe.neocities.org/essays/mhcohost
- https://www.gamedeveloper.com/game-platforms/anatomy-of-an-enemy-attack-in-dark-souls-3
- https://www.gamedeveloper.com/design/cyber-demons-the-ai-of-doom-2016-
- https://gamedeveloper.com/design/enemy-attacks-and-telegraphing
- https://gamedeveloper.com/design/adding-weight-to-your-game-design-part-2-anticipation
- https://developer.nvidia.com/gpugems/gpugems3/part-iv-image-effects/chapter-23-high-speed-screen-particles
- https://realtimevfx.com/t/vfx-for-vr-whats-still-working-and-what-does-not/2539
- https://realtimevfx.com/t/shannon-berke-lol-fx-knowledge-share/1133?page=7
- https://80.lv/articles/how-to-create-a-semi-realistic-shockwave-attack-effect-in-unreal-engine

Read, with little content:

- https://www.gdcvault.com/play/1020583/Animation-Bootcamp-An-Indie-Approach
- https://www.gdcvault.com/play/1023475/The-Rain-World-Animation
- https://80.lv/articles/impactful-anime-style-stomp-dust-vfx-created-with-unity

Failed, not cited:

- https://developer.download.nvidia.com/whitepapers/2007/SDK10/SoftParticles_hi.pdf (PDF text not extracted)
- https://www.researchgate.net/publication/200019094_Spherical_billboards_and_their_application_to_rendering_explosions (403)
- https://moro.davidumoru.me/lesson/follow-through (404)
- https://mhworld.kiranico.com/guide/understanding-monster (404)
- https://www.gameaipro.com/GameAIPro/GameAIPro_Chapter36_Behavior_Selection_Algorithms.pdf (404)
- https://realtimevfx.com/t/vfx-tips-from-the-realtimevfx-community/1033 (404)
- https://www.gamedeveloper.com/design/the-quest-for-the-perfect-telegraph-in-games (a list, no article)
- https://www.gdcvault.com/play/1023313/Animation-Bootcamp-An-Indie-Approach (another talk)

## Decisions (2026-12-03)

The lead took the proposed answers, since the owner asked for harder fights through more and better
attacks: Relaxed stays close to today, Normal gains the new moves, tracking and delays, Hard adds feints, a
second melee attacker and enrage. Damage is unchanged. The dodge is unchanged. The roar staggers only from
a boss, within 1.5 body lengths, and a raised guard blocks it. Effects try the height fade first. Moves stay
within network codes 9 to 15 and boss codes 19 to 21. Tracks start from `fix-caves-leaves` at `fada3623`.
