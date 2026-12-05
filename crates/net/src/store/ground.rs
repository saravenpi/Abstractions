//! The dug ground of a world in bytes: postcard compressed with zstd. The server keeps the logs of the
//! dug regions this way in `regions4.bin` beside the world file, the game its dug ground file, and the
//! batches of [`crate::wire::ServerMsg::Regions`] travel this way.

use std::io;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::hunt::{read, write};
use crate::wire::RegionLog;

/// Name of the file of the dug regions in the data folder.
pub const REGIONS_FILE: &str = "regions4.bin";

/// Compression level of zstd: its default, quick and close to its best on logs of whole numbers.
const LEVEL: i32 = 3;

/// Most bytes the file of the dug regions may hold once decompressed: far above a full world.
pub(super) const FILE_RAW: usize = 64 << 20;

/// Returns `value` in postcard, compressed with zstd.
pub fn pack<T: Serialize + ?Sized>(value: &T) -> io::Result<Vec<u8>> {
    let raw = postcard::to_stdvec(value).map_err(io::Error::other)?;
    zstd::bulk::compress(&raw, LEVEL)
}

/// Returns the value `bytes` hold, as [`pack`] wrote it. Bytes that are damaged, or that say they hold
/// more than `cap` bytes once decompressed, are refused before anything is decompressed.
pub fn unpack<T: DeserializeOwned>(bytes: &[u8], cap: usize) -> io::Result<T> {
    let said = zstd::zstd_safe::get_frame_content_size(bytes)
        .ok()
        .flatten();
    let size = said.and_then(|size| usize::try_from(size).ok());
    let Some(size) = size.filter(|size| *size <= cap) else {
        return Err(io::ErrorKind::InvalidData.into());
    };
    let raw = zstd::bulk::decompress(bytes, size)?;
    postcard::from_bytes(&raw).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

/// Returns the logs of the dug regions kept in `dir`, none when there is no such file.
pub(super) fn load(dir: &Path) -> io::Result<Vec<RegionLog>> {
    match read(dir, REGIONS_FILE)? {
        Some(bytes) => unpack(&bytes, FILE_RAW),
        None => Ok(Vec::new()),
    }
}

/// Writes the logs of the dug regions to `dir` atomically.
pub(super) fn save(dir: &Path, regions: &[RegionLog]) -> io::Result<()> {
    write(dir, REGIONS_FILE, &pack(regions)?)
}
