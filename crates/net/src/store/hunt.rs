//! Reading and writing the binary files beside the world file: `hunt3.bin`, `ground3.bin`,
//! `chests3.bin`, `trees3.bin`, and `digs3.bin`, each in postcard, written atomically, and the dug regions
//! through [`super::ground`].

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{World, ground};

/// Name of the hunt file in the data folder.
pub const HUNT_FILE: &str = "hunt3.bin";

/// Name of the ground file in the data folder.
pub const GROUND_FILE: &str = "ground3.bin";

/// Name of the placed chests and torches file in the data folder.
pub const CHESTS_FILE: &str = "chests3.bin";

/// Name of the felled trees file in the data folder.
pub const TREES_FILE: &str = "trees3.bin";

/// Name of the terrain digs file in the data folder.
pub const DIGS_FILE: &str = "digs3.bin";

/// Returns the bytes of `dir/name`, or nothing when there is no such file.
pub(super) fn read(dir: &Path, name: &str) -> io::Result<Option<Vec<u8>>> {
    match fs::read(dir.join(name)) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Returns what `dir/name` holds, or the default when there is no such file.
pub(super) fn load<T: DeserializeOwned + Default>(dir: &Path, name: &str) -> io::Result<T> {
    let Some(bytes) = read(dir, name)? else {
        return Ok(T::default());
    };
    postcard::from_bytes(&bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

/// Writes `bytes` to `dir/name` through a temporary file flushed to disk, so a crash leaves either
/// the old file or the new one.
pub(super) fn write(dir: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    let tmp = dir.join(format!("{name}.tmp"));
    let mut file = File::create(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(&tmp, dir.join(name))?;
    File::open(dir)?.sync_all()
}

/// Writes `value` to `dir/name` in postcard, atomically.
pub(super) fn save<T: Serialize>(dir: &Path, name: &str, value: &T) -> io::Result<()> {
    write(
        dir,
        name,
        &postcard::to_stdvec(value).map_err(io::Error::other)?,
    )
}

/// Loads all binary world sidecars from `dir` into `world`, defaulting any missing file.
pub(super) fn load_sidecars(dir: &Path, world: World) -> io::Result<World> {
    Ok(World {
        hunt: load(dir, HUNT_FILE)?,
        ground: load(dir, GROUND_FILE)?,
        chests: load(dir, CHESTS_FILE)?,
        trees: load(dir, TREES_FILE)?,
        digs: load(dir, DIGS_FILE)?,
        regions: ground::load(dir)?,
        ..world
    })
}

/// Saves all binary world sidecars from `world` into `dir` atomically.
pub(super) fn save_sidecars(dir: &Path, world: &World) -> io::Result<()> {
    save(dir, HUNT_FILE, &world.hunt)?;
    save(dir, GROUND_FILE, &world.ground)?;
    save(dir, CHESTS_FILE, &world.chests)?;
    save(dir, TREES_FILE, &world.trees)?;
    save(dir, DIGS_FILE, &world.digs)?;
    ground::save(dir, &world.regions)
}
