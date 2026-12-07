//! The instrument block shown while seated in the ship, and the system that fills it.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::beam::tone;
use super::context::{Context, Element, Where};
use super::flight::{Flight, Gauge, reading, symbol};
use crate::computer::{Destination, RouteStatus, status_line};
use crate::gear::Gear;
use crate::player::Player;
use crate::ship::cargo::laser::{Laser, Rig};
use crate::ship::{Ship, ShipTelemetry, WarpState};
use crate::space::{Anchor, Frame, altitude};
use crate::ui::{Icon, Role, Tone, cell, icon_sized, text, theme};
use crate::universe::{PlanetClass, Universe};
use crate::world::Planet;

/// Width of the label column of the instruments, in pixels: the longest label, "Stabiliser" or
/// "Highest point".
pub(super) const LABEL_WIDTH: f32 = 112.0;

/// Width of the bar that fills while the warp drive spools, in pixels.
const BAR_WIDTH: f32 = 160.0;

/// Marks the block of instruments.
#[derive(Component)]
pub(super) struct Instruments;

/// Marks the value text of an instrument.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Reading(Gauge);

/// Marks the icon of an instrument.
#[derive(Component, Debug, Clone, Copy)]
pub(super) struct Symbol(Gauge);

/// Marks the bar that fills while the warp drive spools.
#[derive(Component)]
pub(super) struct SpoolBar;

/// Marks the track of the spool bar, hidden unless the drive spools.
#[derive(Component)]
pub(super) struct Track;

