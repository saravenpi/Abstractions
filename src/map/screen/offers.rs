//! The actions the detail panel offers for the one thing selected, as buttons that each show
//! their key. What is offered depends only on the kind of thing and on what Go can do.

use bevy::prelude::*;

use super::desk::Pick;
use crate::computer::Target;
use crate::map::deeds::Button;
use crate::ui::Icon;

/// What a button of the detail panel, or its key, does.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Go into the selected place, or show the selected pin, mark or player on its map.
    Open,
    /// Send the ship to the selected place, or stop the route it flies.
    Go,
    /// Fly home in one command.
    Home,
    /// Drop a pin in the middle of the surface map.
    Pin,
    /// Rename the selected pin.
    Rename,
    /// Remove the selected pin.
    Remove,
    /// Go back to the level before.
    Back,
}

/// The kind of thing selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The world whose surface is shown, with nothing selected on it.
    World,
    /// A planet or a moon of a system chart.
    Body,
    /// A star.
    Star,
    /// A galaxy.
    Galaxy,
    /// A pin.
    Pin,
    /// The player, home or the ship.
    Mark,
    /// Another player.
    Friend,
    /// Nothing, on a chart.
    Nothing,
}

/// Returns the kind of thing `pick` selects: `pinned` says a pin is selected, `surface` that
/// the map shows the surface of a world, and `row` is the place under the cursor of a chart.
pub fn kind(pick: Pick, pinned: bool, surface: bool, row: Option<Target>) -> Kind {
    match (pick, surface, row) {
        (Pick::Pin, ..) if pinned => Kind::Pin,
        (Pick::Mark(_), ..) => Kind::Mark,
        (Pick::Friend(_), ..) => Kind::Friend,
        (_, true, _) => Kind::World,
        (Pick::Row, false, Some(Target::Body(_))) => Kind::Body,
        (Pick::Row, false, Some(Target::Star(_))) => Kind::Star,
        (Pick::Row, false, Some(Target::Galaxy(_))) => Kind::Galaxy,
        _ => Kind::Nothing,
    }
}

/// One button of the detail panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deed {
    /// What it does.
    pub act: Act,
    /// Its picture.
    pub icon: Icon,
    /// Its name.
    pub words: &'static str,
    /// False while pressing it does nothing; the sentence under the buttons says why.
    pub enabled: bool,
    /// True for the one filled button of the panel.
    pub primary: bool,
}

/// Returns the button that goes into a thing of `kind` or shows it, if it has one.
fn open(kind: Kind) -> Option<(Icon, &'static str)> {
    match kind {
        Kind::Body => Some((Icon::Map, "Open map")),
        Kind::Star => Some((Icon::Orbit, "Open system")),
        Kind::Galaxy => Some((Icon::Star, "Open stars")),
        Kind::Pin | Kind::Mark | Kind::Friend => Some((Icon::Eye, "Show")),
        Kind::World | Kind::Nothing => None,
    }
}

/// Returns the picture and the name of the Go button `go`.
fn going(go: Button) -> (Icon, &'static str) {
    match (go.stop, go.home) {
        (true, _) => (Icon::Stop, "Stop"),
        (false, true) => (Icon::Home, "Fly home"),
        (false, false) => (Icon::Go, "Go"),
    }
}

/// Returns the place in `list` of the first button that does `act` and works.
fn first(list: &[Deed], act: Act) -> Option<usize> {
    let works = |deed: &Deed| deed.act == act && deed.enabled;
    list.iter().position(works)
}

/// Returns the buttons of the panel for a thing of `kind`, in order, `go` being what Go
/// offers for it. Go is the filled one while it works, else the button that opens the thing.
/// Home is left out where Go already flies home.
pub fn deeds(kind: Kind, go: Option<Button>) -> Vec<Deed> {
    let plain = |act, (icon, words): (Icon, &'static str)| Deed {
        act,
        icon,
        words,
        enabled: true,
        primary: false,
    };
    let places = matches!(kind, Kind::World | Kind::Body | Kind::Star | Kind::Galaxy);
    let go = go.filter(|_| places || kind == Kind::Pin);
    let mut list = Vec::from_iter(open(kind).map(|face| plain(Act::Open, face)));
    list.extend(go.map(|go| Deed {
        enabled: go.enabled,
        ..plain(Act::Go, going(go))
    }));
    let home = (places || kind == Kind::Nothing) && !go.is_some_and(|go| go.home && !go.stop);
    list.extend(home.then(|| plain(Act::Home, (Icon::Home, "Fly home"))));
    list.extend((kind == Kind::World).then(|| plain(Act::Pin, (Icon::MapPin, "Pin here"))));
    if kind == Kind::Pin {
        list.push(plain(Act::Rename, (Icon::Pencil, "Rename")));
        list.push(plain(Act::Remove, (Icon::Trash, "Remove")));
    }
    if let Some(at) = first(&list, Act::Go).or(first(&list, Act::Open)) {
        list[at].primary = true;
    }
    list
}

#[cfg(test)]
#[path = "offers_tests.rs"]
mod tests;
