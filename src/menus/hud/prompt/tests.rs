//! Tests of the hints of the prompt line: a chest names one action, not its break click, and no
//! key is typed in the words. Also the held gun: empty or low it offers to reload on
//! its key, and empty with no round it says so. The pilot of a ship with a laser sees its key.

use bevy::prelude::MouseButton;

use super::super::beam::laser_line;
use super::{Cue, gun_line, offered, other};
use crate::craft::Pack;
use crate::craft::gun::GunKind;
use crate::craft::gun::reload::RELOAD_KEY;
use crate::craft::matter::{Mineral, Stuff};
use crate::player::{Offer, Verb};
use crate::settings::Keymap;

/// A chest and a workbench give one hint: they open on the right mouse button, with no key typed
/// in the words, and their break on the left button is not named beside it. The workshop of the
/// ship only opens, and a thing with one action has no second hint.
#[test]
fn a_chest_gives_one_hint() {
    let keys = Keymap::default();
    let open = |thing| Offer {
        verb: Verb::Open,
        thing,
        grams: None,
        down: None,
    };
    let row = |cue: Cue, words: &str| (cue, words.to_string());
    let right = Cue::Mouse(MouseButton::Right);
    for (thing, words) in [("chest", "Open chest"), ("workbench", "Open workbench")] {
        assert_eq!(offered(open(thing), &keys), row(right, words));
        assert_eq!(other(open(thing), &keys), None, "{thing}");
    }
    let shop = open("workshop");
    assert_eq!(offered(shop, &keys), row(right, "Open workshop"));
    assert_eq!(other(shop, &keys), None);
    let take = Offer {
        verb: Verb::Take,
        ..shop
    };
    assert_eq!(other(take, &keys), None);
}

/// Returns a pack whose held slot holds a rifle with `loaded` rounds, and `spare` flint bullets.
fn armed(loaded: u8, spare: u16) -> Pack {
    let mut pack = Pack::default();
    let id = pack
        .keep_gun(GunKind::MineralRifle, Mineral::Ironstone)
        .expect("a gun slot");
    pack.bar.held = 0;
    let gun = pack.gun_mut(id).expect("the gun");
    gun.loaded = loaded;
    gun.ammo = (loaded > 0).then_some(Mineral::Flint);
    if spare > 0 {
        let stuff = Stuff::Bullet(Mineral::Flint);
        pack.add_stack(stuff, Mineral::Flint.material(), spare);
    }
    pack
}

/// An empty gun with rounds in the pack offers "Reload" on the reload key; a full one offers
/// nothing; an empty one with no round says so in words, with no key.
#[test]
fn an_empty_gun_offers_to_reload() {
    let empty = armed(0, 5);
    assert!(empty.held_gun().is_some(), "the rifle is held");
    let reload = Some((Cue::Key(RELOAD_KEY), "Reload".to_string()));
    assert_eq!(gun_line(&empty), (reload, None));
    let capacity = GunKind::MineralRifle.stats().capacity;
    assert_eq!(gun_line(&armed(capacity, 5)), (None, None));
    let dry = gun_line(&armed(0, 0));
    assert_eq!(dry, (None, Some("No rounds for this gun".to_string())));
    assert_eq!(gun_line(&Pack::default()), (None, None));
}

/// Ground dug 0.4 m deep says so on the left mouse button; untouched or barely scraped ground says only
/// "Dig ground".
#[test]
fn the_ground_prompt_names_the_depth() {
    let keys = Keymap::default();
    let dig = |down| Offer {
        verb: Verb::Stone,
        thing: "ground",
        grams: None,
        down,
    };
    let dug = offered(dig(Some(40)), &keys);
    let left = Cue::Mouse(MouseButton::Left);
    assert_eq!(dug, (left, "Dig ground, 0.4 m down".to_string()));
    assert_eq!(super::said::ground(Some(250)), "Dig ground, 2.5 m down");
    assert_eq!(offered(dig(Some(2)), &keys).1, "Dig ground");
    assert_eq!(offered(dig(None), &keys).1, "Dig ground");
}

/// A vein laid bare is named after the depth of the ground; a rock, which has no depth, is not.
#[test]
fn the_ground_prompt_names_a_bare_vein() {
    let keys = Keymap::default();
    let aimed = |thing, down| Offer {
        verb: Verb::Stone,
        thing,
        grams: None,
        down,
    };
    let vein = offered(aimed("copper", Some(120)), &keys).1;
    assert_eq!(vein, "Dig ground, 1.2 m down: copper vein");
    assert_eq!(offered(aimed("rock", None), &keys).1, "Break off stone");
}

/// The pilot of a ship with a mining laser sees its fire key, on F by default and on the key they
/// moved it to; a passenger and a ship with no laser see nothing.
#[test]
fn the_pilot_sees_the_fire_key_of_the_laser() {
    let mut keys = Keymap::default();
    let hint = |cue| Some((Cue::Key(cue), "Fire laser (hold)".to_string()));
    assert_eq!(
        laser_line(1, true, &keys),
        hint(bevy::prelude::KeyCode::KeyF)
    );
    keys.ship.fire = bevy::prelude::KeyCode::KeyH;
    assert_eq!(
        laser_line(2, true, &keys),
        hint(bevy::prelude::KeyCode::KeyH)
    );
    assert_eq!(
        (laser_line(1, false, &keys), laser_line(0, true, &keys)),
        (None, None)
    );
}
