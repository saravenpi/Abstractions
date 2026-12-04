//! Tests of the kit a robot wakes with: a new pack gets a javelin and a knife of the catalogue with
//! heads of the stone underfoot, a weapon in the first slot and nothing in hand; a pack of an old
//! world without tools gets it once; a pack that has tools is left alone.

use super::*;
use crate::craft::arms::form_of;
use crate::craft::build::{Figure, Intent};
use crate::craft::matter::{Mineral, Stuff, WoodKind};
use crate::universe::{PlanetSpec, Universe};

/// Returns the home planet of universe `seed`.
fn home(seed: u64) -> PlanetSpec {
    let universe = Universe::new(seed);
    universe.planet(universe.home())
}

/// A new pack on the home of the rig gets the javelin and the knife of the catalogue, each a stick
/// shaft with a head of a stone that lies underfoot, with its mass and unworn, the javelin in the
/// first slot and nothing held, slot 1 drawing the javelin, and takes nothing from the pack.
#[test]
fn a_new_pack_gets_a_spear_and_a_knife() {
    let planet = home(3);
    let mut pack = Pack::default();
    assert_eq!(pack.equip(&planet.record), 2);
    assert!(pack.kitted && pack.stacks.is_empty());
    let intents: Vec<Intent> = pack.items.iter().map(Item::intent).collect();
    assert_eq!(intents, vec![Intent::Throw, Intent::Cut]);
    let first = pack.bar.slots[0].and_then(|id| pack.item(id));
    assert_eq!(first.map(Item::intent), Some(Intent::Throw));
    assert!(pack.held().is_none(), "the robot wakes with a tool in hand");
    pack.bar.select(0);
    assert_eq!(pack.held().map(Item::intent), Some(Intent::Throw));
    for (item, figure) in pack.items.iter().zip([Figure::Javelin, Figure::Knife]) {
        let build = item.build().expect("a kit tool builds");
        assert_eq!(Figure::of(item.intent(), &build), figure);
        let form = form_of(figure).expect("a catalogue weapon");
        assert_eq!(item.recipe.design, form.design());
        let [shaft, head] = item.recipe.stuff[..] else {
            panic!("{:?} is not a shaft and a head", item.recipe.stuff);
        };
        assert_eq!(shaft, Stuff::Wood(WoodKind::Stick));
        let Stuff::Mineral(stone) = head else {
            panic!("{head:?} is not a stone");
        };
        assert!(stone.lies_on(&planet.record), "{stone:?} does not lie here");
        assert!((0.05..5.0).contains(&item.mass()), "{} kg", item.mass());
        assert!(item.recipe.wear == Default::default());
    }
    println!("kit: {:.2} kg in all", pack.mass());
}

/// A world saved before kits were given reads its pack as not kitted. Without a tool it gets the kit
/// on its next load, and only once.
#[test]
fn an_old_pack_without_tools_gets_the_kit_once() {
    let planet = home(3);
    let old: Pack = toml::from_str("next = 4\n").expect("an old pack reads");
    assert!(!old.kitted && !old.armed());
    let mut pack = old.clone();
    assert_eq!(pack.equip(&planet.record), 2);
    assert_eq!(pack.equip(&planet.record), 0);
    assert_eq!(pack.items.len(), 2);
    let text = toml::to_string(&pack).expect("the pack writes");
    let read: Pack = toml::from_str(&text).expect("the pack reads back");
    assert!(read.kitted && read == pack);
}

/// An old pack that holds a tool already gets no kit, and is kitted for good.
#[test]
fn a_pack_with_a_tool_gets_no_kit() {
    let planet = home(3);
    let mut pack = Pack::default();
    pack.stow(
        Stack {
            stuff: Stuff::Mineral(Mineral::Basalt),
            material: Mineral::Basalt.material(),
            mass: 1.0,
        },
        f32::INFINITY,
    );
    let mut armed = Pack::default();
    armed.equip(&planet.record);
    let tool = armed.items[0].clone();
    pack.keep(tool.recipe, tool.materials);
    assert_eq!(pack.equip(&planet.record), 0);
    assert!(pack.kitted && pack.items.len() == 1);
}
