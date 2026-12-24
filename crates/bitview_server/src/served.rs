//! How many answers the server gave, how many failed and how long they take: totals in memory, gone at a restart.

use std::{
    array,
    collections::VecDeque,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{
            AtomicU64,
            Ordering::{Acquire, Relaxed, Release},
        },
    },
    time::Duration,
};

use bitview_api::Served;
use tokio::time::interval;

/// Answers are counted by how long they took, in eight steps from each power of two of microseconds to the next: a
/// step's middle is within about 6% of all it counts.
const STEPS_LOG2: u32 = 3;
const STEPS: usize = 256;

/// The counts are kept every ten seconds, for a minute: what came since the oldest is the last minute's.
const TICK: Duration = Duration::from_secs(10);
const TICKS: usize = 6;

pub struct Answers {
    /// Since the start.
    by_step: [AtomicU64; STEPS],
    failed: AtomicU64,
    /// `by_step` at the last ticks, oldest first; none counted yet at the start.
    kept: Mutex<VecDeque<[u64; STEPS]>>,
}

impl Answers {
    /// Counting from now, for as long as the runtime runs.
    pub fn start() -> Arc<Self> {
        let answers = Arc::new(Self {
            by_step: array::from_fn(|_| AtomicU64::new(0)),
            failed: AtomicU64::new(0),
            kept: Mutex::new(VecDeque::from([[0; STEPS]])),
        });
        let counted = Arc::clone(&answers);
        tokio::spawn(async move {
            let mut ticks = interval(TICK);
            ticks.tick().await; // (the first is at once)
            loop {
                ticks.tick().await;
                let now = counted.now();
                let mut kept = counted.kept.lock().unwrap_or_else(PoisonError::into_inner);
                if kept.len() == TICKS {
                    kept.pop_front();
                }
                kept.push_back(now);
            }
        });
        answers
    }

    pub fn count(&self, took: Duration, has_failed: bool) {
        self.by_step[step(took)].fetch_add(1, Relaxed);
        if has_failed {
            self.failed.fetch_add(1, Release); // (after its count above, for `served`)
        }
    }

    pub fn served(&self) -> Served {
        // Read before what they are held against: no answer has failed that isn't counted, and no step was higher.
        let failed = self.failed.load(Acquire);
        let before = self.kept.lock().unwrap_or_else(PoisonError::into_inner)[0];
        let now = self.now();
        let recent: [u64; STEPS] = array::from_fn(|step| now[step] - before[step]);
        let middle = recent.iter().sum::<u64>().div_ceil(2);
        let mut reached = 0;
        let step = recent.iter().position(|count| {
            reached += count;
            middle > 0 && reached >= middle
        });
        Served { answers: now.iter().sum(), failed, median_ms: step.map(middle_ms) }
    }

    fn now(&self) -> [u64; STEPS] {
        array::from_fn(|step| self.by_step[step].load(Relaxed))
    }
}

/// The step that counts an answer that took `took`.
fn step(took: Duration) -> usize {
    let micros = took.as_micros().max(1) as u64;
    let power = micros.ilog2();
    let part = ((micros << STEPS_LOG2) >> power) as usize - (1 << STEPS_LOG2);
    (((power as usize) << STEPS_LOG2) + part).min(STEPS - 1)
}

/// The middle of `step`, to a microsecond.
fn middle_ms(step: usize) -> f64 {
    let steps = 1 << STEPS_LOG2;
    let micros = f64::from(1u32 << (step / steps)) * (1.0 + ((step % steps) as f64 + 0.5) / steps as f64);
    micros.round() / 1000.0
}
