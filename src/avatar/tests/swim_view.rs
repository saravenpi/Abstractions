//! The first person view of a swimmer: the camera sits at the eyes of the head the swim pose
//! carries ahead, and the chest and the backpack stay out of the picture.

use bevy::prelude::*;

use super::FRAME;
use crate::avatar::animate::Anim;
use crate::avatar::blend::Weights;
use crate::avatar::mesh::{Soup, bag, segment};
use crate::avatar::rig::{Seg, globals};
use crate::avatar::{AvatarPose, Mode};
use crate::craft::matter::Bag;
use crate::view::{
    CameraPose, FACE, Heading, Kind, Look, Moment, Rig, Target, ViewMode, ViewPrefs,
};

/// Farthest the camera may sit from the eyes, in meters.
const NEAR_EYES: f32 = 0.03;

/// The widest field of view setting, 110 degrees, in radians.
const WIDEST: f32 = 1.919_862;

/// Width over height of the widest screen the game is played on.
const ASPECT: f32 = 2.4;

/// Look pitches the swimmer is seen at, in radians above the horizon: down at the water to a
/// little up.
const PITCHES: [f32; 5] = [-1.0, -0.6, -0.3, 0.0, 0.3];

/// Returns the animation of a body swimming level in `mode` at 3 m/s, its view `pitch` radians
/// above the horizon, settled for two seconds.
fn swimmer(mode: Mode, pitch: f32) -> Anim {
    let mut anim = Anim {
        weights: Weights::only(mode),
        ..Anim::default()
    };
    let input = AvatarPose {
        mode,
        speed: 3.0,
        look: Vec2::new(0.0, pitch),
        ..AvatarPose::default()
    };
    for _ in 0..120 {
        anim.step(&input, FRAME);
    }
    anim
}

/// Returns the first person camera of a body at the origin facing -Z, posed as `anim`, its view
/// `pitch` radians above the horizon: the target the game gives the rig, stepped once.
fn camera(anim: &Anim, pitch: f32) -> CameraPose {
    let mut rig = Rig::default();
    rig.face(Heading { yaw: 0.0, pitch });
    let moment = Moment {
        target: Target {
            kind: Kind::OnFoot,
            neck: anim.neck(),
            ..default()
        },
        look: Look::default(),
        prefs: ViewPrefs {
            on_foot: ViewMode::First,
            ..default()
        },
        fov: WIDEST,
        dt: FRAME,
    };
    let open = |_: Vec3, _: Vec3, _: f32, _: f32| None::<f32>;
    rig.step(&moment, &open).pose
}

/// Returns whether `pose` sees `point` on the widest screen.
fn sees(pose: &CameraPose, point: Vec3) -> bool {
    let at = pose.rotation.inverse() * (point - pose.position);
    let depth = -at.z;
    let half = (pose.fov * 0.5).tan() * depth;
    depth > 0.0 && at.y.abs() < half && at.x.abs() < half * ASPECT
}

/// Returns the corners and the middles of every triangle of `soup` placed by `frame`.
fn points(soup: &Soup, frame: Transform) -> Vec<Vec3> {
    let mut all = Vec::new();
    for tri in soup.tris() {
        all.extend(tri.map(|corner| frame.transform_point(corner)));
        all.push(frame.transform_point((tri[0] + tri[1] + tri[2]) / 3.0));
    }
    all
}

/// Swimming at the surface and diving, in first person, the camera sits at the eyes of the posed
/// head, turned where the view looks, and sees neither the torso nor the biggest backpack, from
/// looking down at the water to looking a little up. Before the fix it sat at the head height of
/// a standing robot, half a meter behind and above the head, over the back of the swimmer.
#[test]
fn a_first_person_swimmer_sees_from_its_eyes() {
    for mode in [Mode::Swim, Mode::Dive] {
        for pitch in PITCHES {
            let anim = swimmer(mode, pitch);
            let pose = camera(&anim, pitch);
            let frames = globals(&anim.pose);
            let neck = frames[Seg::Head as usize].translation;
            let eyes = neck + Quat::from_rotation_x(pitch) * FACE;
            let off = pose.position.distance(eyes);
            assert!(
                off < NEAR_EYES,
                "{mode:?} at {pitch}: {off} m from the eyes"
            );
            let torso = frames[Seg::Torso as usize];
            let mut seen = points(&segment(Seg::Torso), torso);
            seen.extend(points(&bag(Bag::Expedition), torso));
            let shown = seen.iter().filter(|point| sees(&pose, **point)).count();
            assert_eq!(
                shown, 0,
                "{mode:?} at {pitch}: the torso or the backpack shows"
            );
        }
    }
}
