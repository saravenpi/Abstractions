//! Abstractions game binary.

use bevy::prelude::*;

/// Least stack of every worker thread, in bytes: the 8 MiB of the main thread, as a debug build
/// of the settings screen needs more than the 2 MiB a thread gets by default.
const STACK: &str = "8388608";

/// Starts the game. It sets the least stack of the threads Bevy spawns before any is spawned,
/// while the game still runs on one thread, so writing the environment races with nothing.
fn main() -> AppExit {
    if std::env::var_os("RUST_MIN_STACK").is_none() {
        unsafe { std::env::set_var("RUST_MIN_STACK", STACK) };
    }
    App::new().add_plugins(abstractions::AppPlugin).run()
}
