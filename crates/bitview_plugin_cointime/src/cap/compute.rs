use bitview_plugin_holders::Vecs as HoldersVecs;
use bitview_plugin_indexer::Indexer;
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Cents, CentsSigned, Dollars};
use bitview_vecs::CachedSeries;
use vecdb::ComputeVec;

use super::{
    super::{activity, value},
    Vecs,
};

impl Vecs {
    pub(crate) fn compute(
        &mut self,
        indexer: &Indexer,
        holders: &HoldersVecs,
        subsidy_cents: &CachedSeries<Cents>,
        activity: &activity::Vecs,
        value: &value::Vecs,
        exit: &Exit,
    ) -> Result<()> {
        let starting_lengths = indexer.compute_start();
        let realized_cap_cents = &holders.cohorts.all.capital.total.cents.height;
        let circulating_supply = &holders.cohorts.all.supply.total.btc.height;

        self.investor.cents.height.compute_transform2(
            starting_lengths.height,
            realized_cap_cents,
            subsidy_cents,
            |(_, realized, subsidy, ..)| CentsSigned::from_difference(realized, subsidy),
            exit,
        )?;

        self.cointime.cents.height.compute_transform3(
            starting_lengths.height,
            &value.destroyed.cumulative.height,
            circulating_supply,
            &activity.coinblocks_stored.cumulative.height,
            |(_, destroyed, supply, stored, ..)| {
                let destroyed: f64 = *destroyed;
                let supply: f64 = supply.into();
                let stored: f64 = *stored;
                Dollars::from(destroyed * supply / stored).to_cents()
            },
            exit,
        )?;

        Ok(())
    }
}
