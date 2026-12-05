//! The arms on a ranged weapon: every body with a gun in its hands holds it at the hip, raises it
//! to the aim, reloads it and takes its kick, on its own body and on the puppets of other players.

use bevy::prelude::*;

use super::super::super::own::Own;
use super::super::super::{Avatar, AvatarPose};
use super::super::feel::tune::LET_GO;
use super::super::gun_show::WieldedGun;
use super::super::held::Held;
use super::super::layer::Layer;
use super::Family;
use super::ranged::{Ranged, layer};
use super::tune::RANGED;
use crate::craft::gun::GunState;

/// A body that holds a ranged weapon up, or still lowers one it put away.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Aimed {
    /// How far the weapon is raised out of the carry, 0 to 1.
    pub raise: f32,
}

/// The bodies that hold a gun, or still lower one.
type Aiming = (With<Avatar>, Or<(With<WieldedGun>, With<Aimed>)>);

/// The bodies a ranged weapon poses.
type Bodies<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static WieldedGun>,
        &'static AvatarPose,
        Option<&'static mut Aimed>,
        Option<&'static mut Layer>,
        Has<Held>,
    ),
    Aiming,
>;

/// Run condition: some body holds a gun, or lowers one.
pub fn aiming(bodies: Query<(), Aiming>) -> bool {
    !bodies.is_empty()
}

/// Returns what the gun of the local robot does, from the state of its firearm: the aim, the share
/// of a reload under way, the kick and the share of a full draw its trigger was held for, with the
/// look of `pose`. Another body holds its gun at the hip, undrawn.
fn state(kind: WieldedGun, local: Option<&GunState>, pose: &AvatarPose) -> Ranged {
    let pitch = pose.look.y;
    let Some(state) = local else {
        return Ranged { pitch, ..default() };
    };
    let stats = kind.kind.stats();
    let total = stats.reload.max(f32::EPSILON);
    let reload = match state.reloading > 0.0 {
        true => 1.0 - state.reloading / total,
        false => 0.0,
    };
    Ranged {
        aim: state.ads,
        reload,
        recoil: state.recoil.abs(),
        draw: (state.charge / stats.charge.max(f32::EPSILON)).clamp(0.0, 1.0),
        pitch,
    }
}

/// Returns how fast a body raises the gun `gun` out of the carry, in shares per second, or lowers
/// its arms once the gun is put away.
fn rate(gun: Option<&WieldedGun>) -> f32 {
    let family = gun.map(|gun| Family::of_gun(gun.kind));
    family.map_or(-1.0 / LET_GO, |f| {
        1.0 / RANGED[usize::from(f.id() - Family::Sidearm.id())]
    })
}

/// Returns the layer of a body whose gun is `gun`, raised `raise` of the way, doing what `local`
/// says for the robot of this machine; with the gun put away, the layer `before` let go to `raise`.
fn posed(
    gun: Option<&WieldedGun>,
    (local, pose): (Option<&GunState>, &AvatarPose),
    before: Layer,
    raise: f32,
) -> Layer {
    match gun {
        Some(gun) => layer(Family::of_gun(gun.kind), &state(*gun, local, pose), raise),
        None if raise > 0.0 => Layer {
            weight: raise,
            ..before
        },
        None => Layer::default(),
    }
}

/// Lays the arms of every body on its gun after the strike layer: raised over the time of its
/// family, posed by what the gun does, and let go over [`LET_GO`] once the gun is put away. A body
/// that took a tool in hand instead leaves its arms to the tool.
pub fn aim(
    mut commands: Commands,
    (time, own, guns): (Res<Time>, Own, Option<Res<GunState>>),
    mut bodies: Bodies,
) {
    let dt = time.delta_secs();
    let mine = own.body().map(|(_, body)| body);
    for (body, gun, pose, aimed, layer_now, tool) in &mut bodies {
        let before = aimed.as_deref().copied().unwrap_or_default().raise;
        let raise = (before + rate(gun) * dt).clamp(0.0, 1.0);
        let local = guns.as_deref().filter(|_| mine == Some(body));
        let last = layer_now.as_deref().copied().unwrap_or_default();
        let next = posed(gun, (local, pose), last, raise);
        if let Some(mut now) = layer_now.filter(|_| !tool || gun.is_some()) {
            now.set_if_neq(next);
        } else if !tool {
            commands.entity(body).insert(next);
        }
        if let Some(mut aimed) = aimed.filter(|_| raise > 0.0) {
            aimed.set_if_neq(Aimed { raise });
        } else if raise > 0.0 {
            commands.entity(body).insert(Aimed { raise });
        } else {
            commands.entity(body).remove::<Aimed>();
        }
    }
}
