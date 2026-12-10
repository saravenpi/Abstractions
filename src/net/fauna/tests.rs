//! Shared harness of the client fauna synchronization tests: a headless app on the home planet,
//! a scripted link, and the datagrams and creatures the tests send.

use std::sync::{Arc, Mutex};

use abstractions_net::ids::BodyId;
use abstractions_net::io::ClientEvent;
use abstractions_net::log::PlayerId;
use abstractions_net::wire::{
    self, Body, FaunaPose, Frame, Head, Kind, Record, RobotBody, encode_fauna, push,
};
use bevy::asset::AssetPlugin;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use crate::avatar::Looks;
use crate::fauna::motion::Motion;
use crate::fauna::senses::Wits;
use crate::fauna::{Beast, Fade, Lead, Mood, Spot, Temper};
use crate::menus::Menu;
use crate::net::join::open;
use crate::net::link::{Link, Role, Script, Source, Wire};
use crate::net::{NetDir, driver, plugin};
use crate::render::DayClock;
use crate::saves::{SaveDir, plugin as saves_plugin};
use crate::screens::Screen;
use crate::sim::plugin as sim_plugin;
use crate::space::{Anchor, Clock, Frame as SpaceFrame, Location, Travel};
use crate::universe::Universe;
use crate::view::Heading;
use crate::world::dither::Way;

/// Seed and local player identity used across fauna sync harness tests.
const SEED: u64 = 9;
/// Local player identifier granted by the scripted server.
pub(super) const YOU: PlayerId = PlayerId(3);

/// Returns the home planet id and a point on its radius.
pub(super) fn ground() -> (BodyId, DVec3) {
    let u = Universe::new(SEED);
    let home = u.home();
    let r = u.planet(home).radius;
    (home, DVec3::new(0.2, 0.9, 0.3).normalize() * r)
}

/// Inserts the mesh and material looks that the drawn creatures use.
fn insert_looks(app: &mut App) {
    let world = app.world_mut();
    let looks = world.resource_scope(|world, mut m: Mut<Assets<Mesh>>| {
        Looks::new(
            &mut m,
            &mut world.resource_mut::<Assets<StandardMaterial>>(),
        )
    });
    world.insert_resource(looks);
}

/// Builds a headless app with networking registered and positioned on the home planet.
pub(super) fn fauna_app(tag: &str) -> App {
    let dir = std::env::temp_dir().join(format!("abstractions-fauna-{tag}-{}", std::process::id()));
    let (home, spot) = ground();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_state::<Screen>()
        .init_state::<Menu>()
        .insert_resource(SaveDir(dir.join("worlds")))
        .insert_resource(NetDir(dir.join("config")))
        .init_resource::<DayClock>()
        .init_resource::<Heading>()
        .init_resource::<Clock>()
        .insert_resource(Universe::new(SEED))
        .insert_resource(Anchor {
            frame: SpaceFrame::Surface(home),
            origin: spot,
            rotation: DQuat::from_rotation_arc(spot.normalize(), DVec3::Y),
            flat: false,
        })
        .insert_resource(Location {
            body: home,
            travel: Travel::OnFoot,
        })
        .add_plugins((plugin, driver::plugin, saves_plugin, sim_plugin));
    insert_looks(&mut app);
    app.update();
    app
}

/// Installs a scripted [`Link`] welcomed as [`YOU`] and returns its shared queue.
pub(super) fn linked(app: &mut App) -> Script {
    let script: Script = Arc::new(Mutex::new(Wire::default()));
    let mut link = Link::over(
        Source::Script(script.clone()),
        Role::Join {
            address: "friends.example:24650".to_string(),
            expected: None,
        },
    );
    link.you = Some(YOU);
    open(&mut app.world_mut().commands(), link);
    app.world_mut().flush();
    script
}

/// Builds a datagram batch carrying one `Kind::Robot` record so a peer appears on `body`.
pub(super) fn peer_robot(player: PlayerId, frame: wire::Frame, pos: DVec3) -> Vec<u8> {
    let mut body = Vec::new();
    RobotBody {
        position: pos,
        mode: 1,
        ..RobotBody::default()
    }
    .encode(&frame, &mut body);
    let head = Head {
        player,
        kind: Kind::Robot,
        frame,
        time: 1.0,
        flags: 0,
    };
    let mut out = Vec::new();
    push(&mut out, &Record { head, body: &body });
    out
}

/// Builds a datagram batch carrying one `Kind::Fauna` pose for `(herd, slot)` from `sender`.
fn fauna_datagram(
    sender: PlayerId,
    body: BodyId,
    time: f64,
    (herd, slot): (u64, u8),
    pos: DVec3,
) -> Vec<u8> {
    let pose = FaunaPose {
        herd,
        slot,
        species: 2,
        pos,
        vel: Vec3::new(1.5, 0.0, -0.5),
        heading: Vec3::X,
        stance: 3,
        excite: 0.7,
    };
    let mut encoded = Vec::new();
    encode_fauna(pos, &[pose], &mut encoded);
    let head = Head {
        player: sender,
        kind: Kind::Fauna,
        frame: Frame::Surface(body),
        time,
        flags: 0,
    };
    let mut datagram = Vec::new();
    push(
        &mut datagram,
        &Record {
            head,
            body: &encoded,
        },
    );
    datagram
}

/// Queues a fauna datagram from `sender` at `time`, carrying the creature `key` at `pos`.
pub(super) fn push_fauna(
    script: &Script,
    (sender, time): (PlayerId, f64),
    body: BodyId,
    key: (u64, u8),
    pos: DVec3,
) {
    let datagram = fauna_datagram(sender, body, time, key, pos);
    script
        .lock()
        .unwrap()
        .events
        .push_back(ClientEvent::Datagram(datagram));
}

/// Spawns `count` living drawn beasts on `planet` in `app`.
pub(super) fn spawn_beasts(app: &mut App, planet: BodyId, pos: DVec3, count: usize) {
    let radius = app.world().resource::<Universe>().planet(planet).radius;
    let spot = Spot::at(pos.normalize(), radius);
    let sp = {
        let u = app.world().resource::<Universe>();
        crate::life::of(&u.planet(planet), &u.system(planet.star).star).unwrap()
    };
    let species = &sp.species[0];
    for slot in 0..count {
        let motion = Motion::new(
            &species.body,
            Vec3::new(slot as f32, 0.0, 0.0),
            Vec3::NEG_Z,
            slot as u64,
        );
        app.world_mut().spawn(Beast {
            lead: Lead::Herd {
                id: 900,
                slot: slot as u8,
            },
            index: 0,
            spot,
            motion,
            parts: Vec::new(),
            mood: Mood::default(),
            temper: Temper::of(species),
            wits: Wits::of(species),
            fade: Fade::new(Way::In, 0.0),
            cave: None,
        });
    }
}
