//! Tests of the course a crew shares on the wire: each kind of course comes back whole, set
//! or cleared, on both ends.

use super::{ClientMsg, Course, ServerMsg, ShipAct, ShipEvent, decode, encode};
use crate::ids::{BodyId, GalaxyId, StarId};
use crate::log::PlayerId;

/// A course to a body, a star or a galaxy, and no course, come back as they were sent.
#[test]
fn course_messages_come_back() {
    let (ship, by) = (PlayerId(4), PlayerId(2));
    let kinds = [
        Some(Course::Body(BodyId::default())),
        Some(Course::Star(StarId::default())),
        Some(Course::Galaxy(GalaxyId::default())),
        None,
    ];
    for course in kinds {
        let sent = ClientMsg::Ship(ShipAct::Course(ship, course));
        let bytes = encode(&sent).unwrap();
        let got = decode::<ClientMsg>(&bytes, bytes.len()).unwrap().unwrap().0;
        assert_eq!(got, sent);
        let told = ServerMsg::Ship(ShipEvent::Course { ship, by, course });
        let bytes = encode(&told).unwrap();
        let got = decode::<ServerMsg>(&bytes, bytes.len()).unwrap().unwrap().0;
        assert_eq!(got, told);
    }
}
