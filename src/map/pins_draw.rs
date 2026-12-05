//! Drawing the pool of markers: each node moved to its pixel and dressed as the icon of what it
//! stands for, the rest hidden. The point of a pin is the tip of its glyph. A name steps aside,
//! to the left of its marker, above or under it, from any marker and from a name drawn before
//! it, and is left out when no place is free, so names stay readable where markers crowd, but
//! the selected and the hovered marker always show theirs. Only what changed is written.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec2;
use bevy::prelude::*;

use super::geo::copy_near;
use super::glance::listed;
use super::level::Level;
use super::pins::{GLYPH_SIZE, NAME_GAP, POOL, PinDot, PinLabel, PinSlot, Pins};
use super::pins_join::told;
use super::places::Places;
use super::screen::Scope;
use super::screen::measure::OVERLAY;
use super::surface::Surface;
use crate::computer::{Plea, SIZE, place};
use crate::menus::{Marker, MarkerKind, Markers};
use crate::ui::{Icon, Role, theme};

/// How many times larger the selected marker of a planet is drawn: 24 pixels against 16.
pub const CHOSEN: f32 = 1.5;

/// The look of one marker: its icon, its colour and its name. Markers have no outline and no
/// fill behind the icon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dress<'a> {
    /// The icon.
    pub icon: Icon,
    /// Colour of the icon.
    pub fill: Color,
    /// The name written beside it.
    pub name: &'a str,
}

/// Returns the icon of a marker of `kind` and the name it has without a label.
pub fn shape(kind: MarkerKind) -> (Icon, &'static str) {
    match kind {
        MarkerKind::Friend => (Icon::User, "Player"),
        MarkerKind::Waypoint | MarkerKind::Favourite => (Icon::MapPin, "Pin"),
        MarkerKind::Home => (Icon::Home, "Home"),
        MarkerKind::Ship => (Icon::ShipParked, "Ship"),
        MarkerKind::Herd => (Icon::Animal, "Herd"),
        MarkerKind::Tool => (Icon::Pack, "Tool"),
        MarkerKind::Course => (Icon::Go, "Course"),
    }
}

/// Returns the look of `marker`, or of the player for nothing: the player, home and the ship
/// white, every other marker in its own colour, which a pin has in the pin colour.
pub fn dress(marker: Option<&Marker>) -> Dress<'_> {
    let Some(marker) = marker else {
        return Dress {
            icon: Icon::User,
            fill: theme::TEXT,
            name: "You",
        };
    };
    let (icon, name) = shape(marker.kind);
    let plain = matches!(marker.kind, MarkerKind::Home | MarkerKind::Ship);
    Dress {
        icon,
        fill: [marker.color, theme::TEXT][usize::from(plain)],
        name: if marker.label.is_empty() {
            name
        } else {
            &marker.label
        },
    }
}

/// Where a marker is drawn, in pixels of the map, and how many characters its name has.
pub type Spot = Option<(Vec2, usize)>;

/// Returns the corner of the name of each marker, in pixels from its point, or nothing where
/// it is left out. Each name takes the first free place around its marker, right, left, above
/// or under it: clear of the icon of every marker, centred on its point or lifted onto it as a
/// pin is, and of the names placed before it, and inside `room`, the pixels of the map from
/// its top left corner that nothing is written over. The player comes first, so their name
/// shows wherever there is room.
pub fn named(spots: &[Spot; POOL], room: Vec2) -> [Option<Vec2>; POOL] {
    let half = 0.5 * GLYPH_SIZE;
    let icon = |at: Vec2| Rect::from_corners(at - Vec2::new(half, GLYPH_SIZE), at + half);
    let drawn = || spots.iter().flatten();
    let mut taken: Vec<Rect> = drawn().map(|(at, _)| icon(*at)).collect();
    let asks: Vec<Plea> = drawn().map(|(at, chars)| (*at, NAME_GAP, *chars)).collect();
    let fits = |rect: Rect| rect.min.min_element() >= 0.0 && rect.max.cmple(room).all();
    let mut rooms = place(&asks, &mut taken, (POOL, fits)).into_iter();
    std::array::from_fn(|index| {
        let (at, _) = spots[index]?;
        Some(rooms.next()??.min - at)
    })
}

/// The nodes of the pool.
#[derive(SystemParam)]
pub struct Pool<'w, 's> {
    /// The nodes moved to the markers.
    slots: Query<'w, 's, (&'static PinSlot, &'static mut Node), Without<PinLabel>>,
    /// Their icons.
    dots: Query<
        'w,
        's,
        (
            &'static PinDot,
            &'static mut Text,
            &'static mut TextColor,
            &'static mut UiTransform,
        ),
        Without<PinLabel>,
    >,
    /// Their names.
    labels: Query<'w, 's, Label, (Without<PinDot>, Without<PinSlot>)>,
}

