use bitview_primitives::BlockHashPrefix;
use bitview_error::{Error, Result};
use tracing::error;

use super::BlockProcessor;
use crate::lengths::push_addr_first_indexes;

impl BlockProcessor<'_> {
    /// Indexes the block's hash and where its new addresses start: [`Rows`](super::rows::Rows)
    /// holds its other rows.
    pub fn process_block_metadata(&mut self) -> Result<()> {
        let height = self.height;
        let blockhash = self.block.hash();
        let blockhash_prefix = BlockHashPrefix::from(blockhash);

        if cfg!(debug_assertions)
            && self
                .stores
                .block_height(&blockhash_prefix)?
                .is_some_and(|prev_height| prev_height != height)
        {
            error!("BlockHash: {blockhash}");
            return Err(Error::Internal("BlockHash prefix collision"));
        }

        push_addr_first_indexes(self.lengths, &mut self.vecs.addrs);

        self.stores.insert_block_height(blockhash_prefix, height);

        Ok(())
    }
}
