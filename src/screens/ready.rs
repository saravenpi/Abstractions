//! The one test of whether the loaded world may show, [`ready_to_show`], and the log of each of
//! its parts as it comes true, timed from the start of the load.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::{Screen, WarmUp};
use crate::net::GuestReady;
use crate::render::{Compiling, FRESH_FRAMES, Warmed};
use crate::world::{Calm, WorldReady};

/// The parts of the test, in the order a load meets them: the name the log gives each, and the
/// words the loading cover shows while it is waited for.
pub const PARTS: [(&str, &str); 5] = [
    ("session", "Joining the session"),
    ("world", "Building the world"),
    ("ground", "Settling the ground"),
    ("meshes", "Sending the ground to the screen"),
    ("light", "Preparing light"),
];

/// Which parts of the test hold, in the order of [`PARTS`].
pub type Parts = [bool; PARTS.len()];

/// What the test reads. A part whose resource is missing, as in a test of one area, holds.
#[derive(SystemParam)]
pub struct Readiness<'w> {
    /// The world is generated around the spawn point.
    world: Option<Res<'w, WorldReady>>,
    /// The streaming has caught up: every chunk near the player is at its full detail and
    /// meshed, its props with it.
    calm: Option<Res<'w, Calm>>,
    /// The warm-up has drawn every material with both sets of camera passes.
    warmed: Option<Res<'w, Warmed>>,
    /// Pipelines the renderer still builds.
    compiling: Option<Res<'w, Compiling>>,
    /// What a guest of a server still waits for. Only a game that joined one holds it.
    guest: Option<Res<'w, GuestReady>>,
    /// Real time, which the wait of a guest runs out by.
    clock: Option<Res<'w, Time<Real>>>,
}

impl Readiness<'_> {
    /// Returns true once a guest has the dug ground and the other players, or waited long
    /// enough for them. A host or a game alone has nothing to wait for.
    fn session(&self) -> bool {
        let now = self
            .clock
            .as_ref()
            .map_or(f32::INFINITY, |c| c.elapsed_secs());
        self.guest.as_ref().is_none_or(|guest| guest.ready(now))
    }

    /// Returns true once the world is generated and the streaming around it has caught up.
    fn ground(&self) -> bool {
        self.world.as_ref().is_none_or(|world| world.0) && self.calm.as_ref().is_none_or(|c| c.0)
    }

    /// Returns which parts hold now, after `settled` frames of settled ground: the meshes of the
    /// ground count as sent once each had the frames the upload cap may hold it back for.
    pub fn parts(&self, settled: u32) -> Parts {
        let light = self.warmed.as_ref().is_none_or(|warmed| warmed.done)
            && self.compiling.as_ref().is_none_or(|c| c.count() == 0);
        [
            self.session(),
            self.world.as_ref().is_none_or(|world| world.0),
            self.ground(),
            settled >= u32::from(FRESH_FRAMES),
            light,
        ]
    }
}

/// Returns true when the world may show: every part holds.
pub fn ready_to_show(parts: Parts) -> bool {
    parts.iter().all(|&part| part)
}

/// Returns the words of the first part still waited for, or nothing once the world may show.
pub fn waiting_for(parts: Parts) -> Option<&'static str> {
    let first = parts.iter().position(|&part| !part)?;
    Some(PARTS[first].1)
}

/// The clock of a load, the frames of settled ground, and the parts already logged.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Load {
    /// Real seconds since the start of the app at which the load began.
    start: f32,
    /// Frames in a row the ground has been settled.
    pub settled: u32,
    /// Parts already logged as holding.
    logged: Parts,
}

/// Starts the clock of a new load.
fn begin(time: Res<Time<Real>>, mut load: ResMut<Load>) {
    *load = Load {
        start: time.elapsed_secs(),
        ..default()
    };
}

/// Counts the frames of settled ground and logs each part the first time it holds after every
/// part before it, with the seconds since the load began.
pub(super) fn note(time: Res<Time<Real>>, readiness: Readiness, mut load: ResMut<Load>) {
    load.settled = if readiness.ground() {
        load.settled + 1
    } else {
        0
    };
    let since = time.elapsed_secs() - load.start;
    let parts = readiness.parts(load.settled);
    let held = parts.iter().take_while(|&&part| part).count();
    for (logged, part) in load.logged.iter_mut().zip(PARTS).take(held) {
        if !*logged {
            *logged = true;
            info!("load: {} ready after {since:.2} s", part.0);
        }
    }
}

/// Registers the clock of the load and the log of its parts, from the loading screen to the
/// end of the cover.
pub(super) fn plugin(app: &mut App) {
    let loading = in_state(Screen::Loading).or_else(in_state(WarmUp::Hidden));
    app.init_resource::<Load>()
        .add_systems(OnEnter(Screen::Loading), begin)
        .add_systems(Update, note.run_if(loading));
}
