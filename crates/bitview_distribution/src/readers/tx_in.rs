use bitview_plugin_indexer::Indexer;
use bitview_plugin_mappings::HeightMap;
use bitview_primitives::{TxInIndex, TxOutIndex, TypeIndex};
use brk_error::{Error, Result};
use brk_types::{Height, OutputType, Sats};
use rayon::prelude::*;
use vecdb::{Cursor, PcoVec, ReadableVec};

use super::Batch;

/// Parallel chunk threshold for `output_heights.get`: small tip updates stay inline.
const PARALLEL_HEIGHT_THRESHOLD: usize = 8_192;
const HEIGHT_CHUNK_LEN: usize = 4_096;

/// Sequential txin reader for address tracking.
pub(super) struct TxInReaders<'a> {
    pub(super) input_values: Cursor<'a, TxInIndex, Sats, PcoVec<TxInIndex, Sats>>,
    pub(super) references: Cursor<'a, TxInIndex, TxOutIndex, PcoVec<TxInIndex, TxOutIndex>>,
    pub(super) output_types: Cursor<'a, TxInIndex, OutputType, PcoVec<TxInIndex, OutputType>>,
    pub(super) type_indexes: Cursor<'a, TxInIndex, TypeIndex, PcoVec<TxInIndex, TypeIndex>>,
    pub(super) references_buf: Vec<TxOutIndex>,
    output_heights: &'a HeightMap<TxOutIndex>,
}

impl<'a> TxInReaders<'a> {
    pub(super) fn new(indexer: &'a Indexer, output_heights: &'a HeightMap<TxOutIndex>) -> Self {
        let inputs = &indexer.vecs().inputs;
        Self {
            input_values: inputs.value.cursor(),
            references: inputs.txout_index.cursor(),
            output_types: inputs.output_type.cursor(),
            type_indexes: inputs.type_index.cursor(),
            references_buf: Vec::new(),
            output_heights,
        }
    }

    pub(super) fn resolve_heights(
        &self,
        batch: &Batch<'_>,
        prev_heights: &mut Vec<Height>,
    ) -> Result<()> {
        let input_count = batch.inputs.len();
        let references = &self.references_buf;
        if references.len() != input_count {
            return Err(Error::NotFound(
                "incomplete distribution input columns".into(),
            ));
        }

        let current_height = Height::from(batch.blocks.start);
        let output_heights = self.output_heights;
        prev_heights.resize(input_count, current_height);

        if input_count >= PARALLEL_HEIGHT_THRESHOLD {
            prev_heights
                .par_chunks_mut(HEIGHT_CHUNK_LEN)
                .zip(references.par_chunks(HEIGHT_CHUNK_LEN))
                .try_for_each(|(heights_chunk, refs_chunk)| {
                    for (dst, &reference) in heights_chunk.iter_mut().zip(refs_chunk) {
                        *dst = if reference.is_coinbase() {
                            current_height
                        } else {
                            output_heights.get(reference).ok_or_else(|| {
                                Error::NotFound("spent output creation height".into())
                            })?
                        };
                    }
                    Ok::<_, Error>(())
                })?;
        } else {
            for (dst, &reference) in prev_heights.iter_mut().zip(references) {
                *dst = if reference.is_coinbase() {
                    current_height
                } else {
                    output_heights
                        .get(reference)
                        .ok_or_else(|| Error::NotFound("spent output creation height".into()))?
                };
            }
        }

        Ok(())
    }
}
