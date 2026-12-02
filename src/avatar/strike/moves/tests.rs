//! Tests of the moveset table: every move winds up before it cuts and recovers after, the string
//! ends on its finisher, heavy blows cost more than light ones, ids round-trip, tools read as the
//! family their shape says, and a heavy wind-up coils deeper than the cocked key.

use super::super::act::{Act, Strike, key};
use super::super::dir::Dir;
use super::super::held::Held;
use super::super::stage::{blade, club, earth, knife, spear};
use super::{Chain, Family, Kind, moveset, path, timed};
use crate::craft::arms::form_of;
use crate::craft::build::Figure;
use crate::craft::matter::Mineral;

/// Least wind-up of any move, in seconds: four frames at sixty, a pull-back the eye can catch.
const LEAST_WINDUP: f32 = 0.066;

/// Every melee family.
const MELEE: [Family; 7] = [
    Family::Knife,
    Family::Sword,
    Family::Greatsword,
    Family::Spear,
    Family::Axe,
    Family::Hammer,
    Family::Twin,
];

/// Every move has anticipation before its contact and a recovery after it longer than its contact,
/// and a chain window that closes inside its recovery.
#[test]
fn every_move_winds_up_and_recovers() {
    for family in MELEE {
        for (kind, step) in Kind::ALL.into_iter().zip(moveset(family)) {
            let [windup, active, recover, chain] = step.row;
            let said = format!("{family:?} {kind:?}");
            assert!(windup >= LEAST_WINDUP, "{said}: wind-up {windup}");
            assert!(
                active > 0.0 && recover > active,
                "{said}: {active} {recover}"
            );
            assert!((0.0..recover).contains(&chain), "{said}: chain {chain}");
        }
    }
}

/// The finisher, the heavy blow and the plunge end the string; the first two light blows chain.
#[test]
fn the_string_ends_on_its_finisher() {
    for family in MELEE {
        let rows = moveset(family).map(|step| step.row);
        assert!(rows[0][3] > 0.0 && rows[1][3] > 0.0, "{family:?}");
        for kind in [Kind::Light3, Kind::Heavy, Kind::Plunge] {
            assert_eq!(rows[kind as usize][3], 0.0, "{family:?} {kind:?}");
        }
    }
}

/// A heavy blow winds up at least twice as long as the first light one and recovers longer: its
/// risk pays for its weight. The finisher winds up and recovers longer than the first blow.
#[test]
fn heavy_blows_cost_more() {
    for family in MELEE {
        let rows = moveset(family).map(|step| step.row);
        let (light, finisher, heavy) = (rows[0], rows[2], rows[3]);
        assert!(
            heavy[0] >= 2.0 * light[0] && heavy[2] > light[2],
            "{family:?}"
        );
        assert!(
            finisher[0] > light[0] && finisher[2] > light[2],
            "{family:?}"
        );
    }
}

/// Moveset ids run from 1 to 13 and name their family back; 0 and 14 name none.
#[test]
fn moveset_ids_round_trip() {
    for (at, family) in Family::ALL.into_iter().enumerate() {
        assert_eq!(family.id(), at as u16 + 1);
        assert_eq!(Family::of_id(family.id()), Some(family));
    }
    assert_eq!((Family::of_id(0), Family::of_id(14)), (None, None));
    assert!(Family::Bow.ranged() && !Family::Twin.ranged());
}

/// The knife of the weapon catalogue, with a flint head, held at Earth.
fn catalogue_knife() -> Held {
    let form = form_of(Figure::Knife).expect("the catalogue has a knife");
    let (recipe, materials) = form.made(Mineral::Flint);
    let build = recipe
        .design
        .build(&materials)
        .expect("a catalogue knife builds");
    Held::new(recipe, build, earth())
}

/// The catalogue knife is a knife, a long edge a sword, a long point a spear and a crushing head a
/// hammer. A short edge whose head outweighs its haft reads as an axe, as the catalogue draws it.
#[test]
fn tools_read_as_their_family() {
    let tools = [catalogue_knife(), blade(), spear(), club(), knife()];
    let shapes = tools.map(|held| Family::of_shape(&held));
    let want = [
        Family::Knife,
        Family::Sword,
        Family::Spear,
        Family::Hammer,
        Family::Axe,
    ];
    assert_eq!(shapes, want);
}

/// The move id carries the family and the row: a heavy sword blow is 2·16 + 3.
#[test]
fn move_ids_carry_family_and_row() {
    let heavy = Chain {
        kind: Kind::Light2,
        heavy: true,
        ..Chain::default()
    };
    assert_eq!(heavy.id(Family::Sword), 2 * 16 + Kind::Heavy as u16);
    assert_eq!(Chain::default().id(Family::Knife), 16);
}

/// A light wind-up reaches the cocked key at its end; a heavy one reaches it at the same moment and
/// then coils the chest deeper, up to the end of its longer wind-up.
#[test]
fn a_heavy_wind_up_coils_deeper() {
    let held = blade();
    let heavy = Strike {
        dir: Dir::Right,
        chain: Chain {
            heavy: true,
            ..Chain::default()
        },
        ..Strike::default()
    };
    let timing = timed(&heavy, &held);
    assert!(timing.windup > timing.cock + 0.1, "{timing:?}");
    let way = path(&heavy, &held);
    let cocked = key(Act::Windup(timing.cock), &way, &timing, Dir::Right);
    let wound = key(Act::Windup(timing.windup), &way, &timing, Dir::Right);
    assert!((cocked.grip - way.at(0.0).grip).length() < 1e-4);
    assert!(
        wound.twist.abs() > cocked.twist.abs() * 1.3,
        "{wound:?} {cocked:?}"
    );
}
