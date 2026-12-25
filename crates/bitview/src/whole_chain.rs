//! How long a walk over the whole chain still takes: what this release's own recorded one still had to do at the same
//! block, as much slower or faster as this machine has been since the block it began with. And how long a long step of
//! another start does ([`Step`]): what is left, at the pace since it began.

use std::{
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::Instant,
};

use bitview_exit::Exit;
use bitview_logger::NOW;
use bitview_plugin::{Progress, Step};
use tracing::info;

use crate::SAY_EVERY;

/// `height,seconds` every 20,000 blocks of a recorded walk, from its first block to its last, then `0,` and its end.
const RECORDED: &str = include_str!("whole_chain.csv");
/// Recorded seconds. The walk's first ones, over the first years' small blocks, say nothing about its pace, and after
/// them it takes as many to tell.
const SETTLED: f64 = 15.0;

/// Says how far the walk is, then that the rest computes, until the start is over or the run is to end; on mainnet, whose
/// walks are the recorded ones, with the share of the recorded one behind it and how long it still takes. One that goes
/// on where an earlier run stopped has the share only: its minutes were up to 55% off while it looked spent outputs up in
/// the store. It has them in memory since, as the recorded one does, but its minutes were not measured again.
pub fn tell(progress: &Progress, is_mainnet: bool, over: &Receiver<()>, exit: &Exit) {
    let mut recorded: Vec<(f64, f64)> = RECORDED
        .lines()
        .filter_map(|line| {
            let (height, seconds) = line.split_once(',')?;
            Some((height.parse().ok()?, seconds.parse().ok()?))
        })
        .collect();
    let (_, total) = recorded.pop().expect("the recorded walk has an end");
    let at = |height: u32| {
        let height = f64::from(height);
        let next = recorded.partition_point(|(h, _)| *h <= height).clamp(1, recorded.len() - 1);
        let ((h0, t0), (h1, t1)) = (recorded[next - 1], recorded[next]);
        t0 + (t1 - t0) * (height - h0) / (h1 - h0)
    };

    let (mut from, mut since) = (0.0, Instant::now());
    let mut read = None;
    let mut stepping: Option<(Step, f64, Instant)> = None;
    while over.recv_timeout(SAY_EVERY) == Err(RecvTimeoutError::Timeout) && !exit.is_shutting_down() {
        let first = progress.first();
        // (A first sync's walk holds it, and its minutes too.)
        let step = progress.step().filter(|_| first != Some(0));
        // (Another one has a pace of its own.)
        stepping = stepping.filter(|(begun, ..)| step.is_some_and(|(step, _)| step == *begun));
        if let Some((step, share)) = step {
            let share = f64::from(share);
            let (_, from, began) = *stepping.get_or_insert((step, share, Instant::now()));
            let done = share - from;
            // (A tenth, before it tells anything of the pace.)
            let about = if done < 0.1 {
                WORKING_OUT.to_owned()
            } else {
                left(began.elapsed().as_secs_f64() * (1.0 - share) / done)
            };
            let doing = match step {
                Step::Recount => "Reading every block again, to put OP_RETURN kinds and relative locks right",
                Step::Addresses => "Working out the data of every address",
            };
            info!(target: NOW, { internal.share = share }, "{doing}{about}, then the charts");
            continue;
        }
        let Some((height, end)) = progress.get() else {
            continue;
        };
        let mut now = at(height);
        if from < SETTLED {
            (from, since) = (now, Instant::now());
        }
        let settled = now - from >= SETTLED;
        let (pace, then) = read.unwrap_or_else(|| {
            // Too short a walk to tell (the last blocks', after a stop): as the recorded one.
            let pace = if settled { since.elapsed().as_secs_f64() / (now - from) } else { 1.0 };
            (pace, Instant::now())
        });
        // After the last block the recorded walk goes on with the clock, at this machine's pace.
        now += then.elapsed().as_secs_f64() / pace;
        let about = if !is_mainnet || first != Some(0) {
            String::new()
        } else if !settled {
            WORKING_OUT.to_owned()
        } else {
            left((total - now) * pace)
        };
        // From where a first sync has its first estimate on. Without the pace, so no new estimate moves it back; full is the
        // site itself.
        let share = (is_mainnet && first.is_some() && now >= 2.0 * SETTLED).then(|| (now / total).min(0.99));
        let block = format!("{} of {}", grouped(height), grouped(end));
        if height == end {
            read = Some((pace, then));
            info!(target: NOW, { internal.share = share }, "Every transaction is read, computing the charts{about}");
        } else if is_mainnet {
            let reading = match first {
                Some(0) => "Reading every bitcoin transaction",
                _ => "Reading the rest of the transactions",
            };
            info!(target: NOW, { internal.share = share, block }, "{reading}{about}");
        } else {
            // Without a bar, the blocks are all that shows it moves.
            info!(target: NOW, "Reading every transaction: at block {block}");
        }
    }
}

const WORKING_OUT: &str = ", working out how long it takes";

fn left(seconds: f64) -> String {
    match (seconds / 60.0).ceil() {
        1.0 => ", about a minute left".to_owned(),
        minutes @ 1.0..100.0 => format!(", about {minutes} minutes left"),
        minutes @ 100.0.. => format!(", about {:.1} hours left", minutes / 60.0),
        // It has run out.
        _ => String::new(),
    }
}

/// 981206 as 981,206.
fn grouped(n: u32) -> String {
    let digits = n.to_string();
    let first = (digits.len() - 1) % 3 + 1;
    let (head, tail) = digits.split_at(first);
    tail.as_bytes().chunks(3).fold(head.to_owned(), |out, three| out + "," + str::from_utf8(three).expect("digits"))
}
