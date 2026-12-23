use std::{collections::VecDeque, sync::LazyLock};

use jiff::Timestamp;
use parking_lot::Mutex;
use tracing::Level;

/// Lines kept in memory.
const KEPT: usize = 1_000;
/// A kept line's longest text, in bytes: a request's URI is whatever its client sent (up to
/// Cloudflare's 16 KB), and every read of the tail copies all of them.
const MAX_TEXT: usize = 1_024;

/// One logged line.
#[derive(Clone)]
pub struct Line {
    /// Its place in this process's log, from 0 with no gaps.
    pub seq: u64,
    pub time: Timestamp,
    pub level: Level,
    /// What the log files show after the level.
    pub text: String,
}

/// The last lines logged, oldest first.
pub struct Recent {
    /// When this process began its log: a `seq` means something only with it.
    pub started: Timestamp,
    /// The `seq` the next line logged will have.
    pub next: u64,
    pub lines: Vec<Line>,
}

/// When this process began its log.
pub fn started() -> Timestamp {
    TAIL.lock().started
}

/// The kept lines from `from` (a `seq`) on, or all of them; lines that left memory meanwhile are
/// skipped, as the jump in `seq` shows.
pub fn recent(from: Option<u64>) -> Recent {
    let tail = TAIL.lock();
    let first = tail.next - tail.lines.len() as u64;
    // (Saturating: `from` comes from requests, and a panic here would hold the lock its own log line waits on.)
    let skip = from.map_or(0, |from| from.saturating_sub(first));
    let skip = usize::try_from(skip).unwrap_or(usize::MAX);
    Recent {
        started: tail.started,
        next: tail.next,
        lines: tail.lines.iter().skip(skip).cloned().collect(),
    }
}

/// What the server waits for or is busy with.
#[derive(Clone)]
pub struct Now {
    /// The line's message: the log shows its fields after it.
    pub text: String,
    /// How much of it is done, from 0 to 1, where the line says so.
    pub share: Option<f64>,
}

/// What the server waits for or is busy with, as its last line about it says.
pub fn now() -> Now {
    TAIL.lock().now.clone()
}

struct Tail {
    started: Timestamp,
    next: u64,
    now: Now,
    lines: VecDeque<Line>,
}

static TAIL: LazyLock<Mutex<Tail>> = LazyLock::new(|| {
    Mutex::new(Tail {
        started: Timestamp::now(),
        next: 0,
        now: Now { text: "Starting".into(), share: None },
        lines: VecDeque::with_capacity(KEPT),
    })
});

/// Keeps a line just logged, its text cut to `MAX_TEXT`, and what it says the server is busy with, if it does.
pub fn push(time: Timestamp, level: Level, mut text: String, now: Option<Now>) {
    if text.len() > MAX_TEXT {
        text.truncate(text.floor_char_boundary(MAX_TEXT - '…'.len_utf8()));
        text.push('…');
    }
    let mut tail = TAIL.lock();
    if let Some(now) = now {
        tail.now = now;
    }
    let seq = tail.next;
    tail.next += 1;
    if tail.lines.len() == KEPT {
        tail.lines.pop_front();
    }
    tail.lines.push_back(Line { seq, time, level, text });
}
