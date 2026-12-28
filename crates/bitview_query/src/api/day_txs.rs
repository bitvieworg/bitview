use std::{cmp::Reverse, collections::BTreeMap, ops::Range};

use bitview_api::{DayTx, DayTxKind, DayTxKindTotal, DayTxSample, DayTxSpend, DayTxs};
use bitview_primitives::{Height, Lengths, OutputType, Sats, SentLeast, TxIndex};
use vecdb::VecIndex;

use super::{
    ResolvedPoint,
    day_payment::{Details, Room},
};
use crate::{Query, Result, pin::blocks_span, read_range, read_sorted};

/// The most transactions a day's sample holds.
const SAMPLE: usize = 4_000;
const LARGEST: usize = 150;

/// One that may be among the largest, with where its inputs and outputs are among the chain's.
struct Large {
    tx: DayTx,
    inputs: Range<usize>,
    outputs: Range<usize>,
}

/// Keeps the largest, in the answer's order: of equals the earlier.
fn keep_largest(all: &mut Vec<Large>) {
    all.sort_unstable_by_key(|large| (Reverse(large.tx.sent_least), large.tx.tx_index));
    all.truncate(LARGEST);
}

/// Which of a day's transactions its sample holds.
#[derive(Clone, Copy)]
struct Sampling {
    first_tx: usize,
    first_block: usize,
    every: usize,
}

impl Sampling {
    /// `row` is a transaction of the block at `height`, not its coinbase: those before it aren't counted.
    fn holds(self, row: usize, height: usize) -> bool {
        (row - self.first_tx - (height - self.first_block)).is_multiple_of(self.every)
    }
}

/// What a run of the day's blocks adds to the answer.
#[derive(Default)]
struct Part {
    kinds: [(usize, Sats); DayTxKind::ALL.len()],
    sample: DayTxSample,
    largest: Vec<Large>,
}

impl Query {
    /// Every transaction is read for the sums. Only those the answer may list, some thousands of up to a million, are looked at
    /// closer.
    pub fn day_txs(&self, asked: &ResolvedPoint) -> Result<DayTxs> {
        let (lengths, blocks) = (asked.pin.lengths(), asked.blocks());
        let first_txs = &self.indexer().vecs().transactions.first_tx_index;
        let heights = Height::from(blocks.start)..Height::from(blocks.end);
        let rows = blocks_span(first_txs, heights, lengths, lengths.tx_index.to_usize())?;
        // (Each block's first transaction is its coinbase.)
        let count = rows.len() - blocks.len();
        let every = count.div_ceil(SAMPLE).max(1);
        let sampling = Sampling { first_tx: rows.start, first_block: blocks.start, every };

        // What 150 of them are known to have sent at least: one that sent less at most isn't among the largest.
        let mut floor = Sats::ZERO;
        let parts = self.by_runs(blocks, |run| self.day_part(run, lengths, sampling, &mut floor))?;

        let mut day = Part::default();
        for Part { kinds, sample, largest } in parts {
            for ((count, sent), (more, sats)) in day.kinds.iter_mut().zip(kinds) {
                *count += more;
                *sent += sats;
            }
            day.sample.tx_index.extend(sample.tx_index);
            day.sample.kind.extend(sample.kind);
            day.sample.time.extend(sample.time);
            day.sample.sent.extend(sample.sent);
            day.sample.addresses.extend(sample.addresses);
            day.largest.extend(largest);
        }
        keep_largest(&mut day.largest);
        self.link_spends(&mut day.largest)?;

        Ok(DayTxs {
            first: asked.first,
            last: asked.last(),
            count,
            sent: day.kinds.iter().map(|&(_, sent)| sent).sum(),
            kinds: DayTxKind::ALL.into_iter().zip(day.kinds).map(|(kind, (count, sent))| DayTxKindTotal { kind, count, sent }).collect(),
            every,
            sample: day.sample,
            largest: day.largest.into_iter().map(|large| large.tx).collect(),
        })
    }

