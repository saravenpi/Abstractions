//! Each frame while a mark lives: the shocks of the ground heard and their dust thrown, the bodies of
//! the dodges followed, every effect aged and the canvas rewritten from the eye of this frame.

use bevy::prelude::*;

use super::canvas::{Canvas, Strip, fill, write};
use super::dust::{chunk, plane, raise, spray};
use super::fx::Fx;
use super::moves::of_quake;
use super::shape::View;
use super::tune::{DEBRIS, PUFF_TONE, SPRAY};
use super::{Quake, Shock};
use crate::combat::HitStop;
use crate::effects::eye::Eye;
use crate::effects::{Fling, Puff};
use crate::space::Anchor;
use crate::world::{Liquid, Terrain};

/// The canvas: its place, its mesh and whether it shows.
type Sheet<'w, 's> =
    Single<'w, 's, (&'static Transform, &'static Mesh3d, &'static mut Visibility), With<Canvas>>;

/// Returns true when the ground under render position `at` lies under the sea of a planet that has
/// one, so a shock there throws spray, not dust.
fn wet(anchor: &Anchor, terrain: &Terrain, at: Vec3) -> bool {
    let chart = terrain.locate(anchor.to_frame(at));
    let globe = terrain.globe();
    Liquid::of(globe).shown && terrain.height(chart.x, chart.z) < globe.sea_level()
}

/// The planet under the shocks, if loaded: whether a shock is in water, and the colour of the water.
type World<'w> = (Option<Res<'w, Anchor>>, Option<Res<'w, Terrain>>);

/// Returns the linear RGB colour of what `quake` throws up: the foam of the `water` it struck, the spit
/// of a splash, or its ground lightened into dust.
fn tint(quake: &Quake, water: Option<&Terrain>) -> [f32; 3] {
    match water {
        Some(terrain) => Liquid::of(terrain.globe()).foam.to_array(),
        None if quake.shock == Shock::Splash => quake.colour,
        None => quake.colour.map(|c| c * PUFF_TONE),
    }
}

/// Starts the cracks of every shock of the ground heard on dry ground, and throws its dust, the chunks
/// of a stomp or a blast, or in water its spray.
pub fn quakes(
    mut quakes: MessageReader<Quake>,
    (mut fx, canvas, time): (ResMut<Fx>, Single<&Transform, With<Canvas>>, Res<Time>),
    (mut flings, mut puffs): (MessageWriter<Fling>, MessageWriter<Puff>),
    (anchor, terrain): World,
) {
    let key = (time.elapsed_secs() * 1000.0) as u32;
    for (n, quake) in quakes.read().enumerate() {
        let salt = key.wrapping_add(n as u32 * 977);
        let (point, up) = plane(quake);
        let sea = anchor.as_deref().zip(terrain.as_deref());
        let sea = sea.filter(|(a, t)| quake.shock != Shock::Splash && wet(a, t, point));
        let colour = tint(quake, sea.map(|(_, t)| t));
        raise(quake, (salt, colour, sea.is_some()), &mut |puff| {
            puffs.write(puff);
        });
        if sea.is_some() {
            flings.write_batch((0..SPRAY.0).map(|i| spray(quake, (i, salt), colour)));
            continue;
        }
        if matches!(quake.shock, Shock::Stomp | Shock::Blast) {
            flings.write_batch((0..DEBRIS).map(|i| chunk(quake, i, salt)));
        }
        fx.place(of_quake(quake), (point - canvas.translation, up), None);
    }
}

/// Ages every effect (the hitstop holds the flashes), moves the end of every dodge to its body,
/// and rewrites the canvas from the eye of this frame; hides it once nothing lives.
pub fn draw(
    (time, eye, stop): (Res<Time>, Res<Eye>, Option<Res<HitStop>>),
    mut fx: ResMut<Fx>,
    sheet: Sheet,
    (mut meshes, transforms): (ResMut<Assets<Mesh>>, TransformHelper),
    mut strip: Local<Strip>,
) {
    let (place, handle, mut shown) = sheet.into_inner();
    let origin = place.translation;
    for effect in fx.slots.iter_mut().flatten() {
        let Some(body) = effect.follow else {
            continue;
        };
        if let Ok(placed) = transforms.compute_global_transform(body) {
            effect.to = placed.translation() - origin;
        }
    }
    let frozen = stop.is_some_and(|stop| stop.left > 0.0);
    fx.step(time.delta_secs(), frozen);
    if fx.live() == 0 {
        shown.set_if_neq(Visibility::Hidden);
        return;
    }
    let view = View {
        eye: eye.at - origin,
        right: eye.rot * Vec3::X,
        up: eye.rot * Vec3::Y,
        ahead: eye.rot * Vec3::NEG_Z,
    };
    fill(&fx, &view, &mut strip);
    if let Some(mut mesh) = meshes.get_mut(&handle.0) {
        write(&mut mesh, &strip);
    }
    shown.set_if_neq(Visibility::Inherited);
}
