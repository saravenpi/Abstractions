//! Headless playtest of the real game: a new game toured stage by stage, one screenshot per stage, with
//! main-thread frame times and the streaming meter logged as `SMOKE` lines.
//!
//! Run: `SMOKE_SEED=1 SMOKE_DIR=<dir> cargo run --features dev --example probe`.
//!
//! Environment:
//! - `SMOKE_DIR`: the screenshot folder.
//! - `SMOKE_SEED`: the world seed, default 7.
//! - `PROBE_STAGES`: comma list of stage groups, default all. Groups: `water` (the lens tour),
//!   `grass` (turf and trees), `ground` (one patch of grass from the horizon and from 2 m to 30 km), `fauna` (animals), `tour` (base, flight, orbit, warp) and `zoo`.
//!   `ui` (the menus, the map at each level, the guide, the pack and the pause menu) and `play` (the game
//!   being played: the map of explored ground, stones picked and a tool made, a herd stalked, a fight, a
//!   kill carved, the robot hurt and mended, the pack and the guide after the hunt; see the `play` module).
//!   `mapzoom` opens the map of the home planet on the explored ground and shoots it from the closest zoom
//!   out to the first zoom with tiles, then two pans at the closest zoom, early and baked (see the
//!   `playzoom` module).
//!   `craft` shoots the pack and the workshop on a staged pack: empty, stones and a hide, each category,
//!   a recipe chosen and made (see the `workshop` module).
//!   `door` aims at the open door of the habitat from the hall and from the porch (see the `base` module).
//!   `journey` opens the journey screen: the quests on the current step, a later step, the
//!   achievements grouped by branch and scrolled far down, then back on the current step (see the
//!   `journey` module).
//!   `far-bodies` (planets and moons seen from afar, see the `farbody` module) runs only when named.
//!   `sun` (the star up close, naked eye and through a solar filter, see the `sunclose` module) too.
//!   `belts` (the main belt: the nearest rock, the belt along it, the star from it, see the `belts`
//!   module) and `comets` (the first comet near and far, sunward and away from the star, see the
//!   `comets` module) run only when named.
//!   `stars` shoots the star field in space and in orbit (see the `stars` module). `feel` shoots swings at
//!   a small and a large animal in third and first person, a rock struck with H and the wingsuit opened
//!   with a tool drawn (see the `playfeel` module; run it on `SMOKE_SEED=57`). `throw` draws a javelin
//!   at three pitches in third and first person, throws it into soft ground and at a rock (see the
//!   `playthrow` module; run it on `SMOKE_SEED=57`). `feel` also swings at the ground and holds a
//!   tool at the wall of the base, raised out of it and swung into it (see the `playwall` module).
//!   `moves` forces the new moves of the animals on the herd whose body makes the most of them (see
//!   the `playmoves` module).
//!   `dig`, run only when named, carves a shaft and a tunnel under a roof beside the robot, digs the floor of the shaft with
//!   the pick, and shoots the seam with the height field from 5 m (see the `playdig` module).
//!   `cave`, run only when named, walks the nearest cave: its mouth from outside, its tunnel, its chamber, a
//!   crystal node from two sides, an ore node, a pick blow at the cave wall and the cave at night (see the
//!   `playcave` module; `PROBE_CAVE=<n>` walks the cave after the `n` nearest).
//!   The title, loading, boot and wake stages always run. The boot stage ends once the boot screen has
//!   covered the world and lifted with the world ready, so `03-wake` shows the world, never the cover.
//!   A stage another group or `SMOKE_ONLY` leaves out still logs a `SMOKE stage` line of 1 frame.
//! - `glide` opens the wingsuit from the top of a jump on flat ground, off a cliff at a run, out of a long fall
//!   and from a jump off the parked ship, three shots each, with `PROBE glide` lines (see the `opening` module), and
//!   off the cliff with a tool drawn, slung before the wings spread (`open-cliff-armed`).
//! - `guns` holds every gun kind in third person at the base, at the hip then at the aim, shots
//!   `g01-<n>-<kind>-hip` and `g01-<n>-<kind>-aim` (see the `armed` module), then the pistol and the
//!   rifle through a reload, shots `g03-<n>-<kind>-<percent>` (see the `reload` module).
//! - `chest` places a chest under the robot and opens the chest screen on a staged pack: empty, a few stacks,
//!   full, a slot chosen (see the `chest` module).
//! - `basenight` moves the clock to deep night and shoots the base from 30 m, from the pad and from the porch
//!   (see the `basenight` module). Run it with `SMOKE_SEED=57`.
//! - `roll` dodges forward, to the side and ahead with no key at the wake point, a shot a frame from the press of
//!   the dodge key (see the `roll` module).
//! - `gait` walks, sprints and walks crouched across the view from the robot's left, then stops, a shot
//!   every other frame through one stride of each (see the `gait` module).
//! - `entry` (a fall from a low orbit into the air, from a chase camera and from the seat) and `exit`
//!   (the climb from the pad to orbit under the autopilot) shoot the heat of an entry and leaving the air;
//!   `cloud` climbs through an overcast cloud base, a shot every 0.2 s from the chase camera and the seat,
//!   and again at night with the headlight on.
//! - `cruise` drops the ship at the arrival shell over the far side of the home planet, presses Fly home as
//!   the map does and shoots the orbital cruise, the glide into the air and its end near the base, with the
//!   HUD shown (see the `cruise` module). Run it with `SMOKE_SEED=57`.
//! - `dust` hovers the ship 5, 15 and 40 m over sand, over grass and over the sea near the base,
//!   passes over the sea at 300 m/s 80 m up (no spray) and at 60 m/s 3 m up (spray) in the chase
//!   view, and takes off from grass, to see the dust and the spray of its jets (see the `dust`
//!   module). Run it with `SMOKE_SEED=57`. It is left out of a run of all groups.
//!   `cloud` climbs through an overcast cloud base, a shot every 0.2 s from the chase camera and the seat.
//! - `skyfly` holds the ship 3 km, 15 km and 400 km up under a broken cover with the cloud shadows on, a shot
//!   every second of the game over ten seconds (see the `skyfly` module).
//! - `stones` finds the nearest rock of every kind around the wake point and shoots each from 2.5 m and 8 m,
//!   then the steepest slope and the highest top near the base (see the `stones` module). Run it with
//!   `SMOKE_SEED=57` and `SMOKE_SEED=7`. It is left out of a run of all groups.
//! - `climb` climbs the ship from 20 m to 3 km at 100 m/s, a shot every 50 m with the camera passes in the log
//!   (see the `climb` module). It is left out of a run of all groups. `PROBE_STAGES=climb` runs its three
//!   stages, `climb`, `dive` and `descent`, each seating the robot in the ship by itself; add
//!   `SMOKE_ONLY=dive` (or `climb`, `descent`, or a comma list of them) to keep some. The `board` stage is in
//!   the `tour` group and never runs under `PROBE_STAGES=climb`.
//! - `dive`, in the `climb` group, dives the ship from 3 km to 20 m at 300 m/s, a shot every 300 m.
//! - `descent`, in the `climb` group, falls the ship from two radii to 2 m over the ground, a pair of
//!   consecutive frames every 10 frames (see the `planet` module).
//! - `PROBE_WATCH`: when set, a `WATCH` line a frame with its time, the meshes added, the pipelines and the
//!   morph jumps of the terrain (see the `planet` module).
//! - `PROBE_STAGES=death` runs the `play-death` stage (see the `playdeath` module): the robot critical, its fall, the
//!   respawn and a repair at the base, shots `g60` to `g66`. It is left out of a run of all groups.
//! - `SMOKE_ONLY` and `SMOKE_SKIP`: comma lists of stage names to keep or to leave out.
//! - `SMOKE_TARGET` and `SMOKE_FLASH`: see the `warp` and `boot` stages.
//! - `PROBE_JOIN=<address>`: join that server instead of starting a world, with `PROBE_NAME` as the player name
//!   and `PROBE_PASSWORD`. The `mp` stages then meet the other players (see the `mp` module).
//! - `PROBE_UI_SIZE`: `small` or `large` sets the interface size of the run (the Interface size setting),
//!   to shoot `wake` and `menus` at each step.
//! - `PROBE_SOFT`: when set, a system whose parameters fail validation is logged and skipped instead of
//!   stopping the game, so one run lists every such system.
//!
//! The probe updates continuously, focused or not, keeps its window above the others and brings it to the
//! front over its first 90 frames: macOS stops presenting the frames of a covered window, and the
//! screenshots then show an old frame.
//!
//! `PROBE_STAGES=postcards` takes the clean pictures for the website and the title screen, stages `p01-home`
//! to `p22-river` (see the `postcards` module). It is left out of a run of all groups. Without `SMOKE_SEED` it
//! plays seed 57. `PROBE_SIZE=1920x1080` sets the window size and `POSTCARD_SETTLE` the frames a card waits.
//!
//! `PROBE_STAGES=long` runs the `long-play` stage (see the `long` module): the universe clock days to ten years
//! ahead and a fast flight from 50 m to 30 km, with `PROBE long` lines on the clock, the anchor, the camera
//! planes, the fog, the exposure and the visibility ranges. `PROBE_SAVE=<dir>` starts the run from the most
//! recently played world file in that folder (or in its `worlds` folder), copied to `SMOKE_DIR/probe-save`,
//! with a `settings.toml` beside it applied to the run (see the `saved` module).
//!
//! `PROBE_STAGES=perf` runs the `perf` stages (see the `perf` module): still at the base, walking, boarding,
//! a low fast flight and a hover in orbit, with a `PROBE perf` line every 30 frames and the render pass costs of
//! Bevy's render diagnostics. It is left out of a run of all groups.
//!
//! `PROBE_STAGES=reflect` runs the `reflect` stage (see the `mirror` module): the robot at a lake shore near the
//! base and the ship hovering low over the water, from behind the robot, from just above the water and looking
//! down in first person, each with the water reflections on and off, with a `PROBE reflect` line per shot. Run it
//! with `SMOKE_SEED=57`. It is left out of a run of all groups.
//!
//! `PROBE_STAGES=models` opens the model studio (see the `models` module): the robot and the companion alone,
//! and the sealed helmet up close, bare and in head armour (`MODELS_ONLY=helmet`).
//!
//! `PROBE_STAGES=zoo` does not tour the game. It shows every animal of the seed's home planet walking in a
//! line on flat ground (see the `zoo` module); with `SMOKE_DIR` set it saves a shot of each gait and exits,
//! and `ZOO_FIND=<count>` prints the life of the home planet of seeds 0 to `count` instead.

