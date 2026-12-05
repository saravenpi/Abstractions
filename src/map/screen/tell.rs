//! What the detail panel says about the one thing selected, and what Go offers for it, worked
//! out from the [`Source`] of the screen.

use super::desk::Pick;
use super::offers::Kind;
use super::sheet;
use super::source::Source;
use crate::computer::{Ask, Card, Keys, Odds, Target};
use crate::map::deeds::{Button, Offer, eta, offer};
use crate::map::here::{self, IN_SPACE};
use crate::menus::Resolver;
use crate::saves::Pin;
use crate::settings::Keymap;
use crate::space::Travel;
use crate::ui::units::distance_short;
use crate::universe::Universe;

/// What the panel of a pin says can be done with it.
pub const PIN_NOTE: &str =
    "On its planet the compass leads to it. From anywhere else Go flies to its planet.";

/// What the panel of a player says can be done with them.
pub const FRIEND_NOTE: &str = "Another player of this session.";

/// Returns where `pin` is for a player at `me`: how far on its own planet, else its planet.
fn pin_said(pin: &Pin, source: &Source, universe: &Universe) -> String {
    let planet = universe.planet(pin.body);
    let me = source.marks.2.spot().filter(|(body, _)| *body == pin.body);
    match me {
        Some((_, at)) => {
            let away = (pin.point(planet.radius) - at).length();
            format!("{} away on {}", distance_short(away), planet.name)
        }
        None => format!("On {}", planet.name),
    }
}

/// Returns where the player at rank `index` among the friends is, and their name.
fn friend_said(index: usize, source: &Source, universe: &Universe) -> Option<(String, String)> {
    let marker = source.friends().nth(index)?;
    let frame = source.marks.1.as_deref().map(|anchor| anchor.frame);
    let said = match Resolver::on(frame).on_ground(marker.place) {
        Some((body, _)) => format!("On {}", universe.planet(body).name),
        None => IN_SPACE.to_string(),
    };
    Some((marker.label.clone(), said))
}

/// Returns what the detail panel says about the one thing selected.
pub fn card(source: &Source, odds: &mut Odds) -> Card {
    let Some(universe) = source.universe.as_deref() else {
        return sheet::nothing();
    };
    let name = |body| universe.planet(body).name;
    let found = match (source.kind(), source.desk.pick) {
        (Kind::Pin, _) => source
            .pin()
            .map(|(_, pin)| sheet::named(&pin.name, pin_said(pin, source, universe), PIN_NOTE)),
        (Kind::Mark, Pick::Mark(mark)) => {
            let at = here::place(mark, &source.marks);
            let said = here::said(mark, at, source.marks.2.over(), name);
            Some(sheet::mark(mark, said))
        }
        (Kind::Friend, Pick::Friend(index)) => friend_said(index, source, universe)
            .map(|(name, said)| sheet::named(&name, said, FRIEND_NOTE)),
        (Kind::Nothing, _) => None,
        _ => source.line().map(|(line, world)| {
            let life = world.map(|body| odds.rows(universe, body, line.visited));
            sheet::place(line, (world, life), universe)
        }),
    };
    found.unwrap_or_else(sheet::nothing)
}

/// Returns the names of the Go keys under the bindings of the player.
fn keys(source: &Source) -> Keys {
    let (settings, labels) = &source.keys;
    let map = settings
        .as_ref()
        .map_or_else(Keymap::default, |held| held.controls.keys);
    Keys::of(&map, &labels.get())
}

/// Returns what Go offers for the place `target`: its button and the sentence that says how
/// long the trip takes or why it cannot start.
fn flight(source: &Source, target: Target, universe: &Universe) -> Offer {
    let (location, telemetry) = &source.seat;
    let speed = telemetry.as_ref().map_or(0.0, |ship| ship.orbital_speed);
    let name = target.name(universe);
    let time = eta(&source.board.lines, source.board.here, target, speed);
    let keys = keys(source);
    let ask = Ask {
        name: &name,
        ours: source.course.0.0 == Some(target),
        here: source.board.here.contains(&Some(target)),
        seated: location
            .as_ref()
            .is_some_and(|at| at.travel == Travel::InShip),
        status: *source.course.1,
        eta: time.as_deref(),
        keys: &keys,
        home: target == Target::Body(universe.home()),
    };
    offer(Some(&ask))
}

/// What Go says for a pin on the planet the player stands on. How far the pin is stands
/// under its name, once.
pub const PIN_GO: &str = "Go follows it by compass.";

/// Returns what Go offers for the thing selected. A pin on the planet the player stands on
/// is followed by compass, so its Go always works. A mark or a player has no Go.
pub fn go(source: &Source) -> Offer {
    let quiet = Offer {
        button: None,
        sentence: String::new(),
    };
    let Some(universe) = source.universe.as_deref() else {
        return quiet;
    };
    let here = source.marks.2.spot().map(|(body, _)| body);
    let near = source.pin().filter(|(_, pin)| Some(pin.body) == here);
    match (source.kind(), near, source.target()) {
        (Kind::Pin, Some(_), _) => Offer {
            button: Some(Button {
                stop: false,
                enabled: true,
                home: false,
            }),
            sentence: PIN_GO.to_string(),
        },
        (Kind::Nothing, ..) => offer(None),
        (_, _, Some(target)) => flight(source, target, universe),
        _ => quiet,
    }
}
