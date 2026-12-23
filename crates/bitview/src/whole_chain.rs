//! How long a walk over the whole chain still takes: what this release's own recorded one still had to do at the same
//! block, as much slower or faster as this machine has been since the block it began with.

use std::{
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::Instant,
};

use bitview_exit::Exit;
use bitview_logger::NOW;
use bitview_plugin::Progress;
use tracing::info;

use crate::SAY_EVERY;

/// `height,seconds` every 20,000 blocks of a recorded walk, from its first block to its last, then `0,` and its end.
const RECORDED: &str = include_str!("whole_chain.csv");
/// Recorded seconds. The walk's first ones, over the first years' small blocks, say nothing about its pace, and after
/// them it takes as many to tell.
const SETTLED: f64 = 15.0;

/// Says how far the walk is, then that the rest computes, until the start is over or the run is to end; on mainnet, whose
/// walks are the recorded ones, how long it still takes too.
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
    while over.recv_timeout(SAY_EVERY) == Err(RecvTimeoutError::Timeout) && !exit.is_shutting_down() {
        let Some((height, end)) = progress.get() else {
            continue;
        };
        let now = at(height);
        if from < SETTLED {
            (from, since) = (now, Instant::now());
        }
        let (left, then) = read.unwrap_or_else(|| {
            let pace = since.elapsed().as_secs_f64() / (now - from);
            ((total - now) * pace, Instant::now())
        });
        let about = match ((left - then.elapsed().as_secs_f64()) / 60.0).ceil() {
            _ if !is_mainnet => String::new(),
            _ if now - from < SETTLED && height < end => ", working out how long it takes".to_owned(),
            _ if now - from < SETTLED => String::new(),
            1.0 => ", about a minute left".to_owned(),
            minutes @ 1.0..100.0 => format!(", about {minutes} minutes left"),
            minutes @ 100.0.. => format!(", about {:.1} hours left", minutes / 60.0),
            // It has run out.
            _ => String::new(),
        };
        if height < end {
            info!(target: NOW, "Reading the whole chain{about}: at block {} of {}", grouped(height), grouped(end));
        } else {
            read = Some((left, then));
            info!(target: NOW, "The whole chain is read, computing every chart{about}");
        }
    }
}

/// 981206 as 981,206.
fn grouped(n: u32) -> String {
    let digits = n.to_string();
    let first = (digits.len() - 1) % 3 + 1;
    let (head, tail) = digits.split_at(first);
    tail.as_bytes().chunks(3).fold(head.to_owned(), |out, three| out + "," + str::from_utf8(three).expect("digits"))
}
