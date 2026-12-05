//! The pack text of a player record: the pack the robot carries, and beside it the cache a
//! destroyed robot left, so a server keeps both without a change to the protocol.
//!
//! The cache rides under the key `cache` of the pack's own TOML table. A pack reads back with
//! that key ignored, so a game of 0.18.0 reads the pack and drops the cache, and a server only
//! stores the text.

use serde::Deserialize;

use crate::craft::fall::Cache;
use crate::craft::pack::Pack;

/// The key of the pack table that holds the cache.
const CACHE_KEY: &str = "cache";

/// What a pack text holds beside the pack: the cache, if the robot left one.
#[derive(Deserialize)]
struct Beside {
    /// The gear a destroyed robot left where it fell.
    cache: Option<Cache>,
}

/// Returns the TOML text of `pack` with `cache` under the key `cache`, or empty text when the
/// pack does not write.
pub fn pack_text(pack: &Pack, cache: Option<&Cache>) -> String {
    let Ok(mut table) = toml::Table::try_from(pack) else {
        return String::new();
    };
    if let Some(value) = cache.and_then(|cache| toml::Value::try_from(cache).ok()) {
        table.insert(CACHE_KEY.to_string(), value);
    }
    toml::to_string(&table).unwrap_or_default()
}

/// Returns the cache a pack text holds, or none when it holds none or does not read.
pub fn cache_of(text: &str) -> Option<Cache> {
    toml::from_str::<Beside>(text)
        .ok()
        .and_then(|beside| beside.cache)
}
