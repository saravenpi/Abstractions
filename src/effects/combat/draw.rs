//! Each frame while a mark lives: the shocks of the ground heard, the bodies of the dodges followed,
//! every effect aged and the canvas rewritten from the eye of this frame.

use bevy::prelude::*;

use super::canvas::{Canvas, Strip, fill, write};
use super::fx::Fx;
use super::moves::of_quake;
use super::shape::View;
use super::tune::{CHUNK, CHUNK_SPEED, DEBRIS};
use super::{Quake, Shock};
use crate::combat::HitStop;
use crate::condition::luck;
use crate::effects::Fling;
use crate::effects::eye::Eye;

/// The canvas: its place, its mesh and whether it shows.
type Sheet<'w, 's> =
    Single<'w, 's, (&'static Transform, &'static Mesh3d, &'static mut Visibility), With<Canvas>>;

/// Returns chunk `i` of the [`DEBRIS`] a stomp of `quake` throws, rolled by `key`: out round its
/// place and up, the size and the speed growing with its reach, in the colour of its ground.
pub fn chunk(quake: &Quake, i: usize, key: u32) -> Fling {
    let roll = |salt: u32| luck(key ^ (i as u32).wrapping_mul(0x9e37) ^ salt);
    let (u, v) = quake.up.any_orthonormal_pair();
    let angle = std::f32::consts::TAU * (i as f32 + roll(1)) / DEBRIS as f32;
    let way =
        (u * angle.cos() + v * angle.sin() + quake.up * (1.0 + roll(2))).normalize_or(quake.up);
    let reach = quake.size.max(0.1).sqrt();
    Fling {
        at: quake.at + quake.up * 0.1,
        velocity: way * CHUNK_SPEED * reach * (0.6 + 0.6 * roll(3)),
        radius: CHUNK * reach * (0.5 + 0.5 * roll(4)),
        colour: quake.colour.map(|c| c * 0.7),
        wet: false,
        tag: None,
    }
}

/// Starts the marks of every shock of the ground heard, and throws the chunks of a stomp or a blast.
pub fn quakes(
    mut quakes: MessageReader<Quake>,
    mut fx: ResMut<Fx>,
    canvas: Single<&Transform, With<Canvas>>,
    mut flings: MessageWriter<Fling>,
    time: Res<Time>,
) {
    let key = (time.elapsed_secs() * 1000.0) as u32;
    for (n, quake) in quakes.read().enumerate() {
        let up = quake.up.normalize_or(Vec3::Y);
        fx.place(of_quake(quake), (quake.at - canvas.translation, up), None);
        if matches!(quake.shock, Shock::Stomp | Shock::Blast) {
            let salt = key.wrapping_add(n as u32 * 977);
            flings.write_batch((0..DEBRIS).map(|i| chunk(quake, i, salt)));
        }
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
