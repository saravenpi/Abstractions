//! The ground blows of a slam and a rear on the local robot. A slam drops the torso flat: as it lands
//! it shakes the disc of ground under it and sends a short ring of dust past it. A rear brings its
//! forefeet down one after the other, each shaking a disc of ground under it. A disc strikes the robot
//! only through the real ground under the robot (see [`super::area`]), once per attack, and a blow
//! through the ground cannot be parried. Both buck off a robot riding the back of the body
//! (see [`super::buck`]).

use bevy::ecs::system::SystemParam;
use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::Dead;
use super::area::{Disc, Ground};
use super::boss_dust::ground_colour;
use super::buck::bucks;
use super::fight::moves::Move;
use super::fight::moves::beat::rear_gap;
use super::fight::moves::tune::{REAR_DISC, SLAM_RING};
use super::foe::foe_of;
use super::land::landing;
use super::span::Drawn;
use super::timing::Attacking;
use super::touch::framed;
use super::wave::{self, Wave};
use crate::avatar::blow::Blow;
use crate::avatar::hurt::Hurtboxes;
use crate::fauna::Frozen;
use crate::fauna::beast::Beast;
use crate::fauna::cave::floor_or;
use crate::fauna::mind::ring::slot;
use crate::fauna::shelter::Struck;
use crate::fauna::tune::MAX_STEP;
use crate::life::Species;
use crate::player::Player;
use crate::space::Anchor;
use crate::world::Terrain;

/// What the ground blows read and write.
#[derive(SystemParam)]
pub struct Slams<'w, 's> {
    /// Spawns the ring of dust of a slam.
    commands: Commands<'w, 's>,
    /// Frame clock.
    time: Res<'w, Time>,
    /// The planet the animals stand on.
    terrain: Res<'w, Terrain>,
    /// Current render anchor.
    anchor: Res<'w, Anchor>,
    /// The local robot.
    robot: Query<'w, 's, &'static Transform, With<Player>>,
    /// The hurtboxes of the local robot.
    hurt: Hurtboxes<'w, 's>,
    /// Meshes of the rings.
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    /// Materials of the rings.
    materials: Option<ResMut<'w, Assets<StandardMaterial>>>,
    /// Blows on the local robot.
    blows: Struck<'w, 's>,
}

/// Returns which part of a slam or a rear `attack` comes down on the ground this frame of `dt`
/// seconds, by a body `length` metres long under `gravity`: 0 for the torso of a slam, -1 and 1 for
/// the left and the right forefoot of a rear, the right [`rear_gap`] after the left.
pub fn landed(attack: &Attacking, (length, gravity): (f32, f32), dt: f32) -> Option<i8> {
    let since = attack.t - attack.thrown();
    let crossed = |at: f32| since >= at && since - dt < at && !attack.feint;
    let gap = rear_gap(length, gravity);
    match attack.mv {
        Move::Slam => crossed(attack.active).then_some(0),
        Move::Rear if crossed(attack.active - gap) => Some(-1),
        Move::Rear => crossed(attack.active).then_some(1),
        _ => None,
    }
}

/// Returns the disc of ground `side` of `beast` of `species` shakes on the ground of `height`: the
/// torso as it lies for 0, else the forefoot on that side.
fn disc(beast: &Beast, species: &Species, side: i8, height: &dyn Fn(Vec2) -> f32) -> Disc {
    let (body, drawn) = (&species.body, Drawn::of(beast, species));
    let feet = body.legs.iter().zip(&beast.motion.feet);
    let fore = feet.filter(|(leg, _)| leg.rank == 0 && leg.side == side);
    let at = fore.map(|(_, foot)| foot.at).next();
    let flat = at.unwrap_or(beast.motion.root.at).xz();
    let radius = match side {
        0 => drawn.fore().max(drawn.aft()),
        _ => REAR_DISC * body.length,
    };
    Disc {
        centre: Vec3::new(flat.x, height(flat), flat.y),
        radius,
    }
}

