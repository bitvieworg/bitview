use bitview_cohort::{Age, ByEntry, EntryPrice};
use bitview_compute::{write_chunks, write_locked};
use bitview_plugin::{ComputePlugin, UpdateContext, compute_items};
use bitview_primitives::{CentsCompact, CostBasisSnapshot, SupplyState};
use bitview_traversable::Traversable;
use bitview_error::{Error, Result};
use bitview_vecs::priced_from;
use bitview_primitives::{Cents, Sats, Version};
use statedb::Amount;
use vecdb::{AnyVec, ReadableVec};

use crate::{
    Dependencies, Vecs,
    live::{CohortState, LiveState},
};

fn supply(amount: Amount) -> SupplyState {
    SupplyState {
        value: Sats::new(amount.sats),
        utxo_count: amount.count,
    }
}

/// Discount at or below the previous block's capitalized price, and at the first priced block,
/// which has none before it.
fn classify(price: Cents, previous: Cents) -> EntryPrice {
    EntryPrice::from_is_discount(previous.is_nan() || price <= previous)
}

impl ComputePlugin for Vecs {
    compute_items!(Dependencies, db);

    fn compute_state(&mut self, deps: Dependencies<'_>, context: UpdateContext<'_>) -> Result<()> {
        let live = self.live.take();
        let Dependencies {
            sources,
            walk,
            from,
            capitalized_price,
        } = deps;
        let history = sources.history;
        let mut inputs = sources.inputs(Version::ONE);
        inputs.version = inputs.version + capitalized_price.version();
        inputs.len = inputs.len.min(capitalized_price.len());
        let version = inputs.version;
        let range = inputs.prepare(
            self.cohorts.iter_any_stored_mut().collect::<Vec<_>>(),
            usize::from(from),
            context.exit(),
        )?;
        let (start, end) = (range.start, range.end);
        if end == 0 {
            return Ok(());
        }
        context.announce("Coins by entry price", start..end);
        let (prices, timestamps) = (walk.prices(), walk.timestamps());
        if prices.len() < end || timestamps.len() < end {
            return Err(Error::Internal("entry ahead of the walk's prices and times"));
        }
        // The cohorts stand where the last update left them if it ended at `start` on this chain.
        let (mut live, reuse) = match live {
            Some(live)
                if live.version == version
                    && live.entries.len() == start
                    && history.follows(start, live.hash)? =>
            {
                (live, true)
            }
            _ => (
                LiveState {
                    cohorts: ByEntry::from_fn(|_| CohortState::default()),
                    entries: Vec::new(),
                    sats: Vec::new(),
                    spot: CentsCompact::ZERO,
                    hash: [0; 32],
                    version,
                },
                false,
            ),
        };
        let data_start = live.entries.len();
        let anchor_start = data_start.saturating_sub(1);
        let anchors = capitalized_price.collect_range_at(anchor_start, end - 1);
        debug_assert_eq!(anchors.len(), end - 1 - anchor_start);
        let first_price = usize::from(priced_from());
        live.entries.extend((data_start..end).map(|h| {
            (h >= first_price).then(|| {
                let previous = h.checked_sub(1).map_or(Cents::NAN, |p| anchors[p - anchor_start]);
                classify(prices[h], previous)
            })
        }));
        if !reuse {
            let origins = history.state_at(start)?;
            for (h, amount) in origins.amounts().enumerate() {
                if let Some(entry) = live.entries[h] {
                    let snapshot = CostBasisSnapshot::from_utxo(prices[h], &supply(amount));
                    live.cohorts.get_mut(entry).increment_snapshot(&snapshot);
                }
                live.sats.push(Sats::new(amount.sats));
            }
            live.hash = origins.hash();
        }
        let mut diffs = history.diffs(start)?;
        for chunk in write_chunks(range) {
            for h in chunk.clone() {
                let price = prices[h];
                let diff = (diffs.advance()?).ok_or(Error::Internal("history short of entry"))?;
                if let Some(entry) = live.entries[h] {
                    live.cohorts.get_mut(entry).receive_utxo(&supply(diff.created), price);
                }
                live.sats.push(Sats::new(diff.created.sats));
                for (origin, amount) in diff.removed() {
                    live.sats[origin as usize] -= Sats::new(amount.sats);
                }
                for (origin, amount) in diff.spent() {
                    let origin = origin as usize;
                    let Some(entry) = live.entries[origin] else {
                        continue;
                    };
                    let age = Age::new(timestamps[h], timestamps[origin]);
                    live.cohorts.get_mut(entry).send_utxo(
                        &supply(amount),
                        price,
                        prices[origin],
                        price,
                        age,
                    );
                }
                // A BIP30-overwritten coinbase leaves the set without being spent.
                if let Some((origin, amount)) = diff.correction()
                    && let Some(entry) = live.entries[origin as usize]
                {
                    let price = prices[origin as usize];
                    let snapshot = CostBasisSnapshot::from_utxo(price, &supply(amount));
                    live.cohorts.get_mut(entry).decrement_snapshot(&snapshot);
                }
                // The spot moves to the block's: what each origin it passed holds after the block
                // changes side in its cohort. The walk's order runs past this block, to origins
                // that hold nothing yet.
                let spot = CentsCompact::from(price);
                for (cost, origin) in walk.order().passed(live.spot, spot) {
                    if let Some(&sats) = live.sats.get(origin)
                        && sats != Sats::ZERO
                        && let Some(entry) = live.entries[origin]
                    {
                        live.cohorts.get_mut(entry).cross(cost, sats);
                    }
                }
                live.spot = spot;
                for (target, state) in self.cohorts.iter_mut().zip(live.cohorts.iter_mut()) {
                    target.push(state, price);
                    state.reset_block();
                }
            }
            write_locked(self.cohorts.iter_any_stored_mut(), context.exit())?;
        }
        if let Some(hash) = diffs.hash() {
            live.hash = hash;
        }
        self.live = Some(live);
        Ok(())
    }
}