    fn day_part(&self, run: Range<usize>, lengths: Lengths, sampling: Sampling, floor: &mut Sats) -> Result<Part> {
        let vecs = self.indexer().vecs();
        let payments = self.payments(run.clone(), lengths)?;
        let times = read_range(&vecs.blocks.timestamp, run.clone())?;
        let inscriptions = read_range(&vecs.transactions.features.inscription.flag, payments.txs.clone())?;
        // One for each `OP_RETURN` output, in the outputs' order.
        let notes = blocks_span(
            &vecs.op_return.first_index,
            Height::from(run.start)..Height::from(run.end),
            lengths,
            lengths.op_return_output_index.to_usize(),
        )?;
        let mut notes = read_range(&vecs.op_return.kind, notes)?.into_iter();

        let mut part = Part::default();
        let mut room = Room::default();
        for payment in payments.iter() {
            let written = payments.output_types(&payment).iter().filter(|&&kind| kind == OutputType::OpReturn).count();
            let token = notes.by_ref().take(written).fold(false, |token, note| token | note.is_token());
            if payment.is_coinbase {
                continue;
            }
            let kind = DayTxKind::first(token, inscriptions[payment.row - payments.txs.start].is_true(), written > 0);
            let sent = payments.sent(&payment, &mut room.own);
            let (count, sum) = &mut part.kinds[kind as usize];
            *count += 1;
            *sum += sent;

            // (`sent_least` is part of `sent`, so never more.)
            let (sampled, may_be_large) = (sampling.holds(payment.row, run.start + payment.block), sent >= *floor);
            if !sampled && !may_be_large {
                continue;
            }
            let Details { input_value, least, addresses } = payments.details(&payment, &mut room);
            let SentLeast { sats: sent_least, all_to_one_address } = least;
            debug_assert!(sent_least <= sent, "what was surely sent is part of all sent");
            let (tx_index, time) = (TxIndex::from(payment.row), times[payment.block]);
            if sampled {
                part.sample.tx_index.push(tx_index);
                part.sample.kind.push(kind);
                part.sample.time.push(time);
                part.sample.sent.push(sent);
                part.sample.addresses.push(addresses);
            }
            if sent_least >= *floor {
                let among = |rows: &Range<usize>, start: usize| start + rows.start..start + rows.end;
                let spends = Vec::new();
                part.largest.push(Large {
                    tx: DayTx { tx_index, kind, time, sent, sent_least, all_to_one_address, addresses, input_value, spends },
                    inputs: among(&payment.inputs, payments.in_rows.start),
                    outputs: among(&payment.outputs, payments.out_rows.start),
                });
                // (Put in order once for each 150 more, not for each.)
                if part.largest.len() == 2 * LARGEST {
                    keep_largest(&mut part.largest);
                    *floor = part.largest[LARGEST - 1].tx.sent_least.max(*floor);
                }
            }
        }
        Ok(part)
    }

    /// Says of each which others of them it spends outputs of.
    fn link_spends(&self, largest: &mut [Large]) -> Result<()> {
        self.check_deadline()?;
        let inputs = &self.indexer().vecs().inputs;
        let mut made: Vec<_> = largest.iter().map(|large| (large.outputs.clone(), large.tx.tx_index)).collect();
        made.sort_unstable_by_key(|(outputs, _)| outputs.start);
        // In the chain's order, so that each page is read once.
        let mut largest: Vec<_> = largest.iter_mut().collect();
        largest.sort_unstable_by_key(|large| large.inputs.start);

        let rows: Vec<_> = largest.iter().flat_map(|large| large.inputs.clone()).collect();
        let (links, makers): (Vec<_>, Vec<_>) = (rows.iter().zip(read_sorted(&*inputs.txout_index, &rows)?))
            .filter_map(|(&row, output)| {
                let output = output.to_usize();
                let after = made.partition_point(|(outputs, _)| outputs.start <= output);
                let (outputs, maker) = made[..after].last()?;
                outputs.contains(&output).then_some((row, *maker))
            })
            .unzip();
        let spent = read_sorted(&inputs.row, &links)?;

        let mut links = links.into_iter().zip(makers).zip(spent).peekable();
        for large in largest {
            let mut spends = BTreeMap::new();
            while let Some(((_, maker), spent)) = links.next_if(|((row, _), _)| large.inputs.contains(row)) {
                *spends.entry(maker).or_insert(Sats::ZERO) += spent.value;
            }
            large.tx.spends = spends.into_iter().map(|(tx_index, value)| DayTxSpend { tx_index, value }).collect();
        }
        Ok(())
    }
}
