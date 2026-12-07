//! The electric breaker: a demolition hammer the robot holds, run off the lead cells of the pack.
//! While the left mouse button holds it on the ground it strikes [`BREAKER_RATE`] blows of
//! [`BREAKER_BLOW`] a second into the pit the blows work on, the same work a pick puts in, and its
//! cells drain by the [`BREAKER_DRAW`] it takes from them. Its steel point breaks what a siderite
//! pick breaks, as deep. A blasting charge in the hand is laid where the button points.

use bevy::prelude::*;

use super::crack::face;
use super::hold::gather;
use super::tier::{Breaker, breaker, head_tier, tool_tier};
use super::tune::{BREAKER_BLOW, BREAKER_DRAW, BREAKER_RATE};
use super::{Foraged, HarvestTarget};
use crate::craft::Pack;
use crate::craft::flashlight::{PERCENT_JOULES, charged, spend};
use crate::craft::matter::{Device, Mineral, Stuff};
use crate::craft::pack::tune::NOTICE;
use crate::craft::pack::{Notice, SlotEntry};
use crate::craft::wield::Held;
use crate::screens::in_control;
use crate::space::on_foot;

/// Words the notice says when the breaker stops for want of charge.
pub const FLAT_WORDS: &str = "The breaker's cells are flat: make lead cells at a workbench";

/// The ground the left mouse button holds on this frame while the hand holds a breaker or a
/// blasting charge, in render space: what the breaker strikes and where a charge is laid.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Pointed(pub Option<Vec3>);

/// The running breaker: whether it strikes this frame, the joules it put into the ground and not
/// yet spent on a blow, and the joules it drew from its cell short of a whole percent.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Drive {
    /// True while the breaker strikes the ground.
    pub on: bool,
    /// Joules struck into the ground since the last blow was judged.
    pub joules: f32,
    /// Joules drawn from the cell since its last whole percent.
    pub spent: f32,
}

/// What breaks the ground: what the robot breaks rock with and the tier of its point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bit {
    /// What the robot breaks rock with: a running breaker counts as a pickaxe.
    pub breaker: Breaker,
    /// The mining tier of the point.
    pub tier: u8,
}

impl Bit {
    /// Returns what breaks the ground with `held` in the hands and the breaker `drive`: the steel
    /// point of a running breaker, at the tier of a siderite pick, or the held tool.
    pub fn of(held: &Held, drive: &Drive) -> Self {
        match drive.on {
            true => Self {
                breaker: Breaker::Pick,
                tier: head_tier(&Mineral::Siderite.material()),
            },
            false => Self {
                breaker: breaker(held),
                tier: tool_tier(held),
            },
        }
    }
}

/// Returns true when the held hotbar slot of `pack` holds `device`.
pub fn holds(pack: &Pack, device: Device) -> bool {
    matches!(
        pack.held_entry(),
        Some(SlotEntry::Stack { stuff: Stuff::Device(held), .. }) if *held == device
    )
}

/// Returns true when the held hotbar slot of `pack` holds a breaker or a blasting charge: what takes
/// the ground the left mouse button holds instead of a swing.
pub fn tooled(pack: &Pack) -> bool {
    holds(pack, Device::Breaker) || holds(pack, Device::Blast)
}

/// Returns true when the breaker of `pack` may run on: its cell holds charge after `drive` drew
/// what it spent, a fresh cell put in as one runs flat. The pack changes only when a whole percent
/// is spent or a cell is put in.
fn fed(drive: &mut Drive, pack: &mut ResMut<Pack>) -> bool {
    if pack.cell > 0 && drive.spent < PERCENT_JOULES {
        return true;
    }
    let pack: &mut Pack = pack;
    charged(pack) && spend(&mut drive.spent, pack)
}

/// Runs the held breaker on the ground the left mouse button holds: draws its power from the cells
/// of the pack over the frame and puts its blows into the ground; once a whole blow is in, the face
/// is struck. Stops, and says so, when no cell has charge.
pub(crate) fn drive(
    time: Res<Time>,
    (pointed, mut drive): (Res<Pointed>, ResMut<Drive>),
    mut pack: ResMut<Pack>,
    mut foraged: MessageWriter<Foraged>,
    mut notice: ResMut<Notice>,
) {
    let aimed = pointed.0.filter(|_| holds(&pack, Device::Breaker));
    let Some(at) = aimed else {
        drive.set_if_neq(Drive::default());
        return;
    };
    let dt = time.delta_secs();
    drive.spent += BREAKER_DRAW * dt;
    if !fed(&mut drive, &mut pack) {
        *notice = Notice {
            line: FLAT_WORDS.to_string(),
            left: NOTICE,
        };
        *drive = Drive::default();
        return;
    }
    drive.on = true;
    drive.joules += BREAKER_BLOW * BREAKER_RATE * dt;
    if drive.joules >= BREAKER_BLOW {
        foraged.write(Foraged {
            target: HarvestTarget::Face,
            at,
        });
    }
}

/// Registers what the breaker and the charges in the hand read, and the run of the breaker, between
/// the ground the button holds and the blows the face takes.
pub(crate) fn plugin(app: &mut App) {
    let playing = in_control.and_then(on_foot);
    app.init_resource::<Pointed>()
        .init_resource::<Drive>()
        .add_systems(Update, drive.run_if(playing).after(gather).before(face));
}
