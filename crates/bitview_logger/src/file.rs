use std::{
    fs::{File, OpenOptions, create_dir_all},
    io::{self, Write},
    path::{Path, PathBuf},
};

use jiff::civil::Date;
use parking_lot::Mutex;
use tracing::Level;

/// Well over a public server's own pace (about 110 requests a second in December 2026), so only a fault meets it.
const MAX_WRITES_PER_SEC: u32 = 1_000;
const LEVELS: usize = 5;
/// Level names, as log lines show them.
const LEVEL_NAMES: [&str; LEVELS] = ["error", "warn", "info", "debug", "trace"];

const fn level_index(level: Level) -> usize {
    match level {
        Level::ERROR => 0,
        Level::WARN => 1,
        Level::INFO => 2,
        Level::DEBUG => 3,
        Level::TRACE => 4,
    }
}

/// Whether this logger wrote the file: `YYYY-MM-DD.txt`, or `YYYY-MM-DD_<level>.txt`, the per-level
/// copies it wrote until they were dropped (still named here so the week's cleanup deletes them).
pub fn is_log_file(name: &str) -> bool {
    name.strip_suffix(".txt")
        .and_then(|name| name.split_at_checked(10))
        .is_some_and(|(date, rest)| {
            date.parse::<Date>().is_ok()
                && (rest.is_empty()
                    || rest
                        .strip_prefix('_')
                        .is_some_and(|level| LEVEL_NAMES.contains(&level)))
        })
}

fn open_append(path: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

/// The log file of each day, `YYYY-MM-DD.txt` in `dir`. A level gets `MAX_WRITES_PER_SEC` lines a
/// second, so a chatty one can neither fill the disk nor crowd the others out.
pub struct LogFile {
    dir: PathBuf,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    /// The file being written and its day.
    open: Option<(String, File)>,
    /// The second being counted, its time as lines show it, and each level's lines in it.
    second: i64,
    stamp: String,
    counts: [u32; LEVELS],
}

impl LogFile {
    pub fn new(dir: &Path) -> io::Result<Self> {
        create_dir_all(dir)
            .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", dir.display())))?;
        Ok(Self {
            dir: dir.to_path_buf(),
            state: Mutex::default(),
        })
    }

    /// Appends `line` (its first 19 bytes the time), logged at `second` of `date` (`YYYY-MM-DD`),
    /// unless its level has had its lines for that second; how many a level lost is said once the
    /// second is over. One lock holds the count and the write, so lines land in order.
    pub fn write(&self, second: i64, date: &str, level: Level, line: &str) -> io::Result<()> {
        let state = &mut *self.state.lock();
        if state.second != second {
            let dropped = std::mem::replace(&mut state.counts, [0; LEVELS])
                .map(|count| count.saturating_sub(MAX_WRITES_PER_SEC));
            let stamp = std::mem::replace(&mut state.stamp, line.get(..19).unwrap_or(line).to_owned());
            state.second = second;
            if let Some((_, file)) = state.open.as_mut() {
                for (name, n) in LEVEL_NAMES.iter().zip(dropped).filter(|(_, n)| *n > 0) {
                    writeln!(file, "{stamp} - warn  {n} {name} lines dropped: over {MAX_WRITES_PER_SEC} that second")?;
                }
            }
        }
        let count = &mut state.counts[level_index(level)];
        *count += 1;
        if *count > MAX_WRITES_PER_SEC {
            return Ok(());
        }
        let file = match state.open.as_mut() {
            Some((day, file)) if day == date => file,
            _ => {
                let path = self.dir.join(format!("{date}.txt"));
                let file = match open_append(&path) {
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {
                        create_dir_all(&self.dir)?;
                        open_append(&path)?
                    }
                    file => file?,
                };
                &mut state.open.insert((date.to_owned(), file)).1
            }
        };
        file.write_all(line.as_bytes())
    }
}
