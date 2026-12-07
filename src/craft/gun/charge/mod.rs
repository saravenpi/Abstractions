//! The blasting charge: laid with the left mouse button on the ground the robot looks at, it burns
//! its fuse for [`FUSE_LENGTH`] over [`FUSE_SPEED`] seconds and bursts. Its powder breaks the volume
//! the powder factor of the ground gives, see [`rock`], carved out of the dug ground as one sphere,
//! which every player sees, as the carve of any dig. The rubble falls in heaps around the hole, by
//! its mass. The burst booms as a shell does, and hurts every animal and robot within the distance
//! its overpressure falls to 35 kPa.

pub mod rock;
pub mod tune;

#[cfg(test)]
mod tests;

use bevy::math::DVec3;
use bevy::prelude::*;

use self::rock::{bore, broken, heaps, hurt};
use self::tune::{FUSE_LENGTH, FUSE_SPEED};
use super::ballistics::{TraceHits, TraceWorld};
use super::boom::boom;
use super::load::Load;
use crate::craft::Pack;
use crate::craft::ground::Spill;
use crate::craft::matter::{Device, Stuff, blast_mass};
use crate::craft::pack::Notice;
use crate::craft::pack::pick::bite::meets;
use crate::craft::pack::pick::limit::{kept, sealed};
use crate::craft::pack::pick::strike::struck;
use crate::craft::pack::power::{Pointed, holds};
use crate::craft::pack::tune::NOTICE;
use crate::home::Base;
use crate::player::PRIMARY;
use crate::screens::Screen;
use crate::space::{Anchor, Location};
use crate::universe::BodyId;
use crate::world::Terrain;
use crate::world::digs::Digs;
use crate::world::vox::tune::CELL;
use crate::world::vox::{Op, Vox, locate, worn_words};

/// Words the notice says when a burst leaves the ground whole: no dug ground may stand there.
pub const WHOLE: &str = "The blast leaves the ground here whole";

/// A charge laid on the ground, its fuse burning.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Fuse {
    /// The body it lies on.
    pub body: BodyId,
    /// Where it lies, in the turning frame of the body.
    pub at: DVec3,
    /// Seconds of fuse left.
    pub left: f32,
}

/// A charge bursts: on `body`, at `at` in its turning frame.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct Blasted {
    /// The body it lay on.
    pub body: BodyId,
    /// Where it lay, in the turning frame of the body.
    pub at: DVec3,
}

/// Lays the blasting charge in the hand where the left mouse button went down on the ground, and
/// lights its fuse.
fn lay(
    (buttons, pointed): (Res<ButtonInput<MouseButton>>, Res<Pointed>),
    (anchor, location): (Res<Anchor>, Res<Location>),
    mut pack: ResMut<Pack>,
    mut notice: ResMut<Notice>,
    mut commands: Commands,
) {
    let at = pointed.0.filter(|_| buttons.just_pressed(PRIMARY));
    let Some(at) = at.filter(|_| holds(&pack, Device::Blast)) else {
        return;
    };
    if !pack.take_count(&Stuff::Device(Device::Blast), 1) {
        return;
    }
    let left = FUSE_LENGTH / FUSE_SPEED;
    let fuse = Fuse {
        body: location.body,
        at: anchor.to_frame(at),
        left,
    };
    let scoped = DespawnOnExit(Screen::Gameplay);
    commands.spawn((Name::new("Blasting charge"), fuse, scoped));
    let line = format!(
        "Fuse lit: {left:.0} s. Stand back {:.0} m",
        hurt(blast_mass())
    );
    *notice = Notice { line, left: NOTICE };
}

/// Burns the fuse of every charge laid, and bursts each one whose fuse is burnt.
fn burn(
    time: Res<Time>,
    mut fuses: Query<(Entity, &mut Fuse)>,
    mut blasts: MessageWriter<Blasted>,
    mut commands: Commands,
) {
    for (entity, mut fuse) in &mut fuses {
        fuse.left -= time.delta_secs();
        if fuse.left <= 0.0 {
            blasts.write(Blasted {
                body: fuse.body,
                at: fuse.at,
            });
            commands.entity(entity).despawn();
        }
    }
}

