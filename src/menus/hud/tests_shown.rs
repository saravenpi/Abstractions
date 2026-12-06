//! Tests of the elements each context shows, listed exactly.

use super::context::{Context, Element, Set, shown};

/// Asserts that `context` shows exactly `want`.
fn exactly(context: Context, want: &[Element]) {
    assert_eq!(
        shown(context).elements(),
        Set::of(want).elements(),
        "{context:?}"
    );
}

/// On foot, swimming and gliding show the ground elements, without the coordinates line. Animal
/// names and the hurt layer show in all three; gliding adds its two rows, and the reticle of a
/// drawn tool shows on foot and in the air. The tracked recipe shows on foot and swimming only.
#[test]
fn the_body_shows_the_ground_elements() {
    use Element::*;
    let ground = [
        Compass, Cardinals, Minimap, Place, Climate, Integrity, Prompt, Markers, Tracker, Talk,
    ];
    exactly(
        Context::OnFoot,
        &[&ground[..], &[Herds, Reticle, Labels, Hurt, Recipe]].concat(),
    );
    exactly(
        Context::Swimming,
        &[&ground[..], &[Labels, Hurt, Recipe]].concat(),
    );
    exactly(
        Context::Gliding,
        &[
            &ground[..],
            &[Altitude, Speed, Herds, Reticle, Labels, Hurt],
        ]
        .concat(),
    );
}

/// A ship near the ground shows the ground elements and its rows, and in the air the coordinates
/// line too, where a height is flown by.
#[test]
fn the_ship_near_the_ground_shows_its_rows() {
    use Element::*;
    let ground = [
        Compass, Cardinals, Minimap, Place, Climate, Integrity, Prompt, Markers, Tracker, Talk,
    ];
    let helm = [Throttle, Assist, Gear, Headlight];
    exactly(Context::ShipLanded, &[&ground[..], &helm[..]].concat());
    let air = [Coords, Altitude, Speed, Herds];
    exactly(
        Context::ShipAir,
        &[&ground[..], &helm[..], &air[..]].concat(),
    );
}

/// In space the ship shows no ground element, and in warp almost nothing: not even the quest
/// tracker.
#[test]
fn the_ship_in_space_shows_its_engine_and_course() {
    use Element::*;
    let warp = [Compass, Integrity, Prompt, Markers, Talk];
    let base = [&warp[..], &[Tracker]].concat();
    exactly(
        Context::ShipOrbit,
        &[&base[..], &[Altitude, Speed, Throttle, Assist, Apsides]].concat(),
    );
    exactly(
        Context::ShipSpace,
        &[&base[..], &[Speed, Throttle, Assist]].concat(),
    );
    exactly(
        Context::ShipBetween,
        &[&base[..], &[Speed, Throttle, Assist]].concat(),
    );
    exactly(Context::Warp, &[&warp[..], &[Speed, Spool]].concat());
    exactly(Context::Menu, &[]);
}

/// No ground element and no gear shows in space, and no altitude shows in open space.
#[test]
fn no_ground_element_shows_in_space() {
    let useless = [
        Element::Cardinals,
        Element::Minimap,
        Element::Coords,
        Element::Climate,
    ];
    let more = [
        Element::Gear,
        Element::Headlight,
        Element::Herds,
        Element::Place,
    ];
    for context in [
        Context::ShipOrbit,
        Context::ShipSpace,
        Context::ShipBetween,
        Context::Warp,
    ] {
        for element in useless.into_iter().chain(more) {
            assert!(!shown(context).contains(element), "{context:?} {element:?}");
        }
    }
    for context in [Context::ShipSpace, Context::ShipBetween, Context::Warp] {
        assert!(!shown(context).contains(Element::Altitude), "{context:?}");
    }
}

/// The orbit shows only in an orbit, the coordinates only in the ship in the air, and the engine
/// and the warp spool only in the ship.
#[test]
fn engine_and_orbit_readings_need_the_ship() {
    for element in [
        Element::Apsides,
        Element::Throttle,
        Element::Spool,
        Element::Assist,
    ] {
        for context in [
            Context::OnFoot,
            Context::Swimming,
            Context::Gliding,
            Context::Menu,
        ] {
            assert!(!shown(context).contains(element), "{context:?} {element:?}");
        }
    }
    for context in Context::ALL {
        let has = shown(context).contains(Element::Apsides);
        assert_eq!(has, context == Context::ShipOrbit, "{context:?}");
        let placed = shown(context).contains(Element::Coords);
        assert_eq!(placed, context == Context::ShipAir, "{context:?}");
    }
}
