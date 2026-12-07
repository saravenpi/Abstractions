//! Tests of the feeds: the words of the toasts made from the lines other areas write, and the
//! systems that hear a friend and a pick.

use bevy::prelude::*;

use super::feed::{Heard, friends, picked};
use super::gain::split;
use super::words::{bench, cut, ground, pickup, presence, session};
use crate::craft::ground::TAKEN;
use crate::craft::matter::{Bag, Stuff, WoodKind};
use crate::craft::pack::limit::{
    BASE_WORDS, SEAM_WORDS, SHARED_WORDS, depth_refusal, fill_refusal,
};
use crate::craft::pack::{Kept, Notice};
use crate::net::{PlayerJoined, PlayerLeft};
use crate::ui::{Icon, Toast, Weight};
use crate::world::vox::worn_words;
use abstractions_net::wire::CarveRefusal;

/// The line the pack really writes after a pick becomes a gain in kilograms, which counts up; a
/// full pack and a stone too hard are warnings with their reason.
#[test]
fn a_pick_is_a_gain_and_a_refusal_is_a_warning() {
    let line = Notice::of(&Stuff::Wood(WoodKind::Log), 0.4).line;
    let toast = pickup(&line);
    let gain = split(&toast.title).expect("a pick is a gain");
    assert_eq!((gain.amount, gain.places, gain.unit), (0.4, 1, "kg"));
    assert_eq!((toast.icon, toast.weight), (Icon::Pack, Weight::Note));
    assert!(line.starts_with(gain.name), "{line}");
    let full = pickup("Pack full!");
    assert_eq!(full.title, "Pack full");
    assert_eq!((full.icon, full.weight), (Icon::Pack, Weight::Warn));
    let hard = pickup("Too hard! Needs iron tools");
    assert_eq!(hard.title, "Too hard");
    assert_eq!(hard.detail.as_deref(), Some("Needs iron tools"));
    assert_eq!((hard.icon, hard.weight), (Icon::Danger, Weight::Warn));
    let heavy = pickup("Too heavy: 26.6 of 25.0 kg with the chest. Drop something first");
    assert_eq!(heavy.title, "Too heavy");
    let detail = Some("26.6 of 25.0 kg with the chest. Drop something first");
    assert_eq!(heavy.detail.as_deref(), detail);
    assert_eq!((heavy.icon, heavy.weight), (Icon::Pack, Weight::Warn));
}

/// A sentence is cut at its first break, and a line with none loses its closing mark.
#[test]
fn a_line_is_cut_into_a_title_and_a_detail() {
    assert_eq!(cut("Made 3 Arrow."), ("Made 3 Arrow", None));
    assert_eq!(
        cut("Pins full: remove one"),
        ("Pins full", Some("remove one"))
    );
    let made = "Made a flint axe. It is in slot 2: press 2 to hold it.";
    assert_eq!(cut(made).0, "Made a flint axe");
    assert_eq!(cut("Flint 2.5 kg"), ("Flint 2.5 kg", None));
}

/// The lines of the ground warn, but a slain boss is rare; the lines of the session name pins
/// and the network.
#[test]
fn lines_of_the_ground_and_the_session_get_their_weight() {
    let taken = ground(TAKEN);
    assert_eq!((taken.title.as_str(), taken.weight), (TAKEN, Weight::Warn));
    let slain = ground("Slain: Rex — Boss trophy cache dropped!");
    assert_eq!(slain.title, "Slain: Rex");
    assert_eq!(slain.detail.as_deref(), Some("Boss trophy cache dropped!"));
    assert_eq!((slain.icon, slain.weight), (Icon::Skull, Weight::Great));
    let cases = [
        ("Pin 3 placed", Icon::MapPin, Weight::Note),
        ("Pin 3 removed", Icon::MapPin, Weight::Note),
        ("At Pin 3", Icon::MapPin, Weight::Good),
        ("Pins full: remove one", Icon::MapPin, Weight::Warn),
        ("New server key 7F3A-91C2-0B5E", Icon::Wifi, Weight::Note),
        (
            "Could not open to LAN: port taken",
            Icon::Wifi,
            Weight::Warn,
        ),
    ];
    for (line, icon, weight) in cases {
        let toast = session(line);
        assert_eq!((toast.icon, toast.weight), (icon, weight), "{line}");
    }
}

