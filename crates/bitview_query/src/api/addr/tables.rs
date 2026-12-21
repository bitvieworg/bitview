use std::sync::Arc;

use bitview_plugin_addresses::{BalanceTables, Breakdown};
use bitview_primitives::Date;
use bitview_api::{
    AddressBreakdown, AddressBreakdownBins, AddressBreakdownGroup, ExposedBalanceBins,
    ExposedBalances,
};
use bitview_primitives::{Bitcoin, BlockHash, Height, Sats};
use serde::Serialize;
use vecdb::{ReadMode, ReadableVec};

use crate::{Error, OptionData, Query, RepresentationId, Result};

impl Query {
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
            let (mut count, mut supply) = (0, Sats::ZERO);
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
                                bins: AddressBreakdownBins::default(),
                            },
                            Sats::ZERO,
                        ));
                        groups.last_mut().unwrap()
                    }
                };
                group.count += cell.count;
                *group_supply += cell.supply;
                group.bins.bin.push(cell.bin);
                group.bins.count.push(cell.count);
                group.bins.supply.push(Bitcoin::from(cell.supply));
                count += cell.count;
                supply += cell.supply;
            }
            AddressBreakdown {
                height,
                hash,
                date,
                count,
                supply: Bitcoin::from(supply),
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
        let last = end
            .decremented()
            .ok_or_else(|| Error::NotFound("No published block".into()))?;
        let hash = self.indexer().vecs().blocks.blockhash.collect_one(last).data()?;
        let timestamp = self
            .plugins()
            .mappings
            .timestamp
            .monotonic
            .collect_one(last)
            .data()?;
        drop(pin);
        Ok(RepresentationId::json(&build(
            &tables,
            (last, hash, Date::from(timestamp)),
        )))
    }
}
