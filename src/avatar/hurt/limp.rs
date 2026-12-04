//! A hurt body moves differently: a limp in the walk, a crawl on two lost legs and a broken arm
//! that hangs.

use super::super::Mode;
use super::super::gait::leg_ik;
use super::super::pose::{Core, Limb, Pose};
use super::super::tune::{SHIN, THIGH};
use super::tune::{CRAWL_LEAN, HANG, LIMP_DIP, LIMP_SPEED, STRIDE_LOSS};
use crate::condition::{Condition, Part};

/// Returns true when a body in `mode` is on its feet: standing, walking, running or touching down.
pub fn on_feet(mode: Mode) -> bool {
    matches!(mode, Mode::Idle | Mode::Walk | Mode::Run | Mode::Land)
}

/// Returns the hip swing, knee bend and ankle pitch of a leg posed `[hip, knee, ankle]` whose
/// ankle is brought to `keep` of its reach ahead of the hip and `drop` metres nearer to it, the
/// boot held at the angle it had: the foot stays on the ground the leg was solved for.
fn reach(leg: [f32; 3], keep: f32, drop: f32) -> [f32; 3] {
    let [hip, knee, ankle] = leg;
    let ahead = THIGH * hip.sin() + SHIN * (hip - knee).sin();
    let down = THIGH * hip.cos() + SHIN * (hip - knee).cos();
    let (swing, bend) = leg_ik(ahead * keep, down - drop);
    [swing, bend, ankle + (swing - bend) - (hip - knee)]
}

/// Returns `pose` with the arm of `side` hanging broken.
fn hang(mut pose: Pose, side: usize) -> Pose {
    for (joint, value) in [Limb::Shoulder, Limb::ArmOut, Limb::Elbow]
        .into_iter()
        .zip(HANG)
    {
        pose.sides[side][joint as usize] = value;
    }
    pose
}

/// Returns `pose` of a body walking at `speed` metres per second with the legs and arms of
/// `condition`: a hurt leg strides shorter and the pelvis drops, both feet kept on the ground they
/// were planted on, two lost legs lean the body forward, and a broken arm hangs. The body is never
/// rolled: the roll would tilt the whole robot, feet included, for as long as the leg stays hurt.
pub fn limp(mut pose: Pose, condition: &Condition, speed: f32) -> Pose {
    let moving = (speed / LIMP_SPEED).clamp(0.0, 1.0);
    let weak = [Part::LegL, Part::LegR].map(|leg| 1.0 - condition.of(leg));
    let dip = LIMP_DIP * (weak[0] + weak[1]) * moving;
    for (side, weak) in weak.into_iter().enumerate() {
        let keep = 1.0 - weak * STRIDE_LOSS;
        if keep < 1.0 || dip > 0.0 {
            let joints = [Limb::Hip, Limb::Knee, Limb::Ankle];
            let leg = reach(joints.map(|joint| pose.limb(joint, side)), keep, dip);
            for (joint, value) in joints.into_iter().zip(leg) {
                pose.sides[side][joint as usize] = value;
            }
        }
        if condition.broken(side) {
            pose = hang(pose, side);
        }
    }
    let lean = pose.core(Core::Pitch) + CRAWL_LEAN * f32::from(u8::from(condition.crawling()));
    pose.with(Core::Lift, pose.core(Core::Lift) - dip)
        .with(Core::Pitch, lean)
        .bounded()
}