/// Sends the short ring of dust of the slam of `beast` of `species` out past the edge of `disc`, a
/// ring already spent when the disc `struck` the robot.
fn ring(s: &mut Slams, beast: &Beast, species: &Species, (disc, struck): (&Disc, bool)) {
    let pos = beast.spot.planet(disc.centre);
    let colour = ground_colour(&s.terrain, pos);
    let reach = disc.radius + SLAM_RING * species.body.length;
    let wave = Wave::low(beast.spot, disc.centre.xz(), (disc.radius, reach), struck);
    if let (Some(meshes), Some(materials)) = (s.meshes.as_deref_mut(), s.materials.as_deref_mut()) {
        wave::spawn(&mut s.commands, (meshes, materials), wave, colour);
    }
}

/// Returns the height of the floor under `(x, z)` of the frame of `beast` on `terrain`: the floor of
/// its cave, or the ground of its planet.
pub(super) fn floor(beast: &Beast, terrain: &Terrain, at: Vec2) -> f32 {
    floor_or(beast.cave.as_ref(), at, |q| beast.spot.ground(terrain, q))
}

/// Returns true when `disc`, shaken by `beast` of `species`, strikes the local robot of `s`: its
/// hurtboxes are carried into the frame of the animal and met on the floor of its cave or the ground
/// of its planet, past the solid things its whiskers felt; or the robot rides the back of the body and
/// is bucked off (see [`bucks`]).
fn shakes(s: &Slams, (beast, species): (&Beast, &Species), disc: &Disc) -> bool {
    let boxes = s.hurt.local();
    let into = |p: Vec3| beast.spot.local(s.anchor.to_frame(p));
    let Some(hurt) = framed(boxes.as_ref(), into) else {
        return false;
    };
    let height = |p: Vec2| floor(beast, &s.terrain, p);
    let free = |way: Vec2| beast.wits.mind.solid[slot(way)];
    let ground = Ground {
        height: &height,
        free: &free,
        cave: beast.cave.as_ref(),
    };
    let root = beast.motion.root.at;
    let facing = (beast.motion.root.turn * Vec3::NEG_Z)
        .xz()
        .normalize_or(Vec2::NEG_Y);
    let drawn = Drawn::of(beast, species);
    ground.shakes(disc, root.xz(), &hurt) || bucks(&ground, &drawn, (root, facing), &hurt)
}

/// An animal that is neither dead nor frozen.
type Awake = (Without<Dead>, Without<Frozen>);

/// Lands the slams and the rears of every animal as their bodies come down: the disc each shakes
/// strikes the local robot once per attack, and a slam sends its short ring of dust.
pub fn slam(mut s: Slams, mut beasts: Query<(Entity, &Beast, &mut Attacking), Awake>) {
    let globe = s.terrain.globe().clone();
    let (Some(life), Ok(robot)) = (globe.life(), s.robot.single().copied()) else {
        return;
    };
    let (gravity, dt) = (globe.gravity() as f32, s.time.delta_secs().min(MAX_STEP));
    for (entity, beast, mut attack) in &mut beasts {
        let Some(species) = life.species.get(usize::from(beast.index)) else {
            continue;
        };
        let Some(side) = landed(&attack, (species.body.length, gravity), dt) else {
            continue;
        };
        let disc = disc(beast, species, side, &|p| floor(beast, &s.terrain, p));
        if !attack.struck && shakes(&s, (beast, species), &disc) {
            attack.struck = true;
            let foe = foe_of(
                &s.anchor,
                beast,
                (&robot, s.anchor.to_frame(robot.translation)),
            );
            let blow = landing(entity, &attack, species, &foe, gravity);
            s.blows.write(Blow {
                parryable: false,
                ..blow
            });
        }
        if side == 0 {
            ring(&mut s, beast, species, (&disc, attack.struck));
        }
    }
}
