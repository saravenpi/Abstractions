//! Opening the world being played to the local network.

use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::ops::RangeInclusive;
use std::path::Path;
use std::time::Instant;

use abstractions_net::ids::BodyId;
use abstractions_net::io::{ServeConfig, ServerHandle, serve};
use abstractions_net::lan::{Announcer, Beacon, lan_ip};
use abstractions_net::room::{Room, RoomConfig};
use abstractions_net::store::World;
use abstractions_net::trust::short_key;
use abstractions_net::wire::{
    GAME_PORT, MAX_PLAYERS_DEFAULT, MAX_PLAYERS_LIMIT, PROTOCOL, TreeFell,
};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::Hosted;
use crate::computer::Atlas;
use crate::craft::chest::ChestWorld;
use crate::map::explored::Explored;
use crate::net::carve::logs;
use crate::net::digs::to_op;
use crate::net::join::{open, opts};
use crate::net::link::{Link, Role};
use crate::net::{NetDir, OpenToLan, Session, SessionNotice};
use crate::saves::ActiveWorld;
use crate::settings::{Persistent, Settings};
use crate::sim::Changes;
use crate::space::Clock;
use crate::world::digs::Digs;
use crate::world::trees::Felled;
use crate::world::vox::Vox;

/// The ports a host tries, in order: the game port and the ten after it.
pub const PORTS: RangeInclusive<u16> = GAME_PORT..=GAME_PORT + 10;

/// Starts a server for `world` on the first free port of [`PORTS`], keeping its certificate
/// in `dir`.
fn bind(config: &RoomConfig, world: &World, dir: &Path) -> io::Result<ServerHandle<Room>> {
    let mut last = io::Error::from(io::ErrorKind::AddrInUse);
    for port in PORTS {
        let room = Room::new(config.clone(), world.clone(), 0.0);
        let at = ServeConfig {
            bind: SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)),
            dir: dir.to_path_buf(),
        };
        match serve(at, room) {
            Ok(server) => return Ok(server),
            Err(error) if error.kind() == io::ErrorKind::AddrInUse => last = error,
            Err(error) => return Err(error),
        }
    }
    Err(last)
}

/// Returns the most players a world opened to LAN takes: the setting, from 1 to
/// [`MAX_PLAYERS_LIMIT`], or the default without settings.
fn host_cap(settings: Option<&Settings>) -> u16 {
    let asked = settings.map_or(MAX_PLAYERS_DEFAULT, |settings| settings.host_max_players);
    asked.clamp(1, MAX_PLAYERS_LIMIT)
}

/// Returns the beacon of a world served on `port` with the certificate `key`, with the host
/// as its one player.
fn beacon_of(config: RoomConfig, port: u16, key: [u8; 32]) -> Beacon {
    Beacon {
        protocol: PROTOCOL,
        version: config.version,
        name: config.name,
        players: 1,
        cap: config.cap,
        port,
        key,
    }
}

/// What opening to LAN reads and changes.
#[derive(SystemParam)]
pub struct Opening<'w, 's> {
    /// Inserts the server and the link.
    commands: Commands<'w, 's>,
    /// Where the game stands with other players.
    session: ResMut<'w, Session>,
    /// Where the network files are.
    dir: Res<'w, NetDir>,
    /// The player name.
    settings: Option<Res<'w, Persistent<Settings>>>,
    /// The world being played.
    active: Option<Res<'w, ActiveWorld>>,
    /// The universe time.
    clock: Res<'w, Clock>,
    /// The log of changes.
    changes: Option<Res<'w, Changes>>,
    /// What the player discovered.
    atlas: Option<Res<'w, Atlas>>,
    /// The ground the player uncovered.
    explored: Option<Res<'w, Explored>>,
    /// Placed chests and torches in the world.
    chests: Option<Res<'w, ChestWorld>>,
    /// Felled trees in the world.
    felled: Option<Res<'w, Felled>>,
    /// Terrain craters dug in the world.
    digs: Option<Res<'w, Digs>>,
    /// The dug voxel regions of the world.
    vox: Option<Res<'w, Vox>>,
}

