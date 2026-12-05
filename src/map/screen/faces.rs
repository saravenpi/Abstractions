//! What each entry of the list shows: an icon, a name and, at the right end, one fact, such
//! as how far it is. An empty group shows the sentence that says why.

use bevy::prelude::*;

use super::diagram::paint;
use super::diagram::tags::you;
use super::entries::{Entry, Why, entries};
use super::keys::PIN_KEY;
use super::source::Source;
use crate::computer::{Line, Tab, Target, Typing, distance, empty, host, is_moon};
use crate::map::here;
use crate::settings::KeyLabels;
use crate::ui::units::distance_short;
use crate::ui::{Icon, mark, theme};

/// What the right end of the row the player is at says.
pub const HERE: &str = "Here";

/// What the players say in a session with nobody else in it.
pub const ALONE: &str = "Nobody else is in this session.";

/// What one entry of the list shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    /// The entry.
    pub entry: Entry,
    /// Its icon and the colour of the icon.
    pub icon: Option<(Icon, Color)>,
    /// Its name, a heading or the sentence of an empty group.
    pub title: String,
    /// The fact at its right end.
    pub fact: String,
    /// True for a moon, set in under its planet.
    pub inset: bool,
    /// The colour of its disc, drawn in place of the icon: that of the same body on the map.
    pub disc: Option<Color>,
}

/// Returns the face of an entry that shows `title` with `icon` and `fact`.
fn face(entry: Entry, icon: Option<(Icon, Color)>, title: &str, fact: String) -> Face {
    Face {
        entry,
        icon,
        title: title.to_string(),
        fact,
        inset: false,
        disc: None,
    }
}

/// Returns the icon of the row `line` and its colour: what the place is, or the Go icon when
/// the course leads there, dimmed for a place never visited.
pub fn badge(line: &Line, course: bool) -> (Icon, Color) {
    let icon = match line.target {
        _ if course => Icon::Go,
        Target::Star(_) => Icon::Sun,
        Target::Galaxy(_) => Icon::Galaxy,
        Target::Body(_) if is_moon(line.target) => Icon::Moon,
        Target::Body(_) => Icon::Planet,
    };
    (
        icon,
        [theme::TEXT_2, theme::TEXT][usize::from(line.visited || course)],
    )
}

/// Returns the name the row `index` shows: its title, which for a moon drops the name of its
/// planet, since the planet stands above it and the row is set in under it.
pub fn short(lines: &[Line], index: usize) -> &str {
    let title = lines[index].title.as_str();
    let planet = host(lines, index).and_then(|at| lines[at].title.split(" (").next());
    let own = planet.and_then(|planet| title.strip_prefix(planet));
    own.map(str::trim_start)
        .filter(|own| !own.is_empty())
        .unwrap_or(title)
}

/// Returns the face of the row `index` of the board: a star, a planet, a moon or a galaxy, as
/// a disc of the colour it has on the map when that is known and the course does not lead
/// there. A planet, a star and a galaxy say how far they are, a moon what it is, since it is
/// as far as its planet, and the one row the player is at says so instead.
fn row(source: &Source, index: usize) -> Option<Face> {
    let lines = &source.board.lines;
    let line = lines.get(index)?;
    let course = source.course.0.0 == Some(line.target);
    let world = source.board.worlds.get(index).and_then(Option::as_ref);
    let star = source.universe.as_deref();
    let star = star.filter(|_| source.board.tab == Tab::System);
    let fact = match (you(lines, source.board.here) == Some(index), world) {
        (true, _) => HERE.to_string(),
        (false, Some(moon)) if is_moon(line.target) => moon.record.class.label().to_string(),
        (false, _) if is_moon(line.target) => String::new(),
        (false, _) => distance(line.distance),
    };
    Some(Face {
        inset: is_moon(line.target),
        disc: paint::of(line.target, world, star).filter(|_| !course),
        ..face(
            Entry::Row(index),
            Some(badge(line, course)),
            short(lines, index),
            fact,
        )
    })
}

/// Returns the face of the pin `index`: its name, or what is typed while it is renamed, and
/// how far it is on the planet of the player, or the planet it is on.
fn pin(source: &Source, index: usize) -> Option<Face> {
    let pin = source.places.pins.get(index)?;
    let universe = source.universe.as_deref()?;
    let planet = universe.planet(pin.body);
    let me = source.marks.2.spot().filter(|(body, _)| *body == pin.body);
    let fact = match me {
        Some((_, at)) => distance_short((pin.point(planet.radius) - at).length()),
        None => planet.name,
    };
    let title = match &*source.typing {
        Typing::Name(at, name) if *at == index => format!("{name}_"),
        _ => pin.name.clone(),
    };
    let icon = Some((Icon::MapPin, theme::PIN));
    Some(face(Entry::Pin(index), icon, &title, fact))
}

/// Returns the sentence of an empty group, the key that fills it in a keycap.
fn why(source: &Source, why: Why) -> String {
    let labels: KeyLabels = source.keys.1.get();
    match why {
        Why::NoPlace => empty(0, &source.board.filter),
        Why::NoPin => format!(
            "No pins yet. On a surface map, {} drops one in the middle.",
            mark(&labels.label(PIN_KEY))
        ),
        Why::Alone => ALONE.to_string(),
    }
}

/// Returns the face of `entry`, or nothing for one whose row, pin or player is gone.
fn of(source: &Source, entry: Entry) -> Option<Face> {
    match entry {
        Entry::Head(title) => Some(face(entry, None, title, String::new())),
        Entry::Row(index) => row(source, index),
        Entry::Pin(index) => pin(source, index),
        Entry::Mark(mark) => {
            let universe = source.universe.as_deref()?;
            let (icon, name) = mark.face();
            let at = here::place(mark, &source.marks);
            let me = source.marks.2.over();
            let said = here::said(mark, at, me, |body| universe.planet(body).name);
            Some(face(entry, Some((icon, theme::TEXT)), name, said))
        }
        Entry::Friend(index) => {
            let friend = source.friends().nth(index)?;
            let icon = Some((Icon::User, friend.color));
            Some(face(entry, icon, &friend.label, String::new()))
        }
        Entry::Empty(reason) => Some(face(entry, None, &why(source, reason), String::new())),
    }
}

/// Returns the faces of the list, top to bottom.
pub fn faces(source: &Source) -> Vec<Face> {
    let list = entries(source.counts());
    list.into_iter()
        .filter_map(|entry| of(source, entry))
        .collect()
}

#[cfg(test)]
#[path = "faces_tests.rs"]
mod tests;
