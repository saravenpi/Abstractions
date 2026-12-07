//! Dodge: a dash of 4.5 m the way the movement keys point against the view, or the way the body
//! faces without one, for stamina. The controller drives the dash (`player::dash`); the body rolls
//! over its shoulder along it and kicks up the dust of the ground it leaves. For its first moments
//! no blow touches the robot, the invulnerability frames of an action game; a blow that arrives
//! after them lands as any other. After the dash a short recovery keeps the next dodge back.

use bevy::prelude::*;

use super::super::Mode;
use super::super::input::AvatarPose;
use super::super::own::Own;
use crate::combat::Evade;
use crate::combat::tune::{DODGE_COST, DODGE_IFRAMES, DODGE_RECOVERY, DODGE_TIME};
use crate::condition::Stamina;
use crate::effects::{Quake, Shock};
use crate::player::{Dash, Motion, Player};
use crate::settings::{Keymap, Persistent, Settings};

/// Linear RGB colour of the dust a dodge kicks up.
const DUST: [f32; 3] = [0.42, 0.38, 0.33];

/// Reach of the dust a dodge kicks up, in metres.
const KICKED: f32 = 0.7;

/// A dodge under way, on the root of the body, from the push to the end of its recovery. Fights
/// read it: a blow inside [`Dodging::untouchable`] passes through the robot.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Dodging {
    /// Seconds since it began.
    pub age: f32,
}

impl Dodging {
    /// Returns true while no blow touches the body: inside [`DODGE_IFRAMES`].
    pub fn untouchable(&self) -> bool {
        (DODGE_IFRAMES[0]..DODGE_IFRAMES[1]).contains(&self.age)
    }

    /// Returns true while the dash carries the body and it rolls: the first [`DODGE_TIME`].
    pub fn dashing(&self) -> bool {
        self.age < DODGE_TIME
    }
}

/// Returns the unit way of a dodge in the upright frame of the body: along the movement keys
/// `(forward, right)` read against the heading `steer`, or ahead along the facing `yaw` when no
/// key is held, so a dodge from a stand goes where the robot looks and never stays in place.
pub fn way((forward, right): (f32, f32), steer: f32, yaw: f32) -> Vec3 {
    let keyed = Vec3::new(right, 0.0, -forward);
    match keyed.length_squared() > 1e-6 {
        true => Quat::from_rotation_y(steer) * keyed.normalize(),
        false => Quat::from_rotation_y(yaw) * Vec3::NEG_Z,
    }
}

/// Returns the movement keys of `keys` held in `input`, as forward and right from -1 to 1.
fn held(input: &ButtonInput<KeyCode>, keys: &Keymap) -> (f32, f32) {
    let axis = |plus: KeyCode, minus: KeyCode| {
        f32::from(u8::from(input.pressed(plus))) - f32::from(u8::from(input.pressed(minus)))
    };
    (axis(keys.forward, keys.back), axis(keys.right, keys.left))
}

/// Run condition: the dodge key went down this frame.
pub fn asked(
    input: Option<Res<ButtonInput<KeyCode>>>,
    settings: Option<Res<Persistent<Settings>>>,
) -> bool {
    input
        .zip(settings)
        .is_some_and(|(input, settings)| input.just_pressed(settings.controls.keys.dodge))
}

/// Starts a dodge of the local robot when it stands on its feet, is not dodging or recovering
/// from one and has stamina left: the controller takes the body along the dash, and the body
/// turns at once to face it, so it rolls forward over its shoulder the way it goes.
pub fn dodge(
    (input, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    (own, mut stamina): (Own, ResMut<Stamina>),
    mut players: Query<&mut Motion, With<Player>>,
    bodies: Query<(Has<Dodging>, &AvatarPose, &GlobalTransform)>,
    (mut commands, mut evades, mut quakes): (Commands, MessageWriter<Evade>, MessageWriter<Quake>),
) {
    let Some((player, body)) = own.body() else {
        return;
    };
    let (Ok(mut motion), Ok((dodging, pose, place))) = (players.get_mut(player), bodies.get(body))
    else {
        return;
    };
    let standing = matches!(pose.mode, Mode::Idle | Mode::Walk | Mode::Run | Mode::Land);
    if dodging || !standing || !motion.grounded || !stamina.spend(DODGE_COST) {
        return;
    }
    let dash = way(
        held(&input, &settings.controls.keys),
        motion.steer.yaw,
        motion.yaw,
    );
    motion.feet.dash = Some(Dash::new(dash));
    motion.yaw = (-dash.x).atan2(-dash.z);
    commands.entity(body).insert(Dodging::default());
    evades.write(Evade::Dodge { by: body });
    quakes.write(Quake {
        at: place.translation(),
        up: place.up().as_vec3(),
        size: KICKED,
        colour: DUST,
        shock: Shock::Step,
        ground: None,
    });
}

/// Poses every body whose dash is under way as a roll along it: over the shoulder the way it
/// goes, forward, back or to a side. The tuck and the turn of the trunk are those of a landing
/// roll, the turn paced by the distance the dash covers, see `touch::roll`.
pub fn tumble(
    mut bodies: Query<(&mut AvatarPose, &ChildOf, &Dodging)>,
    players: Query<&Motion, With<Player>>,
) {
    for (mut pose, parent, dodge) in &mut bodies {
        let Some(motion) = players
            .get(parent.parent())
            .ok()
            .filter(|_| dodge.dashing())
        else {
            continue;
        };
        pose.mode = Mode::Roll;
        pose.struck = Quat::from_rotation_y(-motion.yaw) * motion.velocity.with_y(0.0);
        pose.lost = 0.0;
        pose.dodge = DODGE_TIME;
    }
}

/// Ages every dodge and lets it go once its recovery is over.
pub fn settle(time: Res<Time>, mut commands: Commands, mut dodges: Query<(Entity, &mut Dodging)>) {
    for (body, mut dodge) in &mut dodges {
        dodge.age += time.delta_secs();
        if dodge.age >= DODGE_TIME + DODGE_RECOVERY {
            commands.entity(body).remove::<Dodging>();
        }
    }
}