impl Opening<'_, '_> {
    /// Collects felled trees and dug craters of the local world for the server snapshot.
    fn trees_and_digs(&self, body: BodyId) -> (Vec<TreeFell>, Vec<abstractions_net::wire::DigOp>) {
        let trees = self
            .felled
            .as_deref()
            .into_iter()
            .flat_map(Felled::felled_ids)
            .map(|id| TreeFell {
                body,
                id: id.text(),
            })
            .collect();
        let digs = self
            .digs
            .as_deref()
            .map(|d| d.all().iter().copied().map(to_op).collect())
            .unwrap_or_default();
        (trees, digs)
    }

    /// Returns an empty server world that holds the logs of the dug voxel regions of the local world.
    fn dug(&self) -> World {
        World {
            regions: self.vox.as_deref().map(logs).unwrap_or_default(),
            ..World::default()
        }
    }

    /// Returns the server's world of the world being played: its name, seed, universe time,
    /// log, atlas, explored ground, placed chests, felled trees, terrain digs, dug regions and the
    /// things on the ground, with no player records. Nothing without a world.
    fn world(&self) -> Option<World> {
        let save = &self.active.as_deref()?.0.save;
        let atlas = self
            .atlas
            .as_deref()
            .and_then(|a| toml::to_string(a).ok())
            .unwrap_or_default();
        let explored = self
            .explored
            .as_deref()
            .into_iter()
            .flat_map(Explored::bodies)
            .map(|(b, l)| (b, l.runs()))
            .collect();
        let (trees, digs) =
            self.trees_and_digs(save.place.map_or_else(BodyId::default, |p| p.body));
        let chests = self
            .chests
            .as_deref()
            .map(|c| c.chests.clone())
            .unwrap_or_default();
        Some(World {
            name: save.name.clone(),
            seed: save.seed,
            home: save.home,
            clock: self.clock.seconds,
            changes: self.changes.as_deref().cloned().unwrap_or_default(),
            atlas,
            explored,
            ground: save.ground.lying.clone(),
            chests,
            trees,
            digs,
            ..self.dug()
        })
    }

    /// Serves `world`, announces it, joins it as a normal player and sets
    /// [`Session::Hosting`].
    fn host(&mut self, world: World) -> io::Result<()> {
        let config = RoomConfig {
            name: world.name.clone(),
            password: None,
            cap: host_cap(self.settings.as_deref().map(Persistent::get)),
            version: env!("CARGO_PKG_VERSION").to_string(),
        };
        let mut joined = opts(&self.dir, self.settings.as_deref(), None, None)?;
        let server = bind(&config, &world, &self.dir.host())?;
        let (port, key) = (server.local_addr().port(), server.fingerprint());
        joined.expected = Some(key);
        let beacon = beacon_of(config, port, key);
        let announcer = Announcer::start(beacon.clone())
            .inspect_err(|error| warn!("cannot announce the world on the network: {error}"))
            .ok();
        let link = Link::connect(&format!("127.0.0.1:{port}"), joined, Role::Host);
        open(&mut self.commands, link);
        self.commands.insert_resource(Hosted {
            server: Some(server),
            announcer,
            beacon,
            started: Instant::now(),
        });
        *self.session = Session::Hosting {
            lan_address: format!(
                "{}:{port}",
                lan_ip().unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
            ),
            key: short_key(&key),
        };
        Ok(())
    }
}

/// Opens the single-player world being played to the local network. The world goes on as it
/// was: nothing restarts.
pub fn open_lan(
    mut opens: MessageReader<OpenToLan>,
    mut opening: Opening,
    mut notices: MessageWriter<SessionNotice>,
) {
    if opens.read().last().is_none() || *opening.session != Session::Offline {
        return;
    }
    let Some(world) = opening.world() else {
        return;
    };
    if let Err(error) = opening.host(world) {
        warn!("cannot open the world to the network: {error}");
        let line = format!("Could not open to LAN: {error}");
        notices.write(SessionNotice { line });
    }
}

#[cfg(test)]
#[path = "open_tests.rs"]
mod tests;
