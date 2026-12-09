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
    /// A belt or a comet of the system chart, which has no button.
    Lane,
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
        (Pick::Lane(_), ..) => Kind::Lane,
        (Pick::Row, false, Some(Target::Body(_))) => Kind::Body,
        (Pick::Row, false, Some(Target::Star(_))) => Kind::Star,
        (Pick::Row, false, Some(Target::Galaxy(_))) => Kind::Galaxy,
        _ => Kind::Nothing,
    }
}

/// What the button that drops a pin in the middle of the surface map says. The pin that the
/// waypoint key drops is the one at the feet of the player.
pub const PIN_CENTRE: &str = "Pin map centre";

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
        Kind::World | Kind::Lane | Kind::Nothing => None,
    }
}

/// Returns the picture and the name of the Go button `go`.
fn going(go: Button) -> (Icon, &'static str) {
    match go.stop {
        true => (Icon::Stop, "Stop"),
        false => (Icon::Go, "Go"),
    }
}

/// Returns the place in `list` of the first button that does `act` and works.
fn first(list: &[Deed], act: Act) -> Option<usize> {
    let works = |deed: &Deed| deed.act == act && deed.enabled;
    list.iter().position(works)
}

/// Returns the buttons of the panel for a thing of `kind`, in order, `go` being what Go
/// offers for it. Go is the filled one while it works, else the button that opens the thing.
/// Where Go would fly home, the Home button stands for it, with the one key that flies home
/// everywhere, and works when Go would.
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
    let flies = go.filter(|go| go.home && !go.stop);
    let mut list = Vec::from_iter(open(kind).map(|face| plain(Act::Open, face)));
    list.extend(go.filter(|_| flies.is_none()).map(|go| Deed {
        enabled: go.enabled,
        ..plain(Act::Go, going(go))
    }));
    list.extend((places || kind == Kind::Nothing).then(|| Deed {
        enabled: flies.is_none_or(|go| go.enabled),
        ..plain(Act::Home, (Icon::Home, "Fly home"))
    }));
    list.extend((kind == Kind::World).then(|| plain(Act::Pin, (Icon::MapPin, PIN_CENTRE))));
    if kind == Kind::Pin {
        list.push(plain(Act::Rename, (Icon::Pencil, "Rename")));
        list.push(plain(Act::Remove, (Icon::Trash, "Remove")));
    }
    let home = first(&list, Act::Home).filter(|_| flies.is_some());
    if let Some(at) = first(&list, Act::Go).or(home).or(first(&list, Act::Open)) {
        list[at].primary = true;
    }
    list
}

#[cfg(test)]
#[path = "offers_tests.rs"]
mod tests;