/// The notes of the workshop that say something was made or put on become toasts; the others,
/// such as why a deed failed, do not.
#[test]
fn deeds_of_the_workshop_are_told() {
    let made = bench("Made a flint axe. It is in slot 2: press 2 to hold it.").unwrap();
    assert_eq!(made.title, "Made a flint axe");
    assert_eq!((made.detail, made.weight), (None, Weight::Good));
    assert_eq!(bench("Made 3 Arrow.").unwrap().title, "Made 3 Arrow");
    assert_eq!(bench("Equipped Iron helmet.").unwrap().icon, Icon::Shield);
    let worn = bench(&Kept::note(Ok(Bag::Satchel))).expect("a worn backpack is told");
    assert_eq!(worn.icon, Icon::Pack);
    assert_eq!(bench(&Kept::note(Err(Kept::Full))), None);
    assert_eq!(bench("Not enough material for that tool."), None);
    assert_eq!(bench(""), None);
}

/// Returns and forgets every toast written since the last call.
fn told(app: &mut App) -> Vec<Toast> {
    let mut toasts = app.world_mut().resource_mut::<Messages<Toast>>();
    let all: Vec<Toast> = toasts.drain().collect();
    all
}

/// A friend who joins and one who leaves are each told, by name.
#[test]
fn friends_are_told_by_name() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<PlayerJoined>()
        .add_message::<PlayerLeft>()
        .add_message::<Toast>()
        .add_systems(Update, friends);
    let name = "Ada".to_string();
    app.world_mut().write_message(PlayerJoined { name });
    let name = "Lin".to_string();
    app.world_mut().write_message(PlayerLeft { name });
    app.update();
    assert_eq!(
        told(&mut app),
        [presence("Ada", true), presence("Lin", false)]
    );
    assert_eq!(presence("Ada", true).title, "Ada joined");
    assert_eq!(presence("Lin", false).title, "Lin left");
}

/// A line of the pack is told once, however long it lasts, and told again when it is written anew.
#[test]
fn a_pick_is_told_once_per_line() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Heard>()
        .add_message::<Toast>()
        .add_systems(Update, picked);
    let fresh = Notice::of(&Stuff::Wood(WoodKind::Log), 1.0);
    app.insert_resource(fresh.clone());
    app.update();
    assert_eq!(told(&mut app).len(), 1);
    app.world_mut().resource_mut::<Notice>().left -= 0.5;
    app.update();
    assert!(told(&mut app).is_empty());
    app.insert_resource(fresh);
    app.update();
    assert_eq!(told(&mut app).len(), 1);
    app.world_mut().resource_mut::<Notice>().left = 0.0;
    app.update();
    assert!(told(&mut app).is_empty());
}

/// Every line that refuses a dig makes a toast whose title fits one line of the chip, with the
/// rest as its detail: a longer title wraps and the chip cuts its last words off.
#[test]
fn a_dig_refusal_has_a_title_of_one_line() {
    let mut lines: Vec<String> = [BASE_WORDS, SHARED_WORDS, SEAM_WORDS]
        .map(str::to_string)
        .to_vec();
    lines
        .extend([CarveRefusal::Region, CarveRefusal::World].map(|why| worn_words(why).to_string()));
    lines.extend((0..5).map(depth_refusal));
    lines.extend([fill_refusal(375.0, 0.0), fill_refusal(3000.0, 19.5)]);
    lines.push("Too hard! Needs a tier 5 pickaxe (moissanite or lonsdaleite)".to_string());
    for line in lines {
        let toast = pickup(&line);
        assert!(toast.title.chars().count() <= 28, "{line}");
        assert!(toast.detail.is_some(), "{line}");
        assert_eq!(toast.weight, Weight::Warn, "{line}");
    }
}