/// What a burst reads and changes: the world, where the robot is, the anchor, the craters, the
/// base, and the dug ground it carves.
type Ground<'w> = (
    Res<'w, Terrain>,
    Res<'w, Location>,
    Res<'w, Anchor>,
    Res<'w, Digs>,
    Option<Res<'w, Base>>,
    Option<ResMut<'w, Vox>>,
);

/// Carves the hole of a burst of `volume` cubic metres at `at`, in the frame of `body`, out of the
/// dug ground of `ground`: one sphere of the radius [`bore`] gives, half of it under the face.
/// Returns the radius, or the words that say why the ground there keeps whole.
fn carve(ground: &mut Ground, (body, at): (BodyId, DVec3), volume: f32) -> Result<f32, String> {
    let terrain: &Terrain = &ground.0;
    let digs: &Digs = &ground.3;
    let refused =
        kept(ground.4.as_deref(), (terrain, body), at).or_else(|| sealed(terrain, at, true));
    if let Some(words) = refused {
        return Err(words.to_string());
    }
    let (globe, radius) = (terrain.globe(), bore(volume));
    let centre = at - at.normalize_or(DVec3::Y) * f64::from(radius * 0.5);
    let (key, local) = locate(centre, (globe.leaf_level(), globe.radius()));
    let vox = ground.5.as_deref_mut().ok_or_else(|| WHOLE.to_string())?;
    if let Some(why) = vox.worn(body, key) {
        return Err(worn_words(why).to_string());
    }
    let op = Op::Sphere {
        centre_q4: (local * 4.0).round().as_ivec3().to_array(),
        r_q4: (radius / CELL * 4.0).round().max(1.0) as u16,
    };
    let cut = vox.carve(globe, (body, key), op, digs);
    cut.map(|_| radius).ok_or_else(|| WHOLE.to_string())
}

/// Bursts every charge whose fuse burnt on the body the robot stands on: carves its hole, throws
/// its rubble in heaps and booms, hurting what stands near. Where the ground keeps whole the burst
/// only booms, and the notice says why.
fn fire(
    mut blasts: MessageReader<Blasted>,
    mut ground: Ground,
    (mut spills, mut notice): (MessageWriter<Spill>, ResMut<Notice>),
    world: TraceWorld,
    mut hits: TraceHits,
) {
    for blast in blasts.read() {
        if blast.body != ground.1.body {
            continue;
        }
        let globe = ground.0.globe();
        let hit = struck(globe, &ground.3, (blast.body, blast.at), 0.0);
        let met = (meets(hit.deep, hit.mineral), hit.mineral);
        let volume = broken(blast_mass(), met);
        let at = ground.2.to_render(blast.at);
        let up = blast.at.normalize_or(DVec3::Y).as_vec3();
        match carve(&mut ground, (blast.body, blast.at), volume) {
            Ok(radius) => _ = spills.write_batch(heaps((at, up), radius, (volume, met.0, met.1))),
            Err(line) => *notice = Notice { line, left: NOTICE },
        }
        let by = world
            .own
            .body()
            .map_or(Entity::PLACEHOLDER, |(_, body)| body);
        boom(
            &world,
            &mut hits,
            (at, by),
            (hurt(blast_mass()), Load::Plain),
        );
    }
}

/// Registers the charges: laying one, its fuse and its burst.
pub(super) fn plugin(app: &mut App) {
    let playing = crate::screens::in_control.and_then(crate::space::on_foot);
    app.add_message::<Blasted>().add_systems(
        Update,
        (
            lay.run_if(playing)
                .run_if(resource_exists::<Anchor>)
                .after(crate::craft::pack::power::drive),
            burn,
            fire.run_if(on_message::<Blasted>)
                .run_if(resource_exists::<Terrain>)
                .run_if(resource_exists::<Location>)
                .run_if(resource_exists::<Anchor>),
        )
            .chain(),
    );
}
