use bitview_primitives::{BlockHash, FeeRate, Height, Sats, Timestamp, Weight};

use super::{table::Table, varint::put};
use crate::Snapshot;

/// One minute of the queue, as `format.txt` says.
pub struct Row {
    /// Its end, in minutes since 1970.
    pub minute: u32,
    /// The seconds from that end to its writing, up to one after the look it tells.
    pub late: u32,
    pub unseen: u32,
    pub changes: Option<Changes>,
    pub whole: Option<Table>,
    pub answers: Answers,
    pub blocks: Vec<SeenBlock>,
}

/// What the queue did since the row before.
#[derive(Default)]
pub struct Changes {
    pub arrived: Table,
    pub came_back: Table,
    pub mined: Table,
    pub replaced: Table,
    pub gone: Table,
    pub moved: Table,
}

impl Changes {
    /// Each table with what it does to the queue.
    pub fn signed(&self) -> [(&Table, i64); 6] {
        [
            (&self.arrived, 1),
            (&self.came_back, 1),
            (&self.mined, -1),
            (&self.replaced, -1),
            (&self.gone, -1),
            (&self.moved, 1),
        ]
    }
}

/// What this server answered at the minute's end.
#[derive(Clone)]
pub struct Answers {
    /// The node's lowest accepted rate.
    pub floor: FeeRate,
    /// `/api/v1/fees/recommended`, in whole sat/vB: fastest, half hour, hour, economy, minimum.
    pub recommended: [u64; 5],
    /// `/api/v1/fees/precise`, in the same order.
    pub precise: [FeeRate; 5],
    /// The next blocks as expected, three at most.
    pub next: Vec<NextBlock>,
}

#[derive(Clone)]
pub struct NextBlock {
    pub count: u32,
    pub weight: Weight,
    pub fees: Sats,
    pub lowest: FeeRate,
    pub middle: FeeRate,
}

const NEXT_BLOCKS: usize = 3;

impl From<&Snapshot> for Answers {
    fn from(served: &Snapshot) -> Self {
        let (whole, precise) = (&served.fees.whole, &served.fees.precise);
        Self {
            floor: served.min_fee(),
            recommended: [whole.fastest_fee, whole.half_hour_fee, whole.hour_fee, whole.economy_fee, whole.minimum_fee],
            precise: [
                precise.fastest_fee,
                precise.half_hour_fee,
                precise.hour_fee,
                precise.economy_fee,
                precise.minimum_fee,
            ],
            next: served
                .block_stats
                .iter()
                .take(NEXT_BLOCKS)
                .map(|block| NextBlock {
                    count: block.tx_count,
                    weight: block.total_weight,
                    fees: block.total_fee,
                    lowest: block.fee_range[0],
                    middle: block.fee_range[3],
                })
                .collect(),
        }
    }
}

/// A block that became the tip or stopped being below it.
#[derive(Clone)]
pub struct SeenBlock {
    pub hash: BlockHash,
    /// None when the node no longer knew the block.
    pub height: Option<Height>,
    pub taken_back: bool,
    /// The second it was seen to happen: none at a start, or after a silence.
    pub at: Option<Timestamp>,
}

const CHANGES: u64 = 1;
const WHOLE: u64 = 2;

impl Row {
    /// The hour of its last second, which its tables' ages count from.
    fn hour(minute: u32) -> u32 {
        (minute - 1) / 60
    }

    /// The row and its length before it. `hourly_from`: the file's.
    pub fn encode(&self, hourly_from: u32) -> Vec<u8> {
        let hour = Self::hour(self.minute);
        let mut row = Vec::with_capacity(4_096);
        put(&mut row, u64::from(self.changes.is_some()) * CHANGES + u64::from(self.whole.is_some()) * WHOLE);
        put(&mut row, u64::from(self.minute));
        put(&mut row, u64::from(self.late));
        put(&mut row, u64::from(self.unseen));
        if let Some(changes) = &self.changes {
            let Changes { arrived, came_back, mined, replaced, gone, moved } = changes;
            for table in [arrived, came_back, mined, replaced, gone] {
                table.folded(hourly_from).encode(&mut row, hour, false);
            }
            moved.folded(hourly_from).encode(&mut row, hour, true);
        }
        if let Some(whole) = &self.whole {
            whole.folded(hourly_from).encode(&mut row, hour, false);
        }
        self.answers.encode(&mut row);
        put(&mut row, self.blocks.len() as u64);
        for block in &self.blocks {
            row.extend_from_slice(&*block.hash);
            put(&mut row, block.height.map_or(0, |height| 1 + u64::from(height)));
            put(&mut row, 2 * block.at.map_or(0, |at| 1 + u64::from(*at)) + u64::from(block.taken_back));
        }
        let mut out = Vec::with_capacity(row.len() + 3);
        put(&mut out, row.len() as u64);
        out.append(&mut row);
        out
    }
}

impl Answers {
    fn encode(&self, out: &mut Vec<u8>) {
        put(out, self.floor.milli());
        self.recommended.iter().for_each(|&fee| put(out, fee));
        self.precise.iter().for_each(|fee| put(out, fee.milli()));
        put(out, self.next.len() as u64);
        for block in &self.next {
            put(out, u64::from(block.count));
            put(out, *block.weight);
            put(out, *block.fees);
            put(out, block.lowest.or_zero().milli());
            put(out, block.middle.or_zero().milli());
        }
    }
}
