use std::sync::Arc;

use bitview_cohort::AmountRangeId;
use bitview_plugin_addresses::{BalanceTables, Breakdown};
use bitview_api::{
    AddressBalanceBand, AddressBalances, AddressBreakdown, AddressBreakdownBins,
    AddressBreakdownGroup, AddressHoldings, ExposedBalanceBins, ExposedBalances, HeightOrDate,
};
use bitview_primitives::{Bitcoin, BlockHash, Date, Day1, Height, Percent, Sats};
use serde::Serialize;
use vecdb::ReadMode;

use crate::{Error, OptionData, Query, RepresentationId, Result, check_bound};

fn percent(part: u64, whole: u64) -> Option<Percent> {
    (whole > 0).then(|| Percent::new((part as f64 / whole as f64 * 100.0) as f32))
}

fn last_published(end: Height) -> Result<Height> {
    end.decremented().ok_or_else(|| Error::NotFound("No published block".into()))
}

impl Query {
    /// Every funded address by balance after a block or a day's last one, the latest without
    /// `point`: the stored balance bands of that block, added up from the top. As the JSON of
    /// `AddressBalances` with its identity, and whether the point is settled.
    pub fn address_balances(
        &self,
        point: Option<HeightOrDate>,
    ) -> Result<(Arc<[u8]>, RepresentationId, bool)> {
        let pin = self.pin_safe_lengths()?;
        let end = pin.lengths().height;
        let (height, settled) = match point {
            None => (last_published(end)?, false),
            Some(HeightOrDate::Height(height)) => {
                check_bound(&pin, height, end)?;
                if height >= end {
                    return Err(Error::NotFound(format!("Block {height} is not published")));
                }
                (height, pin.lengths().is_settled(height))
            }
            Some(HeightOrDate::Date(date)) => {
                let day = Day1::try_from(date)?;
                let (heights, settled) = self.day_heights(day, usize::from(end), &pin)?;
                (Height::from(heights.end - 1), settled)
            }
        };
        let (hash, date) = self.block_hash_and_date(height)?;
        let stored = self.plugins().addresses.balance_bands(height).data()?;
        let count = stored.iter().map(|&(count, _)| u64::from(count)).sum::<u64>();
        let supply = stored.iter().map(|&(_, supply)| supply).sum::<Sats>();
        let holdings = |part: u64, held: Sats| AddressHoldings {
            count: part,
            count_share: percent(part, count),
            supply: Bitcoin::from(held),
            supply_share: percent(u64::from(held), u64::from(supply)),
        };

        let (mut max, mut count_above, mut supply_above) = (Sats::MAX_MONEY, 0, Sats::ZERO);
        let mut bands = Vec::with_capacity(stored.len());
        for (&id, (in_band, held)) in AmountRangeId::ALL.iter().zip(stored).rev() {
            count_above += u64::from(in_band);
            supply_above += held;
            let min = id.floor();
            bands.push(AddressBalanceBand {
                min: Bitcoin::from(min),
                max: Bitcoin::from(max),
                within: holdings(u64::from(in_band), held),
                at_least: holdings(count_above, supply_above),
            });
            max = min;
        }
        bands.reverse();
        let supply = Bitcoin::from(supply);
        let (bytes, identity) =
            RepresentationId::json(&AddressBalances { height, hash, date, count, supply, bands });
        Ok((bytes, identity, settled))
    }

    /// The exposed addresses by balance after the latest published block, as the JSON of
    /// `ExposedBalances` with its identity.
    pub fn exposed_balances(&self) -> Result<(Arc<[u8]>, RepresentationId)> {
        self.tables_json(|tables, (height, hash, date)| {
            let (mut count, mut supply) = (0, Sats::ZERO);
            let mut bins = ExposedBalanceBins::default();
            for bin in tables.exposed.bins() {
                count += bin.count;
                supply += bin.supply;
                bins.min.push(Bitcoin::from(bin.min));
                bins.max.push(Bitcoin::from(bin.max));
                bins.count.push(bin.count);
                bins.supply.push(Bitcoin::from(bin.supply));
            }
            ExposedBalances {
                height,
                hash,
                date,
                count,
                supply: Bitcoin::from(supply),
                bins,
            }
        })
    }

    /// Every funded address by type, exposure, last-signed year and balance after the latest
    /// published block, as the JSON of `AddressBreakdown` with its identity.
    pub fn address_breakdown(&self) -> Result<(Arc<[u8]>, RepresentationId)> {
        self.tables_json(|tables, (height, hash, date)| {
            let (mut count, mut supply, mut outputs) = (0, Sats::ZERO, 0);
            let mut groups: Vec<(AddressBreakdownGroup, Sats)> = Vec::new();
            for cell in tables.breakdown.cells() {
                let key = (cell.address_type, cell.exposed, cell.last_signed_year);
                let (group, group_supply) = match groups.last_mut() {
                    Some(last)
                        if (last.0.address_type, last.0.exposed, last.0.last_signed_year)
                            == key =>
                    {
                        last
                    }
                    _ => {
                        groups.push((
                            AddressBreakdownGroup {
                                address_type: cell.address_type,
                                exposed: cell.exposed,
                                last_signed_year: cell.last_signed_year,
                                count: 0,
                                supply: Bitcoin::from(Sats::ZERO),
                                outputs: 0,
                                bins: AddressBreakdownBins::default(),
                            },
                            Sats::ZERO,
                        ));
                        groups.last_mut().unwrap()
                    }
                };
                group.count += cell.count;
                *group_supply += cell.supply;
                group.outputs += cell.outputs;
                group.bins.bin.push(cell.bin);
                group.bins.count.push(cell.count);
                group.bins.supply.push(Bitcoin::from(cell.supply));
                group.bins.outputs.push(cell.outputs);
                count += cell.count;
                supply += cell.supply;
                outputs += cell.outputs;
            }
            AddressBreakdown {
                height,
                hash,
                date,
                count,
                supply: Bitcoin::from(supply),
                outputs,
                edges: Breakdown::edges()
                    .map(Bitcoin::from)
                    .collect(),
                groups: groups
                    .into_iter()
                    .map(|(group, supply)| AddressBreakdownGroup {
                        supply: Bitcoin::from(supply),
                        ..group
                    })
                    .collect(),
            }
        })
    }

    /// A body built from the balance tables of the latest publication and its block. The tables
    /// are paired with the pin under the address state's lock, as an address's stats are, then
    /// read after it is let go.
    fn tables_json<T: Serialize>(
        &self,
        build: impl FnOnce(&BalanceTables, (Height, BlockHash, Date)) -> T,
    ) -> Result<(Arc<[u8]>, RepresentationId)> {
        let state = self
            .plugins()
            .addresses
            .read_state(ReadMode::Blocking)
            .ok_or_else(|| Error::updating())?;
        let pin = self.pin_safe_lengths()?;
        let end = pin.lengths().height;
        if state.written() != Some(end) {
            return Err(Error::updating());
        }
        let tables = state.tables().ok_or_else(|| Error::updating())?;
        drop(state);
        let last = last_published(end)?;
        let (hash, date) = self.block_hash_and_date(last)?;
        drop(pin);
        Ok(RepresentationId::json(&build(&tables, (last, hash, date))))
    }
}
