//! Tests of the copy a passenger rides, as a plain function: what it takes of a record and what
//! it keeps of the ship of this machine.

use abstractions_net::wire::{ShipBody, WARP_ACTIVE, WARP_SPOOLING};
use bevy::math::{DQuat, DVec3};

use crate::net::state::frame::Pose;
use crate::net::state::ride::copied;
use crate::ship::{SPOOL_TIME, Ship, Warp};
use crate::space::Frame;

/// The copy takes the pose and the state of a record, drive included, and keeps what a record
/// does not carry: the flight assist of the ship of this machine.
#[test]
fn the_copy_takes_the_state_of_the_record() {
    let ground = Frame::Surface(Default::default());
    let mut own = Ship::at_rest(ground, DVec3::ZERO, DQuat::IDENTITY);
    own.assist = false;
    let pose = Pose {
        pos: DVec3::new(1.0, 2.0, 3.0),
        vel: DVec3::X * 40.0,
        rot: DQuat::from_rotation_y(0.3),
    };
    let star = Frame::System(Default::default());
    let spooling = ShipBody {
        warp: WARP_SPOOLING,
        warp_level: 0.25,
        gear: 0.0,
        ..ShipBody::default()
    };
    let ship = copied(&own, (star, pose), &spooling, 0.0);
    assert_eq!((ship.frame, ship.pos, ship.vel), (star, pose.pos, pose.vel));
    let left = SPOOL_TIME * 0.75;
    assert_eq!(ship.warp, Warp::Spooling { left });
    assert!(ship.stowed && !ship.assist && !ship.landed);
    let warping = ShipBody {
        warp: WARP_ACTIVE,
        ..spooling
    };
    let ship = copied(&own, (star, pose), &warping, 9.0e7);
    assert_eq!(ship.warp, Warp::Active { speed: 9.0e7 });
}