use std::time::{Duration, Instant};

use abstractions::computer::{Engage, Target};
use abstractions::home::Base;
use abstractions::net::JoinServer;
use abstractions::player::{Motion, Player, place};
use abstractions::saves::{SaveDir, Starter, new_entry};
use abstractions::screens::{Screen, WarmUp};
use abstractions::settings::{Persistent, Settings};
use abstractions::ship::{Autopilot, Phase, Ship, ShipTelemetry};
use abstractions::space::{Anchor, Frame, Location, Travel};
use abstractions::universe::{BodyId, Universe};
use abstractions::view::{Cut, Heading, ViewMode, ViewPrefs};
use abstractions::world::globe::Face;
use abstractions::world::{METER_STEPS, Meter, Planet, Terrain};
use bevy::ecs::system::RunSystemOnce;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::time::TimeUpdateStrategy;
use bevy::window::PrimaryWindow;

mod air;
mod armed;
mod base;
mod basenight;
mod beltfind;
mod belts;
mod boot;
mod burn;
mod cabin;
mod camera;
mod cards_air;
mod cards_foot;
mod cards_land;
mod cards_life;
mod chest;
mod climb;
mod cloud;
mod coarse;
mod comets;
mod cruise;
mod dust;
mod entry;
mod farbody;
mod farshots;
mod feel;
mod foot;
mod fx;
mod gait;
mod grass;
mod ground;
mod herd;
mod hull;
mod isolate;
mod journey;
mod launch;
mod long;
mod longlog;
mod look;
mod meter;
mod mirror;
mod models;
mod mp;
mod mpact;
mod mpshare;
mod mpspot;
mod opening;
mod orbital;
mod packshots;
mod perf;
mod perfcount;
mod planet;
mod play;
mod playbook;
mod playboss;
mod playcarve;
mod playcave;
mod playdeath;
mod playdig;
mod playfar;
mod playfeel;
mod playfight;
mod playframe;
mod playherd;
mod playloot;
mod playmap;
mod playmoves;
mod playthrow;
mod playwall;
mod playzoom;
mod poses;
mod postcards;
mod reload;
mod roll;
mod saved;
mod screens;
mod seen;
mod shots;
mod skyfly;
mod stages;
mod stars;
mod stones;
mod stops;
mod sunclose;
mod tour;
mod trees;
mod util;
mod watch;
mod water;
mod wing;
mod workshop;
mod zoo;

