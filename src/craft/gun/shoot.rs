//! Tracer spawning: each fired round becomes a glowing bolt, stretched to the look of its kind and
//! glowing the colour of its load, flying at the speed and with the drop of its gun and the power
//! of its draw.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::load::Load;
use super::load::tune::BURST_RADIUS;
use super::tune::{BULLET_DROP, FLIGHT, LOB_DROP};
use super::{Ammo, BulletTracer, GunKind, ShotFired};
use crate::avatar::Own;
use crate::screens::Screen;

/// Returns how the shared bolt mesh is stretched for a round of `kind`: a long beam, a short fat
/// shell, a long thin arrow, the plain bolt for bullets.
fn bolt(kind: GunKind) -> Vec3 {
    match kind {
        GunKind::ChargeBeam => Vec3::new(1.5, 1.5, 8.0),
        GunKind::Launcher => Vec3::new(4.0, 4.0, 0.4),
        GunKind::Bow => Vec3::new(0.7, 0.7, 2.2),
        _ => Vec3::ONE,
    }
}

/// Returns the radius of the burst of a round of `load` for `ammo` from a gun whose own blast is
/// `own` metres: a shell keeps its own, an explosive bullet or arrow bursts, other rounds do not.
fn blast(own: f32, ammo: Ammo, load: Load) -> f32 {
    match (load, ammo) {
        (Load::Explosive, Ammo::Arrow) => BURST_RADIUS[1],
        (Load::Explosive, _) => BURST_RADIUS[0],
        _ => own,
    }
}

/// Returns the linear RGB colour a tracer of `shot` glows: the colour of its load, or of its stone
/// for a plain round.
fn glow(shot: &ShotFired) -> [f32; 3] {
    shot.load.hint().unwrap_or(shot.ammo.linear())
}

/// Returns the speed a round of `kind` leaves the muzzle at with `power` of a full draw, in metres
/// per second, and how fast it falls, in metres per second squared: a shell or an arrow is lobbed
/// and falls faster than a bullet.
pub fn flight(kind: GunKind, power: f32) -> (f32, f32) {
    let stats = kind.stats();
    let drop = match stats.ammo {
        Ammo::Shell | Ammo::Arrow => LOB_DROP,
        _ => BULLET_DROP,
    };
    (stats.speed * power.clamp(0.0, 1.0).sqrt(), drop)
}

/// Builds and spawns a single tracer entity for `shot`.
fn spawn_one(
    commands: &mut Commands,
    (mesh, mat): (Handle<Mesh>, Handle<StandardMaterial>),
    shot: &ShotFired,
    shooter: Option<Entity>,
) {
    let dir = shot.dir.normalize_or(Vec3::NEG_Z);
    let stats = shot.kind.stats();
    let power = shot.power.clamp(0.0, 1.0);
    let (speed, drop) = flight(shot.kind, power);
    let tracer = BulletTracer {
        prev: shot.origin,
        pos: shot.origin,
        vel: dir * speed,
        life: FLIGHT,
        damage: stats.damage * power,
        ammo: shot.ammo,
        load: shot.load,
        shooter: shot.local.then_some(shooter).flatten(),
        blast: blast(stats.blast, stats.ammo, shot.load),
        drop,
        range: stats.range,
        flown: 0.0,
        local: shot.local,
    };
    let at = Transform::from_translation(shot.origin)
        .with_rotation(Quat::from_rotation_arc(Vec3::Z, dir))
        .with_scale(bolt(shot.kind));
    let look = (Mesh3d(mesh), MeshMaterial3d(mat), NotShadowCaster);
    commands.spawn((tracer, look, at, DespawnOnExit(Screen::Gameplay)));
}

/// Spawns glowing [`BulletTracer`] entities for every [`ShotFired`] message.
pub fn spawn_tracers(
    mut commands: Commands,
    mut shots: MessageReader<ShotFired>,
    own: Own,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut bolt: Local<Option<Handle<Mesh>>>,
) {
    let shooter = own.body().map(|(player, _)| player);
    for shot in shots.read() {
        let mesh = bolt
            .get_or_insert_with(|| meshes.add(Cuboid::new(0.024, 0.024, 0.36)))
            .clone();
        let rgb = glow(shot);
        let emissive = LinearRgba::rgb(rgb[0] * 4.5 + 1.4, rgb[1] * 4.5 + 1.0, rgb[2] * 4.5 + 0.6);
        let mat = materials.add(StandardMaterial {
            base_color: Color::linear_rgb(rgb[0], rgb[1], rgb[2]),
            emissive,
            ..default()
        });
        spawn_one(&mut commands, (mesh, mat), shot, shooter);
    }
}
