//! The first sync's coins, from memory into the unspent outputs' stores: sorted twice through
//! files, by output number to find each one's transaction, then by key as the stores want them.

use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    time::Instant,
};

use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Lengths, StoreValue, TxIndex};
use rayon::prelude::*;
use tracing::info;
use vecdb::{ReadableVec, VecIndex};

use super::{
    Stores,
    bulk::{TempDirGuard, open_nocache_rw, remove_if_exists, stream_fixed_records},
    coins::Coins,
    deferred_h2i::{SpoolLens, write_spool_lens},
    utxo::{Utxo, UtxoKey},
};
use crate::Vecs;

/// Files a sort goes through: one at a time is in memory, less than the table before it.
const PARTS: usize = 16;
const FILE_BUFFER: usize = 256 << 10;

type Row = (UtxoKey, Utxo);
const KEY_LEN: usize = 10;
const ROW_LEN: usize = 28;
const _: () = assert!(size_of::<Row>() == ROW_LEN && size_of::<UtxoKey>() == KEY_LEN);

struct Parts(Vec<(PathBuf, BufWriter<File>)>);

impl Parts {
    fn create(dir: &Path, name: &str) -> Result<Self> {
        let files = (0..PARTS).map(|part| -> Result<_> {
            let path = dir.join(format!("{name}_{part:02}"));
            let file = open_nocache_rw(&path)?;
            Ok((path, BufWriter::with_capacity(FILE_BUFFER, file)))
        });
        files.collect::<Result<_>>().map(Self)
    }

    fn push(&mut self, part: usize, (key, utxo): Row) -> Result<()> {
        let file = &mut self.0[part].1;
        file.write_all(&key.to_store_bytes())?;
        file.write_all(&utxo.to_store_bytes())?;
        Ok(())
    }

    /// Each part's rows, in order; its file goes once they are read.
    fn read(self) -> Result<impl Iterator<Item = Result<Vec<Row>>>> {
        let mut paths = Vec::with_capacity(PARTS);
        for (path, mut file) in self.0 {
            file.flush()?;
            paths.push(path);
        }
        let mut buffer = vec![0; 1 << 20];
        Ok(paths.into_iter().map(move |path| -> Result<Vec<Row>> {
            let mut rows = Vec::with_capacity(fs::metadata(&path)?.len() as usize / ROW_LEN);
            stream_fixed_records(&path, ROW_LEN, &mut buffer, |row| {
                let (key, utxo) = row.split_at(KEY_LEN);
                rows.push((
                    UtxoKey::from_store_bytes(key.try_into().unwrap()),
                    Utxo::from_store_bytes(utxo.try_into().unwrap()),
                ));
                Ok(())
            })?;
            remove_if_exists(&path)?;
            Ok(rows)
        }))
    }
}

/// Puts `coins`, the unspent outputs of the blocks `lengths` covers, in their stores as all these
/// hold. In the same step the checkpoint comes to these blocks, with the lengths of their address
/// `spools`, and the saved coins go: a stop before it changes nothing.
pub(super) fn store(
    coins: Coins,
    spools: &SpoolLens,
    stores: &Stores,
    vecs: &Vecs,
    lengths: &Lengths,
    exit: &Exit,
) -> Result<()> {
    let start = Instant::now();
    let (dir, utxos) = (stores.stores_dir.as_path(), &stores.utxos);
    let count = coins.len();
    // The name older versions gave it, so that what one of them left behind goes too.
    let tmp = TempDirGuard::create(dir, "cuckoo_drain_tmp")?;

    let per_part = u64::from(lengths.txout_index).div_ceil(PARTS as u64).max(1);
    let mut by_number = Parts::create(tmp.path(), "number")?;
    let mut large = Vec::new();
    // Each shard is freed once written.
    for (s, shard) in coins.0.into_iter().enumerate() {
        exit.check()?;
        for (key, coin) in shard.coins(s) {
            let part = u64::from(coin.txout_index) / per_part;
            // Its transaction comes with the next sort.
            let utxo = Utxo::new(
                TxIndex::ZERO,
                coin.txout_index,
                coin.output_type,
                coin.script.type_index,
                coin.value,
            );
            by_number.push(part as usize, (key, utxo))?;
            if Utxo::is_large(coin.value) {
                large.push((key, coin.value));
            }
        }
    }

    let mut by_key = Parts::create(tmp.path(), "key")?;
    let tx_count = lengths.tx_index.to_usize();
    let mut first_outputs = vecs.transactions.first_txout_index.bounded_cursor_at(0, tx_count);
    let mut next_first = first_outputs.next();
    // The transactions whose first output isn't past the row's.
    let mut begun = 0u32;
    for rows in by_number.read()? {
        exit.check()?;
        let mut rows = rows?;
        rows.par_sort_unstable_by_key(|(_, utxo)| utxo.txout_index());
        for (key, mut utxo) in rows {
            while next_first.is_some_and(|first| first <= utxo.txout_index()) {
                begun += 1;
                next_first = first_outputs.next();
            }
            utxo.set_tx_index(TxIndex::from(begun - 1));
            by_key.push(usize::from(key.to_store_bytes()[0] >> 4), (key, utxo))?;
        }
    }

    let mut entries = utxos.entries.start_bulk_ingestion()?;
    for rows in by_key.read()? {
        exit.check()?;
        let mut rows = rows?;
        rows.par_sort_unstable_by_key(|&(key, _)| key);
        for (key, utxo) in rows {
            entries.write(key, utxo)?;
        }
    }
    large.sort_unstable_by_key(|&(key, _)| key);
    let mut large_values = utxos.large_values.start_bulk_ingestion()?;
    for (key, value) in large {
        large_values.write(key, value)?;
    }

    let _lock = exit.lock();
    entries.finish()?;
    large_values.finish()?;
    write_spool_lens(dir, spools)?;
    stores.checkpoint(lengths)?;
    Coins::forget(dir)?;
    info!("Stored {count} unspent outputs in {:.2?}", start.elapsed());
    Ok(())
}