use air::*;
use armed::*;
use base::*;
use basenight::*;
use belts::{belt_along, belt_rock, belt_star};
use boot::*;
use burn::*;
use cabin::*;
use camera::*;
use cards_air::*;
use cards_foot::*;
use cards_land::*;
use cards_life::*;
use chest::*;
use climb::*;
use cloud::*;
use coarse::*;
use comets::{comet_far_anti, comet_far_sun, comet_near_anti, comet_near_sun};
use cruise::*;
use dust::*;
use entry::*;
use farbody::*;
use farshots::*;
use feel::*;
use foot::*;
use fx::*;
use gait::*;
use grass::*;
use ground::*;
use herd::*;
use hull::*;
use isolate::*;
use journey::*;
use launch::*;
use long::*;
use longlog::*;
use look::*;
use meter::*;
use mirror::*;
use mp::*;
use mpact::*;
use mpshare::*;
use mpspot::*;
use opening::*;
use orbital::*;
use packshots::*;
use perf::*;
use planet::*;
use play::*;
use playbook::*;
use playboss::*;
use playcarve::*;
use playcave::*;
use playdeath::*;
use playdig::*;
use playfar::*;
use playfeel::*;
use playfight::*;
use playframe::*;
use playherd::*;
use playloot::*;
use playmap::*;
use playmoves::*;
use playthrow::*;
use playwall::*;
use playzoom::*;
use postcards::*;
use reload::*;
use roll::*;
use saved::*;
use screens::*;
use seen::*;
use shots::*;
use skyfly::*;
use stages::STAGES;
use stars::*;
use stones::*;
use stops::*;
use sunclose::*;
use tour::*;
use trees::*;
use util::*;
use watch::*;
use water::*;
use wing::*;
use workshop::*;

