//! The log file: the log of each run goes to stdout and to `logs/abstractions-<date>.log` in the
//! data folder of the game, beside the worlds, where a Mac app bundle, which loses stdout, keeps
//! it. The last [`KEEP`] files are kept. `ABSTRACTIONS_LOG_DIR` moves the folder.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::log::BoxedLayer;
use bevy::log::tracing_subscriber::fmt;
use bevy::prelude::*;

use super::tune::KEEP;

/// The file the log of this run goes to.
#[derive(Resource, Debug, Clone)]
pub struct LogFile(pub PathBuf);

/// Returns the folder of the log files.
pub fn folder() -> PathBuf {
    if let Some(dir) = std::env::var_os("ABSTRACTIONS_LOG_DIR") {
        return PathBuf::from(dir);
    }
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("abstractions").join("logs")
}

/// Returns the year, month and day of `days` days after 1970-01-01, by the civil calendar.
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// Returns the name of the log file of a run started `secs` seconds after 1970, in UTC:
/// `abstractions-2026-12-05-153012.log`, so the names sort by time.
pub fn name(secs: u64) -> String {
    let (year, month, day) = civil((secs / 86_400) as i64);
    let time = secs % 86_400;
    let (hour, minute, second) = (time / 3600, time / 60 % 60, time % 60);
    format!("abstractions-{year:04}-{month:02}-{day:02}-{hour:02}{minute:02}{second:02}.log")
}

/// Deletes the oldest log files in `dir` until `keep` are left.
pub fn rotate(dir: &Path, keep: usize) -> io::Result<()> {
    let mut logs: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("");
            name.starts_with("abstractions-") && name.ends_with(".log")
        })
        .collect();
    logs.sort();
    let extra = logs.len().saturating_sub(keep);
    logs.iter().take(extra).try_for_each(fs::remove_file)
}

/// Opens the log file of a run started at `secs` in `dir`, keeping [`KEEP`] files with it.
pub fn open(dir: &Path, secs: u64) -> io::Result<(PathBuf, File)> {
    fs::create_dir_all(dir)?;
    rotate(dir, KEEP.saturating_sub(1))?;
    let path = dir.join(name(secs));
    let file = File::create(&path)?;
    Ok((path, file))
}

/// The layer that writes the log to the file of this run, without colours. With no file, as on
/// a read-only disk, the log goes to stdout only.
pub fn layer(app: &mut App) -> Option<BoxedLayer> {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    let (path, file) = open(&folder(), secs).ok()?;
    app.insert_resource(LogFile(path));
    let writer = fmt::layer().with_ansi(false).with_writer(Mutex::new(file));
    Some(Box::new(writer))
}

/// Returns the log filter: Bevy's, with system warnings quiet, and the debug lines of the game
/// when `debug` is on.
pub fn filter(debug: bool) -> String {
    let game = if debug { ",abstractions=debug" } else { "" };
    format!(
        "{},bevy_ecs::system::system=error{game}",
        bevy::log::DEFAULT_FILTER
    )
}

/// Returns whether the debug lines are on: the `setting`, or `env`, the value of
/// `ABSTRACTIONS_LOG`, when it says `debug`.
pub fn debugging(setting: bool, env: Option<&str>) -> bool {
    setting || env.is_some_and(|value| value.trim().eq_ignore_ascii_case("debug"))
}
