use std::io::{BufWriter, Read, Result as IoResult, Seek, Write};

use bitview_compute::unlinked_tempfile_in;
use bitview_primitives::{TxInIndex, TxOutIndex};
use bitview_error::Result;
use bitview_exit::Exit;
use tracing::info;
use vecdb::{ReadableVec, Stamp, VecIndex, set_page_cache};

use super::{
    Vecs,
    index::{BASE_UNSPENT, encode_base},
};

// Bound working memory to 128 MiB per scratch buffer (+128 MiB PCO flush buffer = 256 MiB peak).
pub(super) const RANGE_LEN: usize = 1 << 24;
/// Minimum outputs below the protected tail to freeze into the PCO `base` prefix (4K outputs =
/// four PCO pages, so both mainnet and regtest exercise `base` + `tail` + `late_spends`).
pub(super) const MIN_OUTPUTS: usize = 4_096;
/// Ceiling on `late_spends` entries before refreezing `base` (~40 MB disk, ~100 MB RAM).
pub(super) const MAX_LATE_SPENDS: usize = 4_000_000;
const RECORD_LEN: usize = size_of::<u64>();

/// Whether a build stopped part way: a partial output range is not a block-level resume point.
pub(super) fn is_incomplete(vecs: &Vecs) -> bool {
    vecs.spending_txin_index.is_bootstrap_incomplete()
}

/// Build an empty inverse index in output order into the frozen PCO `base`. Scratch files are
/// unlinked while open, so cancellation and process termination leave nothing to clean up.
/// Each spend needs one 8-byte scratch record, freed as its range is consumed.
/// `stamp` is written with the last range, under its guard: it says the whole baseline is
/// durable, and a quit between the two would discard a finished build.
pub(super) fn build(
    vecs: &mut Vecs,
    inputs: &impl ReadableVec<TxInIndex, TxOutIndex>,
    input_end: usize,
    output_end: usize,
    stamp: Stamp,
    exit: &Exit,
) -> Result<()> {
    // Persist the empty, unstamped state before replacing any stored ranges,
    // including when rebuilding an existing index after a reset.
    {
        let _lock = exit.lock();
        vecs.spending_txin_index.flush_base()?;
    }
    let range_bits = range_bits(input_end);
    let range_len = 1_usize << range_bits;
    let mask = range_len as u64 - 1;
    let path = vecs.spending_txin_index.db_path();
    let mut ranges = (0..output_end.div_ceil(range_len))
        .map(|_| {
            unlinked_tempfile_in(&path).map(|file| {
                set_page_cache(&file, false);
                BufWriter::with_capacity(256 << 10, file)
            })
        })
        .collect::<IoResult<Vec<_>>>()?;

    info!("Partitioning spent outputs...");
    let mut input = 0_u64;
    inputs.try_for_each_range_at(0, input_end, |output| -> Result<()> {
        if output.is_coinbase() {
            // Once a block: this pass over every input writes nothing that outlives it.
            exit.check()?;
        } else {
            let index = output.to_usize();
            // The baseline's inputs spend only outputs created before its end.
            debug_assert!(index < output_end, "spent output {index} past {output_end}");
            let record = (input << range_bits) | (index as u64 & mask);
            ranges[index >> range_bits].write_all(&record.to_le_bytes())?;
        }
        input += 1;
        Ok(())
    })?;

    let mut records = vec![0; RECORD_LEN * 65_536];
    let mut values = vec![BASE_UNSPENT; range_len.min(output_end)];
    let last = ranges.len() - 1;
    for (range, file) in ranges.into_iter().enumerate() {
        let mut file = file.into_inner().map_err(|error| error.into_error())?;
        // What was written, not the file's own length: one cut short fails to fill the reads.
        let mut remaining = file.stream_position()? as usize;
        file.rewind()?;
        let range_start = range * range_len;
        let len = range_len.min(output_end - range_start);
        values[..len].fill(BASE_UNSPENT);

        // Records retain input order, including last-write-wins for duplicates.
        while remaining > 0 {
            let bytes = remaining.min(records.len());
            file.read_exact(&mut records[..bytes])?;
            for record in records[..bytes].as_chunks::<RECORD_LEN>().0 {
                let record = u64::from_le_bytes(*record);
                let local = (record & mask) as usize;
                let txin = TxInIndex::new(record >> range_bits);
                values[local] = encode_base(range_start + local, txin);
            }
            remaining -= bytes;
        }
        drop(file);

        vecs.spending_txin_index
            .extend_base(values[..len].iter().copied());
        {
            let _lock = exit.lock();
            if range == last {
                vecs.spending_txin_index.finish_base(stamp)?;
            } else {
                vecs.spending_txin_index.flush_base()?;
            }
        }
        exit.check()?;
        info!(
            "Building spent outputs: {:.0}%",
            (range_start + len) as f64 / output_end as f64 * 100.0
        );
    }
    Ok(())
}

// Pack the input index and the offset within its output range into one u64.
// Shrink ranges as input indexes grow so packing never truncates an input index.
fn range_bits(input_end: usize) -> u32 {
    RANGE_LEN
        .ilog2()
        .min((input_end as u64 - 1).leading_zeros())
}