/// Runs the zoo when `PROBE_STAGES` names it, else the tour of the game.
fn main() -> AppExit {
    let list = std::env::var("PROBE_STAGES").unwrap_or_default();
    if list.split(',').any(|g| g == "models") {
        return models::run();
    }
    if list.split(',').any(|g| g == "zoo") {
        return zoo::run();
    }
    if list.split(',').any(|g| g == "poses") {
        return poses::run();
    }
    let mut app = App::new();
    if std::env::var("PROBE_SOFT").is_ok() {
        app.set_error_handler(bevy::ecs::error::error);
    }
    app.add_plugins(abstractions::AppPlugin);
    if list.split(',').any(|g| g == "perf") {
        app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin);
    }
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        WALK,
    )));
    app.init_resource::<Tour>();
    app.insert_resource(FrameStart(Instant::now(), [0.0; 3]));
    app.add_systems(First, |mut start: ResMut<FrameStart>| {
        start.0 = Instant::now()
    });
    app.add_systems(PreUpdate, mark::<0>);
    app.add_systems(Update, (mark::<1>, run));
    app.add_systems(PostUpdate, mark::<2>);
    app.init_resource::<Lower>();
    app.init_resource::<Eye>();
    app.add_systems(
        PostUpdate,
        hold.after(bevy::transform::TransformSystems::Propagate)
            .after(lower),
    );
    app.add_systems(
        PostUpdate,
        lower.after(bevy::transform::TransformSystems::Propagate),
    );
    app.init_resource::<Tripod>();
    app.insert_resource(bevy::winit::WinitSettings::continuous());
    app.add_systems(Startup, size_window);
    app.add_systems(Update, raise);
    app.add_systems(
        PostUpdate,
        tripod
            .after(bevy::transform::TransformSystems::Propagate)
            .after(hold),
    );
    app.init_resource::<Tris>();
    app.init_resource::<RangeTally>();
    app.add_systems(Last, (measure, count_tris, probe, tally));
    watch_plugin(&mut app);
    app.run()
}