/// The name of a pin: which pin, its text and where it sits.
type Label = (&'static PinLabel, &'static mut Text, &'static mut Node);

/// Moves each node of the pool to its marker and hides the nodes left over.
fn moved(pool: &mut Pool, wanted: impl Fn(usize) -> Option<Vec2>) {
    for (PinSlot(index), mut node) in &mut pool.slots {
        let at = wanted(*index);
        let shown = (
            at.map_or(Display::None, |_| Display::Flex),
            at.map_or(auto(), |at| px(at.x)),
            at.map_or(auto(), |at| px(at.y)),
        );
        if (node.display, node.left, node.top) != shown {
            (node.display, node.left, node.top) = shown;
        }
    }
}

/// Sets the icon and the colour of the dot of each node of the pool as `look` says, and sizes
/// it, the node `chosen` larger than the others. A pin is lifted so that its tip, not its
/// middle, is on its point.
fn paint<'a>(pool: &mut Pool, look: &impl Fn(usize) -> Option<Dress<'a>>, chosen: Option<usize>) {
    for (PinDot(index), mut face, mut color, mut place) in &mut pool.dots {
        let Some(dress) = look(*index) else {
            continue;
        };
        face.set_if_neq(Text(dress.icon.glyph()));
        color.set_if_neq(TextColor(dress.fill));
        let scale = [1.0, CHOSEN][usize::from(chosen == Some(*index))];
        let lift = [0.0, 0.5 * GLYPH_SIZE * scale][usize::from(dress.icon == Icon::MapPin)];
        let wanted = UiTransform {
            translation: Val2::px(0.0, -lift),
            scale: Vec2::splat(scale),
            rotation: Rot2::IDENTITY,
        };
        place.set_if_neq(wanted);
    }
}

/// Draws every marker of [`Pins`] on the level shown, the player and the ship under one name
/// while they stand together, with the names [`named`] places, and the
/// name of the selected and of the hovered marker besides, to the right of its icon when no
/// place is free. The selected marker of a planet is drawn larger: the one clicked on the map,
/// or the one of the pin selected in the list.
pub(super) fn draw(
    (pins, markers, level): (Res<Pins>, Res<Markers>, Res<Level>),
    (surface, scope, places): (Res<Surface>, Res<Scope>, Res<Places>),
    mut pool: Pool,
) {
    let high = [SIZE, scope.view.y][usize::from(scope.view.y > 0.0)];
    let at = |index: usize| Some(pixel(&surface, pins.0.get(index)?.at) / SIZE * high);
    let points: [Option<Vec2>; POOL] = std::array::from_fn(at);
    let looks = told(&pins, &markers, &points);
    let look = |index: usize| looks.get(index).copied().flatten();
    let spots: [Spot; POOL] =
        std::array::from_fn(|index| Some((points[index]?, look(index)?.name.chars().count())));
    let flat = |pick: Option<usize>| pick.filter(|_| *level != Level::Chart);
    let picked = surface.chosen.or_else(|| listed(&places, &pins, &markers));
    let (chosen, hover) = (flat(picked), flat(surface.hover));
    let beside = Vec2::new(NAME_GAP, -0.5 * Role::Small.line());
    let room = surface.lens.frame() / SIZE * high - Vec2::Y * OVERLAY;
    let mut corners = named(&spots, room);
    for pick in [chosen, hover]
        .into_iter()
        .flatten()
        .filter(|pick| *pick < POOL)
    {
        corners[pick] = corners[pick].or(Some(beside));
    }
    moved(&mut pool, |index| spots[index].map(|(at, _)| at));
    paint(&mut pool, &look, chosen);
    write_names(&mut pool, &look, &corners);
}

/// Writes the name of each node of the pool at its corner as `corners` gives it, and empties
/// the names left out.
fn write_names<'a>(
    pool: &mut Pool,
    look: &impl Fn(usize) -> Option<Dress<'a>>,
    corners: &[Option<Vec2>; POOL],
) {
    for (PinLabel(index), mut text, mut node) in &mut pool.labels {
        let corner = corners.get(*index).copied().flatten();
        let wanted = look(*index).map(|dress| ["", dress.name][usize::from(corner.is_some())]);
        if let Some(name) = wanted.filter(|name| text.0 != *name) {
            text.0 = name.to_string();
        }
        if let Some(corner) = corner.filter(|_| wanted.is_some()) {
            let place = (px(corner.x), px(corner.y));
            if (node.left, node.top) != place {
                (node.left, node.top) = place;
            }
        }
    }
}

/// Returns the pixel of the flat map the chart point `at` is drawn at: its copy nearest the
/// longitude the lens looks at.
pub(super) fn pixel(surface: &Surface, at: DVec2) -> Vec2 {
    surface.lens.to_map(copy_near(at, surface.lens.centre.x))
}
