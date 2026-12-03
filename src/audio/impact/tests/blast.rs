//! The boom of an explosion: every blast of the ground is heard from where it burst, a wider one
//! deeper, and no other shock of the ground plays it.

use bevy::prelude::*;

use super::super::guns::{blasts, boom};
use super::super::kind::{Kind, Matter};
use super::super::rotor::Rotor;
use crate::audio::{AudioCue, Origin, Sound};
use crate::effects::{Quake, Shock};

/// Returns a shock of `shock` four metres wide at `at`.
fn quake(shock: Shock, at: Vec3) -> Quake {
    Quake {
        at,
        up: Vec3::Y,
        size: 4.0,
        colour: [0.4, 0.4, 0.4],
        shock,
        ground: None,
    }
}

/// A blast is a boom in the soil, deeper for a wider one.
#[test]
fn a_wider_blast_booms_deeper() {
    let (small, wide) = (boom(1.0), boom(5.0));
    assert_eq!((wide.kind, wide.matter), (Kind::Blast, Matter::Soil));
    assert!(wide.size > small.size);
}

/// A blast of the ground plays one boom from where it burst; a stomp plays none here.
#[test]
fn a_blast_is_heard_where_it_burst() {
    let mut app = App::new();
    app.add_message::<Quake>()
        .add_message::<Sound>()
        .init_resource::<Rotor>()
        .add_systems(Update, blasts);
    let at = Vec3::new(3.0, 0.0, -20.0);
    app.world_mut().write_message(quake(Shock::Blast, at));
    app.world_mut()
        .write_message(quake(Shock::Stomp, Vec3::ZERO));
    app.update();
    let all = app.world().resource::<Messages<Sound>>();
    let heard: Vec<Sound> = all.get_cursor().read(all).copied().collect();
    let [sound] = heard.as_slice() else {
        panic!("one boom, got {heard:?}");
    };
    assert!(matches!(sound.cue, AudioCue::Strike(s) if s.kind == Kind::Blast));
    assert!(matches!(sound.from, Origin::At(from, _) if from == at));
}
