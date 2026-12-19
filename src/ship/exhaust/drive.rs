//! Writes the exhaust of every ship onto what is drawn: the uniform of its three materials from
//! the shape the thrust and the air give, and the length and width of every plume.

use bevy::prelude::*;

use super::jets::{Jet, Kind, Plume};
use super::plume::{ExhaustMaterial, JetUniform};
use super::shape::{Shape, shape, warp};
use super::state::Exhaust;
use super::tune::{BOOST_SHIMMER, GIMBAL_MAX, OFF, RCS_LENGTH, SCROLL};
use crate::ship::flight::BOOST;
use crate::ship::mesh::{LIFT, MODEL_EXIT};

/// Returns the plume shape of a main engine nozzle of radius `exit`: the warp plume or the thrust
/// plume, whichever is longer.
fn main_shape(exit: f32, exhaust: &Exhaust) -> Shape {
    let thrust = shape(exit, exhaust.main, exhaust.air);
    let streak = warp(exit, exhaust.warp);
    if streak.length > thrust.length {
        streak
    } else {
        thrust
    }
}

/// Returns the look of the plumes of `kind` of a ship: for a main engine the warp plume or the
/// thrust plume, whichever is longer, for a lift nozzle its thrust plume, and for the attitude
/// jets, which differ from port to port, only whether any of them fires.
pub(super) fn look(kind: Kind, exhaust: &Exhaust) -> Shape {
    match kind {
        Kind::Main => main_shape(MODEL_EXIT, exhaust),
        Kind::Lift => shape(LIFT.1, exhaust.lift, exhaust.air),
        Kind::Rcs => Shape {
            bright: f32::from(u8::from(exhaust.rcs.abs().max_element() > OFF)),
            scroll: SCROLL,
            ..Shape::default()
        },
    }
}

/// Returns the shape of the plume of `jet`: main nozzles scale by their own exit radius, lift
/// nozzles share [`look`], and attitude jets scale by their port fire.
fn form(jet: &Jet, exhaust: &Exhaust) -> Shape {
    if jet.kind == Kind::Main {
        return main_shape(jet.exit, exhaust);
    }
    let Some(port) = jet.port else {
        return look(jet.kind, exhaust);
    };
    let fire = (exhaust.rcs[port.axis] * port.sign).clamp(0.0, 1.0);
    Shape {
        length: RCS_LENGTH * fire,
        width: jet.exit * (1.0 + 0.6 * fire),
        ..look(Kind::Rcs, exhaust)
    }
}

/// Returns the uniform of the material of `kind`: the shape of its plumes and its colours. The
/// core of a main plume is the linear colour of the chamber face at full throttle, and the core
/// of a lift plume is close to it: both are far over the bloom threshold of 2.5 at full thrust
/// in air, so the fire blooms against a day sky.
fn uniform(kind: Kind, shape: Shape, exhaust: &Exhaust) -> JetUniform {
    let (hot, cool) = match kind {
        Kind::Main => (Vec3::new(2.2, 5.6, 9.5), Vec3::new(0.35, 0.8, 2.4)),
        Kind::Lift => (Vec3::new(3.2, 4.8, 7.0), Vec3::new(0.5, 0.9, 2.0)),
        Kind::Rcs => (Vec3::new(1.2, 1.6, 2.4), Vec3::new(0.4, 0.6, 1.2)),
    };
    let warp = if kind == Kind::Main {
        exhaust.warp
    } else {
        0.0
    };
    JetUniform {
        drive: Vec4::new(shape.bright, shape.spread, warp, 0.0),
        hot: hot.extend(shape.bright),
        cool: cool.extend(shape.scroll),
        form: Vec4::new(shape.length, shape.shock, 0.0, 0.0),
    }
}

/// Sets the three materials of every ship from its exhaust, when they change.
pub fn paint(ships: Query<&Exhaust>, mut assets: ResMut<Assets<ExhaustMaterial>>) {
    for exhaust in &ships {
        let kinds = [Kind::Main, Kind::Lift, Kind::Rcs];
        for (kind, handle) in kinds.into_iter().zip(&exhaust.jets) {
            let next = uniform(kind, look(kind, exhaust), exhaust);
            let Some(made) = assets.get(handle) else {
                continue;
            };
            if made.jet == next {
                continue;
            }
            if let Some(mut made) = assets.get_mut(handle) {
                made.jet = next;
            }
        }
    }
}

/// Returns the orientation of `jet` in body axes, applying main-engine thrust-vectoring gimbal
/// clamped to [`GIMBAL_MAX`] radians.
pub(super) fn plume_rotation(jet: &Jet, gimbal: Vec3) -> Quat {
    let base = Quat::from_rotation_arc(Vec3::Z, jet.dir);
    if jet.kind != Kind::Main {
        return base;
    }
    let command = gimbal.clamp(Vec3::NEG_ONE, Vec3::ONE);
    let side = if jet.at.x.abs() < 1.0e-4 {
        0.0
    } else {
        -jet.at.x.signum()
    };
    let tilt = Vec2::new(-command.y, command.x + side * command.z);
    let len = tilt.length();
    if len <= 1.0e-6 {
        return base;
    }
    let angle = (len * GIMBAL_MAX).min(GIMBAL_MAX);
    let dir = tilt / len;
    let offset = Vec3::new(dir.x * angle.sin(), dir.y * angle.sin(), angle.cos());
    base * Quat::from_rotation_arc(Vec3::Z, offset)
}

/// Returns the `(width, width, length)` high-frequency boost shimmer multiplier for `jet`.
pub(super) fn shimmer(jet: &Jet, exhaust: &Exhaust, elapsed: f32) -> Vec3 {
    if jet.kind != Kind::Main || exhaust.main <= 1.0 || exhaust.warp > OFF {
        return Vec3::ONE;
    }
    let boost = ((exhaust.main - 1.0) / ((BOOST as f32).sqrt() - 1.0)).clamp(0.0, 1.0);
    let phase = elapsed + jet.at.x * 0.7;
    let wave = (phase * 47.0).sin() * 0.6 + (phase * 79.0 + 1.3).sin() * 0.4;
    let w = 1.0 + BOOST_SHIMMER.0 * boost * wave;
    let l = 1.0 + BOOST_SHIMMER.1 * boost * wave;
    Vec3::new(w, w, l)
}

/// Stretches and gimbals the plumes of every ship from its exhaust, and hides the ones that are
/// dead.
pub fn stretch(
    time: Option<Res<Time>>,
    ships: Query<&Exhaust>,
    mut plumes: Query<(&ChildOf, &Plume, &mut Transform, &mut Visibility)>,
) {
    let elapsed = time.as_deref().map_or(0.0, Time::elapsed_secs);
    for (parent, Plume(jet), mut at, mut visibility) in &mut plumes {
        let Ok(exhaust) = ships.get(parent.parent()) else {
            continue;
        };
        let look = form(jet, exhaust);
        let scale = Vec3::new(look.width, look.width, look.length) * shimmer(jet, exhaust, elapsed);
        let gimbal = (exhaust.warp <= OFF)
            .then_some(exhaust.gimbal)
            .unwrap_or_default();
        let rotation = plume_rotation(jet, gimbal);
        at.set_if_neq(Transform {
            scale,
            rotation,
            ..*at
        });
        let shown = if look.length > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(shown);
    }
}
