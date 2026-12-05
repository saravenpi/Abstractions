//! Tests of the cache in the player record: it rides the pack text to the server and back, and
//! a game of 0.18.0 that reads the same text still finds its pack.

use abstractions_net::log::Changes;

use super::rig::welcome;
use crate::craft::fall::Cache;
use crate::craft::gun::{Gun, GunKind};
use crate::craft::matter::Mineral;
use crate::craft::pack::Pack;
use crate::net::join::carried::{cache_of, pack_text};
use crate::net::join::world::{record_of, world_of};
use crate::saves::WorldSave;
use crate::universe::BodyId;

/// Returns a pack that carries a rifle, made the starter kit.
fn armed() -> Pack {
    let mut pack = Pack::default();
    pack.guns
        .push(Gun::new(1, GunKind::MineralRifle, Mineral::Ironstone));
    pack.next = 2;
    pack.kitted = true;
    pack
}

/// Returns a save whose robot was destroyed and woke with a rifle: the cache holds a second one.
fn fallen() -> WorldSave {
    let cache = Cache {
        body: BodyId::default(),
        at: [120.5, -3.25, 6400.0],
        pack: armed(),
    };
    WorldSave {
        pack: armed(),
        cache: Some(cache),
        ..WorldSave::default()
    }
}

/// A guest who dies and leaves finds the cache again when the server welcomes them back.
#[test]
fn the_cache_survives_the_trip() {
    let save = fallen();
    let record = record_of(&save);
    let back = world_of(&welcome(8, Changes::default(), Some(record)), "Space");
    assert_eq!(back.save.cache, save.cache);
    assert_eq!(back.save.pack, save.pack);
}

/// A game of 0.18.0 reads the pack text as a pack and ignores the cache beside it.
#[test]
fn an_older_game_reads_the_pack_beside_the_cache() {
    let save = fallen();
    let text = record_of(&save).pack;
    assert_eq!(toml::from_str::<Pack>(&text).ok(), Some(save.pack));
}

/// A pack text without a cache, as 0.18.0 writes it, or one that does not read, holds no cache,
/// and a pack with no cache writes none and reads back whole.
#[test]
fn a_pack_without_a_cache_has_none() {
    let pack = armed();
    assert_eq!(cache_of(&toml::to_string(&pack).unwrap()), None);
    assert_eq!(cache_of(&pack_text(&pack, None)), None);
    assert_eq!(cache_of(""), None);
    assert_eq!(cache_of("cache = 3"), None);
    assert_eq!(
        toml::from_str::<Pack>(&pack_text(&pack, None)).ok(),
        Some(pack)
    );
}

/// Returns a heavy pack: a stack of every mineral, nine rifles and a book of 60 recipes learnt
/// and made, more than the 37 recipes of the game.
fn heavy() -> Pack {
    let mut pack = armed();
    for mineral in Mineral::ALL {
        pack.add_stack(
            crate::craft::matter::Stuff::Mineral(mineral),
            mineral.material(),
            40,
        );
    }
    for id in 2..10 {
        pack.guns
            .push(Gun::new(id, GunKind::MineralRifle, Mineral::Ironstone));
    }
    for n in 0..60 {
        let recipe = format!("recipe-{n:04}");
        pack.book.learnt.insert(recipe.clone());
        pack.book.made.insert(recipe);
    }
    pack
}

/// A heavy pack with a heavy cache still fits one message a client may send, so the server
/// never drops a guest for the record they send on leaving.
#[test]
fn a_heavy_pack_and_cache_fit_one_client_message() {
    let save = WorldSave {
        pack: heavy(),
        cache: Some(Cache {
            body: BodyId::default(),
            at: [120.5, -3.25, 6400.0],
            pack: heavy(),
        }),
        ..WorldSave::default()
    };
    let message = abstractions_net::wire::ClientMsg::Record(record_of(&save));
    let bytes = abstractions_net::wire::encode(&message).map_or(usize::MAX, |bytes| bytes.len());
    println!("record of a heavy pack and cache: {bytes} bytes");
    assert!(
        bytes < abstractions_net::wire::CLIENT_MESSAGE_MAX / 2,
        "{bytes} bytes"
    );
}