/// One instrument: its icon, its label, its value and, after it, the key that switches it if
/// one does, hidden until it has something to show.
fn row((gauge, name): (Gauge, &'static str)) -> impl Bundle {
    (
        gauge,
        Node {
            display: Display::None,
            align_items: AlignItems::Center,
            column_gap: px(theme::S2),
            ..default()
        },
        children![
            (
                Symbol(gauge),
                icon_sized(Icon::Radius, Tone::Plain, theme::ICON_SMALL)
            ),
            cell(LABEL_WIDTH, text(name, Role::Small, theme::TEXT)),
            (
                Reading(gauge),
                text("", Role::Small, theme::TEXT),
                TextLayout::no_wrap()
            ),
        ],
    )
}

/// The thin bar that fills while the warp drive spools.
fn bar() -> impl Bundle {
    (
        Track,
        Node {
            display: Display::None,
            width: px(BAR_WIDTH),
            height: px(4),
            margin: UiRect::top(px(theme::S2)),
            ..default()
        },
        BackgroundColor(theme::HOVER),
        children![(
            SpoolBar,
            Node {
                width: percent(0),
                height: percent(100),
                ..default()
            },
            BackgroundColor(theme::ACCENT),
        )],
    )
}

/// The instrument block: one row per instrument and the spool bar, with no panel behind them,
/// so its icons start at the edge margin. It sits in the bottom-left stack, above the frame rows,
/// and shows only while a row has something to say. `refresh` fills it.
pub(super) fn block() -> impl Bundle {
    (
        Instruments,
        Node {
            display: Display::None,
            flex_direction: FlexDirection::Column,
            ..default()
        },
        Children::spawn((SpawnIter(Gauge::ALL.into_iter().map(row)), Spawn(bar()))),
    )
}

/// The world the instruments read besides the telemetry.
#[derive(SystemParam)]
pub(super) struct Source<'w, 's> {
    telemetry: Option<Res<'w, ShipTelemetry>>,
    universe: Option<Res<'w, Universe>>,
    ships: Query<'w, 's, &'static Ship>,
    glider: Glider<'w, 's>,
    destination: Option<Res<'w, Destination>>,
    route: Option<Res<'w, RouteStatus>>,
    laser: Option<Res<'w, Laser>>,
    rig: Option<Res<'w, Rig>>,
}

/// What the instruments read while the player glides on foot.
#[derive(SystemParam)]
pub(super) struct Glider<'w, 's> {
    now: Res<'w, Where>,
    players: Query<'w, 's, (&'static Transform, &'static Gear), With<Player>>,
    anchor: Option<Res<'w, Anchor>>,
    planet: Option<Res<'w, Planet>>,
}

impl Glider<'_, '_> {
    /// Returns the height above the sea and the airspeed of the glide, while the player glides.
    fn reading(&self) -> Option<(f64, f64)> {
        if self.now.0 != Context::Gliding {
            return None;
        }
        let ((at, gear), (anchor, planet)) = self
            .players
            .iter()
            .next()
            .zip(self.anchor.as_deref().zip(self.planet.as_deref()))?;
        let height = altitude(anchor, &planet.globe, at.translation);
        Some((f64::from(height), f64::from(gear.state.airspeed)))
    }
}

impl Source<'_, '_> {
    /// Gathers what the instruments show.
    pub(super) fn flight(&self) -> Flight {
        let telemetry = self.telemetry.as_deref().copied().unwrap_or_default();
        let giant = match (telemetry.frame, self.universe.as_deref()) {
            (Frame::Surface(body), Some(universe)) => {
                universe.planet(body).record.class == PlanetClass::GasGiant
            }
            _ => false,
        };
        let name = self.destination.as_deref().and_then(|set| set.0);
        let name = name.zip(self.universe.as_deref());
        let course = name
            .zip(self.route.as_deref())
            .map(|((target, universe), route)| status_line(&target.name(universe), *route));
        Flight {
            course: course.filter(|line| !line.is_empty()),
            telemetry,
            giant,
            glide: self.glider.reading(),
            gear: self.ships.iter().next().map(|ship| ship.gear),
            headlight: self.ships.iter().next().map(|ship| ship.headlight),
            laser: self
                .laser
                .as_deref()
                .copied()
                .zip(self.rig.as_deref().copied()),
        }
    }
}

/// Writes every instrument whose text changed, hides those the context leaves out or that
/// have nothing to show, and hides the block while no row shows.
pub(super) fn refresh(
    (source, now): (Source, Res<Where>),
    mut rows: Query<(&Gauge, &mut Node), Without<Instruments>>,
    mut texts: Query<(&Reading, &mut Text, &mut TextColor), Without<Symbol>>,
    mut symbols: Query<(&Symbol, &mut Text), Without<Reading>>,
    mut blocks: Query<&mut Node, (With<Instruments>, Without<Gauge>)>,
) {
    let flight = source.flight();
    let mut any = false;
    for (gauge, mut node) in &mut rows {
        let shown = now.has(gauge.element()) && reading(*gauge, &flight).is_some();
        any |= shown;
        let display = [Display::None, Display::Flex][usize::from(shown)];
        if node.display != display {
            node.display = display;
        }
    }
    any |= now.has(Element::Spool) && matches!(flight.telemetry.warp, WarpState::Spooling(_));
    let display = [Display::None, Display::Flex][usize::from(any)];
    for mut node in &mut blocks {
        if node.display != display {
            node.display = display;
        }
    }
    for (Symbol(gauge), mut text) in &mut symbols {
        text.set_if_neq(Text(symbol(*gauge, &flight).glyph()));
    }
    for (Reading(gauge), mut text, mut color) in &mut texts {
        if let Some(shown) = reading(*gauge, &flight) {
            text.set_if_neq(Text(shown));
        }
        let warned = flight.laser.filter(|_| *gauge == Gauge::Laser);
        let next = warned.map_or(theme::TEXT, |(laser, rig)| tone(&laser, &rig));
        color.set_if_neq(TextColor(next));
    }
}

/// Fills the spool bar with the progress of the warp drive and shows its track only while the
/// drive spools.
pub(super) fn spool(
    telemetry: Option<Res<ShipTelemetry>>,
    mut bars: Query<&mut Node, (With<SpoolBar>, Without<Track>)>,
    mut tracks: Query<&mut Node, (With<Track>, Without<SpoolBar>)>,
) {
    let warp = telemetry
        .as_deref()
        .map_or(WarpState::Off, |telemetry| telemetry.warp);
    let (spooled, display) = match warp {
        WarpState::Spooling(done) => ((done * 100.0).round() as f32, Display::Flex),
        _ => (0.0, Display::None),
    };
    for mut bar in &mut bars {
        if bar.width != percent(spooled) {
            bar.width = percent(spooled);
        }
    }
    for mut track in &mut tracks {
        if track.display != display {
            track.display = display;
        }
    }
}
