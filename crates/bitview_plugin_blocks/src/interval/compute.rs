use bitview_error::Result;
use bitview_exit::Exit;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{Height, Seconds, chain};
use vecdb::ComputeVec;

use super::Vecs;

impl Vecs {
    /// The running total is the time from the first block to the latest time seen: each block's
    /// own interval, and every window, is a difference of two totals.
    pub fn compute(&mut self, from: Height, mappings: &MappingsVecs, exit: &Exit) -> Result<()> {
        let genesis = chain().genesis_time();
        Ok(self.0.cumulative.height.compute_transform(
            from,
            &mappings.timestamp.monotonic,
            |(_, latest, _)| Seconds::new(*latest - *genesis),
            exit,
        )?)
    }
}
