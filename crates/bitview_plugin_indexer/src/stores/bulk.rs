use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufWriter, Read, Write},
    os::unix::fs::FileExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
    time::Instant,
};

use bitview_primitives::{AddrTypeId, BlockHashPrefix, ByAddrType, TxOutIndex, TypeIndex};
use brk_error::{Error, OptionData, Result};
use brk_exit::Exit;
use brk_store::set_nocache;
use brk_types::{Height, OutPoint, OutputType, StoreValue, TxIndex, TxidPrefix, Unit, Vout};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use tracing::info;
use vecdb::{ReadableVec, VecIndex};

use super::{
    AddrIndexOutPoint, AddrIndexTxIndex, Stores, UtxoKey,
    dense_a2t::{DenseA2t, DenseA2tWriter},
    radix_txid::{self, RadixTxid, RadixTxidWriter},
};
use crate::{Lengths, Vecs, constants::overwritten_tx_index};

/// Radix bucket count for `txid_prefix_to_tx_index` (top 5 bits of BE key -> ~525 MB/bucket on mainnet).
const TXID_BUCKETS: usize = 32;
/// `a2t` stripe width: 2^23 = 8,388,608 addresses per stripe (~150-450 MB/stripe on mainnet).
const A2T_STRIPE_SHIFT: u32 = 23;
/// Entries buffered per `(addr_type, stripe)` before flushing one 64 KiB chunk to spool.
const A2T_CHUNK_ENTRIES: usize = 8_192;
/// Check `exit.is_shutting_down()` every N records during long scans.
const EXIT_CHECK_MASK: usize = (1 << 18) - 1;

pub(super) struct TempDirGuard(PathBuf);

impl TempDirGuard {
    pub(super) fn create(parent: &Path, name: &str) -> Result<Self> {
        let dir = parent.join(name);
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn open_nocache_rw(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    set_nocache(&file);
    Ok(file)
}

pub(super) fn open_nocache_read(path: &Path) -> io::Result<File> {
    let file = File::open(path)?;
    set_nocache(&file);
    Ok(file)
}

pub(super) fn stream_fixed_records(
    path: &Path,
    rec_size: usize,
    buf: &mut [u8],
    mut on_rec: impl FnMut(&[u8]) -> io::Result<()>,
) -> io::Result<()> {
    let mut file = open_nocache_read(path)?;
    let mut remaining = file.metadata()?.len() as usize;
    debug_assert_eq!(remaining % rec_size, 0);
    let step = (buf.len() / rec_size) * rec_size;
    debug_assert!(step > 0);
    while remaining > 0 {
        let to_read = remaining.min(step);
        file.read_exact(&mut buf[..to_read])?;
        for rec in buf[..to_read].chunks_exact(rec_size) {
            on_rec(rec)?;
        }
        remaining -= to_read;
    }
    Ok(())
}

pub(super) fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

pub(super) fn frozen_height(height: usize) -> usize {
    height.saturating_sub(crate::constants::RECHECKED_BLOCKS)
}

fn frozen_tx_boundary(vecs: &Vecs, lengths: &Lengths) -> Result<u32> {
    let tx_count = lengths.tx_index.to_usize();
    let frozen_h = frozen_height(lengths.height.to_usize());
    if frozen_h == 0 {
        return Ok(0);
    }
    let tx_end = vecs
        .transactions
        .first_tx_index
        .collect_one_at(frozen_h)
        .data()?
        .to_usize()
        .min(tx_count);
    Ok(tx_end as u32)
}

fn check_sorted_unique(entries: &[(u64, u32)]) -> Result<()> {
    if cfg!(debug_assertions) {
        for pair in entries.windows(2) {
            if pair[0].0 == pair[1].0 {
                return Err(Error::Internal("Txid prefix collision"));
            }
        }
    }
    Ok(())
}

struct SpoolMeta {
    next_offset: u64,
    stripes: Vec<Vec<(u64, u32)>>,
}

struct AddrTxSpool {
    path: PathBuf,
    file: File,
    meta: Mutex<SpoolMeta>,
}

impl AddrTxSpool {
    fn create(path: PathBuf, num_stripes: usize) -> io::Result<Self> {
        let file = open_nocache_rw(&path)?;
        Ok(Self {
            path,
            file,
            meta: Mutex::new(SpoolMeta {
                next_offset: 0,
                stripes: vec![Vec::new(); num_stripes],
            }),
        })
    }

    fn append_chunk(&self, stripe: usize, entries: &[u64]) -> io::Result<()> {
        if entries.is_empty() {
            return Ok(());
        }
        let byte_len = std::mem::size_of_val(entries);
        let mut bytes = Vec::with_capacity(byte_len);
        for &v in entries {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        let offset = {
            let mut meta = self.meta.lock().unwrap();
            let offset = meta.next_offset;
            meta.next_offset = offset + byte_len as u64;
            meta.stripes[stripe].push((offset, byte_len as u32));
            offset
        };
        self.file.write_all_at(&bytes, offset)
    }

    fn read_stripe(&self, stripe: usize, out: &mut Vec<u64>, raw: &mut Vec<u8>) -> io::Result<()> {
        out.clear();
        let chunks = {
            let meta = self.meta.lock().unwrap();
            meta.stripes[stripe].clone()
        };
        let total_bytes: usize = chunks.iter().map(|&(_, len)| len as usize).sum();
        out.reserve(total_bytes / size_of::<u64>());
        for (offset, byte_len) in chunks {
            let byte_len = byte_len as usize;
            raw.resize(byte_len, 0);
            self.file.read_exact_at(raw, offset)?;
            for &chunk in raw.as_chunks::<8>().0 {
                out.push(u64::from_le_bytes(chunk));
            }
        }
        Ok(())
    }

    fn remove_file(self) {
        let path = self.path;
        drop(self.file);
        let _ = fs::remove_file(path);
    }
}

struct ThreadBuffers {
    stripes: ByAddrType<Vec<Vec<u64>>>,
}

impl ThreadBuffers {
    fn new(stripe_counts: &ByAddrType<usize>) -> Self {
        Self {
            stripes: ByAddrType::from_fn(|id| {
                let n = *id.select(stripe_counts);
                (0..n).map(|_| Vec::new()).collect()
            }),
        }
    }

    fn push(
        &mut self,
        spools: &ByAddrType<AddrTxSpool>,
        addr_type: OutputType,
        addr_index: u32,
        tx_index: u32,
    ) -> io::Result<()> {
        let stripe = (addr_index >> A2T_STRIPE_SHIFT) as usize;
        let buf = &mut self.stripes.get_mut(addr_type).unwrap()[stripe];
        buf.push((u64::from(addr_index) << 32) | u64::from(tx_index));
        if buf.len() >= A2T_CHUNK_ENTRIES {
            spools.get(addr_type).unwrap().append_chunk(stripe, buf)?;
            buf.clear();
        }
        Ok(())
    }

    fn flush_all(mut self, spools: &ByAddrType<AddrTxSpool>) -> io::Result<()> {
        for &id in AddrTypeId::ALL {
            let spool = id.select(spools);
            for (stripe, buf) in id.select_mut(&mut self.stripes).iter_mut().enumerate() {
                if !buf.is_empty() {
                    spool.append_chunk(stripe, buf)?;
                    buf.clear();
                }
            }
        }
        Ok(())
    }
}

impl Stores {
    /// Builds all 18 write-only serving stores (`blockhash`, `txid`, `a2u0..7`, `a2t0..7`) in
    /// sorted direct-to-bottom-level bulk ingestions + static frozen tables from `vecs` + `utxos`
    /// at `lengths`. Returns `Ok(true)` when all 18 stores are built and published, or `Ok(false)`
    /// if `exit` triggered before completion (leaving `serving_deferred` set so the next run finishes).
    pub(crate) fn bulk_build_serving(
        &mut self,
        vecs: &Vecs,
        lengths: &Lengths,
        exit: &Exit,
    ) -> Result<bool> {
        let total = Instant::now();
        let tmp = TempDirGuard::create(&self.stores_dir, "bulk_tmp")?;
        let frozen_tx_end = frozen_tx_boundary(vecs, lengths)?;

        if exit.is_shutting_down() {
            return Ok(false);
        }
        self.build_blockhashes(vecs, lengths, exit)?;

        if exit.is_shutting_down() {
            return Ok(false);
        }
        if !self.build_txids(vecs, lengths, frozen_tx_end, tmp.path(), exit)? {
            return Ok(false);
        }

        if exit.is_shutting_down() {
            return Ok(false);
        }
        if !self.build_addr_unspent(vecs, lengths, exit)? {
            return Ok(false);
        }

        if exit.is_shutting_down() {
            return Ok(false);
        }
        if !self.build_addr_txs(vecs, lengths, frozen_tx_end, tmp.path(), exit)? {
            return Ok(false);
        }

        info!(
            "Bulk-built all 18 serving stores at height {} in {:.2?}",
            lengths.height,
            total.elapsed()
        );
        Ok(true)
    }

    fn build_blockhashes(&self, vecs: &Vecs, lengths: &Lengths, exit: &Exit) -> Result<()> {
        let t = Instant::now();
        let height_count = lengths.height.to_usize();
        let mut entries = Vec::with_capacity(height_count);
        let mut h: u32 = 0;
        vecs.blocks
            .blockhash
            .for_each_range_at(0, height_count, |hash| {
                entries.push((BlockHashPrefix::from(&hash), Height::from(h)));
                h += 1;
            });
        entries.sort_unstable_by_key(|&(k, _)| k);
        if cfg!(debug_assertions) {
            for pair in entries.windows(2) {
                if pair[0].0 == pair[1].0 {
                    return Err(Error::Internal("BlockHash prefix collision"));
                }
            }
        }
        let mut ing = self.blockhash_prefix_to_height.start_bulk_ingestion()?;
        for (k, height) in entries {
            ing.write(k, height)?;
        }
        {
            let _lock = exit.lock();
            ing.finish()?;
        }
        info!(
            "Bulk-built blockhash_prefix_to_height ({height_count} rows) in {:.2?}",
            t.elapsed()
        );
        Ok(())
    }

    fn build_txids(
        &self,
        vecs: &Vecs,
        lengths: &Lengths,
        frozen_tx_end: u32,
        tmp_dir: &Path,
        exit: &Exit,
    ) -> Result<bool> {
        let t = Instant::now();
        let tx_count = lengths.tx_index.to_usize();
        let frozen_count = frozen_tx_end as usize;

        let bucket_paths: Vec<PathBuf> = if frozen_count > 0 {
            (0..TXID_BUCKETS)
                .map(|b| tmp_dir.join(format!("txid_{b:02}.bin")))
                .collect()
        } else {
            Vec::new()
        };
        let mut writers: Vec<BufWriter<File>> = bucket_paths
            .iter()
            .map(|p| open_nocache_rw(p).map(|f| BufWriter::with_capacity(256 * 1024, f)))
            .collect::<io::Result<_>>()?;
        let mut live_entries = Vec::with_capacity(tx_count - frozen_count);

        let mut tx_idx: u32 = 0;
        let mut write_err: Option<io::Error> = None;
        let mut aborted = false;
        let mut rec = [0u8; 12];
        vecs.transactions
            .txid
            .for_each_range_at(0, tx_count, |txid| {
                if write_err.is_some() || aborted {
                    return;
                }
                if (tx_idx as usize) & EXIT_CHECK_MASK == 0 && exit.is_shutting_down() {
                    aborted = true;
                    return;
                }
                let ti = TxIndex::from(tx_idx);
                if overwritten_tx_index(ti).is_none() {
                    let key = u64::from_be_bytes(TxidPrefix::from(&txid).to_store_bytes());
                    if tx_idx < frozen_tx_end {
                        rec[..8].copy_from_slice(&key.to_le_bytes());
                        rec[8..12].copy_from_slice(&tx_idx.to_le_bytes());
                        let bucket = (key >> 59) as usize;
                        if let Err(e) = writers[bucket].write_all(&rec) {
                            write_err = Some(e);
                        }
                    } else {
                        live_entries.push((key, tx_idx));
                    }
                }
                tx_idx += 1;
            });
        if let Some(e) = write_err {
            return Err(e.into());
        }
        if aborted {
            return Ok(false);
        }
        for w in &mut writers {
            w.flush()?;
        }
        drop(writers);

        let frozen_radix = if frozen_count > 0 {
            let bucket_bits = if frozen_count >= radix_txid::RADIX24_THRESHOLD {
                24
            } else {
                16
            };
            let mut writer = RadixTxidWriter::create(&self.stores_dir, frozen_tx_end, bucket_bits)?;
            let mut entries: Vec<(u64, u32)> = Vec::new();
            let mut read_buf = vec![0u8; 1024 * 1024];
            for path in &bucket_paths {
                if exit.is_shutting_down() {
                    return Ok(false);
                }
                let len = fs::metadata(path)?.len() as usize;
                entries.clear();
                entries.reserve(len / 12);
                stream_fixed_records(path, 12, &mut read_buf, |chunk| {
                    let k = u64::from_le_bytes(chunk[..8].try_into().unwrap());
                    let ti = u32::from_le_bytes(chunk[8..12].try_into().unwrap());
                    entries.push((k, ti));
                    Ok(())
                })?;
                remove_if_exists(path)?;
                entries.par_sort_unstable_by_key(|&(k, _)| k);
                check_sorted_unique(&entries)?;
                writer.write_sorted_chunk(&entries)?;
            }
            let radix = {
                let _lock = exit.lock();
                let radix = Arc::new(writer.finish()?);
                self.frozen_txids.store(Some(Arc::clone(&radix)));
                radix
            };
            Some((radix, bucket_bits))
        } else {
            let _lock = exit.lock();
            self.frozen_txids.store(None);
            remove_if_exists(&RadixTxid::path_in(&self.stores_dir))?;
            None
        };

        if exit.is_shutting_down() {
            return Ok(false);
        }
        live_entries.par_sort_unstable_by_key(|&(k, _)| k);
        check_sorted_unique(&live_entries)?;
        if cfg!(debug_assertions)
            && let Some((radix, _)) = frozen_radix.as_ref()
        {
            for &(k, _) in &live_entries {
                if radix
                    .get(&TxidPrefix::from_store_bytes(k.to_be_bytes()))?
                    .is_some()
                {
                    return Err(Error::Internal("Txid prefix collision"));
                }
            }
        }

        let mut ing = self.txid_prefix_to_tx_index.start_bulk_ingestion()?;
        for (k, ti) in live_entries {
            ing.write(
                TxidPrefix::from_store_bytes(k.to_be_bytes()),
                TxIndex::from(ti),
            )?;
        }
        {
            let _lock = exit.lock();
            ing.finish()?;
        }

        match frozen_radix {
            Some((_, bucket_bits)) => info!(
                "Bulk-built txid_frozen ({frozen_count} frozen, {} live, radix-{bucket_bits}) in {:.2?}",
                tx_count - frozen_count,
                t.elapsed()
            ),
            None => info!(
                "Bulk-built txid_prefix_to_tx_index ({tx_count} txs, live-only) in {:.2?}",
                t.elapsed()
            ),
        }
        Ok(true)
    }

    fn build_addr_unspent(&self, vecs: &Vecs, lengths: &Lengths, exit: &Exit) -> Result<bool> {
        let t = Instant::now();
        let tx_count = lengths.tx_index.to_usize();
        let txout_end = lengths.txout_index.to_usize();

        // Collect the tiny set of transactions (if any) with > 65,535 outputs; all others encode
        // their exact vout directly in `UtxoKey::low_vout()`.
        let mut big_txs: FxHashMap<TxIndex, TxOutIndex> = FxHashMap::default();
        let mut prev_first: Option<usize> = None;
        let mut prev_tx: u32 = 0;
        vecs.transactions
            .first_txout_index
            .for_each_range_at(0, tx_count, |first| {
                let cur = first.to_usize();
                if let Some(p) = prev_first {
                    if cur - p > usize::from(u16::MAX) {
                        big_txs.insert(TxIndex::from(prev_tx), TxOutIndex::from(p));
                    }
                    prev_tx += 1;
                }
                prev_first = Some(cur);
            });
        if let Some(p) = prev_first
            && txout_end - p > usize::from(u16::MAX)
        {
            big_txs.insert(TxIndex::from(prev_tx), TxOutIndex::from(p));
        }

        let mut buckets: ByAddrType<Vec<(u32, u32, u32)>> = ByAddrType::default();
        let mut live = 0usize;
        for item in self.utxos.entries.range::<UtxoKey>(..) {
            if (live & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
                return Ok(false);
            }
            let (key, utxo) = item?;
            let output_type = utxo.output_type();
            if !output_type.is_addr() {
                continue;
            }
            let tx_index = utxo.tx_index();
            let vout = if let Some(&first) = big_txs.get(&tx_index) {
                (utxo.txout_index().to_usize() - first.to_usize()) as u32
            } else {
                key.low_vout()
            };
            buckets
                .get_mut(output_type)
                .unwrap()
                .push((u32::from(utxo.type_index()), u32::from(tx_index), vout));
            live += 1;
        }

        for &id in AddrTypeId::ALL {
            if exit.is_shutting_down() {
                return Ok(false);
            }
            let mut bucket = std::mem::take(id.select_mut(&mut buckets));
            bucket.par_sort_unstable();
            let mut ing = id
                .select(&self.addr_type_to_addr_index_and_unspent_outpoint)
                .start_bulk_ingestion()?;
            for (addr_idx, tx_idx, vout) in bucket {
                ing.write(
                    AddrIndexOutPoint::from((
                        TypeIndex::from(addr_idx),
                        OutPoint::new(TxIndex::from(tx_idx), Vout::from(vout)),
                    )),
                    Unit,
                )?;
            }
            let _lock = exit.lock();
            ing.finish()?;
        }

        info!(
            "Bulk-built a2u0..7 ({live} live address UTXOs) in {:.2?}",
            t.elapsed()
        );
        Ok(true)
    }

    fn build_addr_txs(
        &self,
        vecs: &Vecs,
        lengths: &Lengths,
        frozen_tx_end: u32,
        tmp_dir: &Path,
        exit: &Exit,
    ) -> Result<bool> {
        let t = Instant::now();
        let tx_count = lengths.tx_index.to_usize();
        let txout_end = lengths.txout_index.to_usize();
        let txin_end = lengths.txin_index.to_usize();

        let stripe_counts = ByAddrType::from_fn(|id| {
            (u32::from(lengths.to_type_index(id.output_type())) as usize)
                .div_ceil(1usize << A2T_STRIPE_SHIFT)
                .max(1)
        });
        let spools = ByAddrType::try_from_fn(|id| {
            let n = *id.select(&stripe_counts);
            AddrTxSpool::create(tmp_dir.join(format!("a2t_{}.spool", id as usize)), n)
        })?;

        let completed = thread::scope(|s| -> Result<bool> {
            const PHASE1_WORKERS: usize = 4;
            let worker_count = if tx_count >= 100_000 { PHASE1_WORKERS } else { 1 };
            let tx_step = tx_count.div_ceil(worker_count).max(1);

            let mut out_handles = Vec::with_capacity(worker_count);
            let mut in_handles = Vec::with_capacity(worker_count);

            for w in 0..worker_count {
                let tx_start = w * tx_step;
                if tx_start >= tx_count {
                    break;
                }
                let tx_end = ((w + 1) * tx_step).min(tx_count);
                let out_end = if tx_end < tx_count {
                    vecs.transactions
                        .first_txout_index
                        .collect_one_at(tx_end)
                        .map_or(txout_end, |v| v.to_usize())
                } else {
                    txout_end
                };
                let in_start = vecs
                    .transactions
                    .first_txin_index
                    .collect_one_at(tx_start)
                    .map_or(0, |v| v.to_usize());
                let in_end = if tx_end < tx_count {
                    vecs.transactions
                        .first_txin_index
                        .collect_one_at(tx_end)
                        .map_or(txin_end, |v| v.to_usize())
                } else {
                    txin_end
                };

                let spools_ref = &spools;
                let stripe_counts_ref = &stripe_counts;
                out_handles.push(s.spawn(move || -> Result<bool> {
                    let mut bufs = ThreadBuffers::new(stripe_counts_ref);
                    let mut first_cur = vecs
                        .transactions
                        .first_txout_index
                        .bounded_cursor_at(tx_start, tx_end);
                    let otype_reader = vecs.outputs.output_type.reader();
                    let tidx_reader = vecs.outputs.type_index.reader();
                    let mut tx_addrs: Vec<(OutputType, u32)> = Vec::with_capacity(16);

                    let mut next_start = first_cur.next().map_or(out_end, |v| v.to_usize());
                    for tx_i in tx_start..tx_end {
                        if (tx_i & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
                            return Ok(false);
                        }
                        let start = next_start;
                        let end = if tx_i + 1 < tx_end {
                            let e = first_cur.next().map_or(out_end, |v| v.to_usize());
                            next_start = e;
                            e
                        } else {
                            out_end
                        };
                        tx_addrs.clear();
                        for o in start..end {
                            let ot = otype_reader.get_at(o);
                            if ot.is_addr() {
                                tx_addrs.push((ot, u32::from(tidx_reader.get_at(o))));
                            }
                        }
                        if tx_addrs.len() > 1 {
                            tx_addrs.sort_unstable();
                            tx_addrs.dedup();
                        }
                        let tx_u32 = tx_i as u32;
                        for &(ot, ai) in &tx_addrs {
                            bufs.push(spools_ref, ot, ai, tx_u32)?;
                        }
                    }
                    bufs.flush_all(spools_ref)?;
                    Ok(true)
                }));

                in_handles.push(s.spawn(move || -> Result<bool> {
                    if in_start >= in_end {
                        return Ok(true);
                    }
                    let mut bufs = ThreadBuffers::new(stripe_counts_ref);
                    let mut tx_cur = vecs.inputs.tx_index.bounded_cursor_at(in_start, in_end);
                    let mut ot_cur = vecs.inputs.output_type.bounded_cursor_at(in_start, in_end);
                    let mut ti_cur = vecs.inputs.type_index.bounded_cursor_at(in_start, in_end);
                    let mut tx_addrs: Vec<(OutputType, u32)> = Vec::with_capacity(16);
                    let mut cur_tx: Option<u32> = None;

                    for i in in_start..in_end {
                        if (i & EXIT_CHECK_MASK) == 0 && exit.is_shutting_down() {
                            return Ok(false);
                        }
                        let ot = ot_cur.get(i).data()?;
                        if !ot.is_addr() {
                            continue;
                        }
                        let tx = u32::from(tx_cur.get(i).data()?);
                        let ai = u32::from(ti_cur.get(i).data()?);
                        if cur_tx != Some(tx) {
                            if let Some(prev) = cur_tx {
                                if tx_addrs.len() > 1 {
                                    tx_addrs.sort_unstable();
                                    tx_addrs.dedup();
                                }
                                for &(prev_ot, prev_ai) in &tx_addrs {
                                    bufs.push(spools_ref, prev_ot, prev_ai, prev)?;
                                }
                                tx_addrs.clear();
                            }
                            cur_tx = Some(tx);
                        }
                        tx_addrs.push((ot, ai));
                    }
                    if let Some(prev) = cur_tx {
                        if tx_addrs.len() > 1 {
                            tx_addrs.sort_unstable();
                            tx_addrs.dedup();
                        }
                        for &(prev_ot, prev_ai) in &tx_addrs {
                            bufs.push(spools_ref, prev_ot, prev_ai, prev)?;
                        }
                    }
                    bufs.flush_all(spools_ref)?;
                    Ok(true)
                }));
            }

            let mut all_ok = true;
            for h in out_handles {
                all_ok &= h.join().unwrap()?;
            }
            for h in in_handles {
                all_ok &= h.join().unwrap()?;
            }
            Ok(all_ok)
        })?;

        if !completed {
            return Ok(false);
        }

        let mut entries: Vec<u64> = Vec::new();
        let mut raw: Vec<u8> = Vec::new();
        for (id, (_, spool)) in AddrTypeId::ALL.iter().copied().zip(spools.into_iter()) {
            let num_stripes = *id.select(&stripe_counts);
            let total_addrs = u32::from(lengths.to_type_index(id.output_type())) as usize;
            let mut ing = id
                .select(&self.addr_type_to_addr_index_and_tx_index)
                .start_bulk_ingestion()?;
            if frozen_tx_end == 0 || total_addrs == 0 {
                for stripe in 0..num_stripes {
                    if exit.is_shutting_down() {
                        spool.remove_file();
                        return Ok(false);
                    }
                    spool.read_stripe(stripe, &mut entries, &mut raw)?;
                    if entries.is_empty() {
                        continue;
                    }
                    entries.par_sort_unstable();
                    entries.dedup();
                    for &v in &entries {
                        ing.write(
                            AddrIndexTxIndex::from((
                                TypeIndex::from((v >> 32) as u32),
                                TxIndex::from(v as u32),
                            )),
                            Unit,
                        )?;
                    }
                }
                let _lock = exit.lock();
                id.select(&self.frozen_a2t).store(None);
                remove_if_exists(&DenseA2t::path_in(&self.stores_dir, id))?;
                ing.finish()?;
            } else {
                let mut writer = DenseA2tWriter::create(
                    &self.stores_dir,
                    id,
                    frozen_tx_end,
                    total_addrs as u32,
                )?;
                let stripe_width = 1usize << A2T_STRIPE_SHIFT;
                for stripe in 0..num_stripes {
                    if exit.is_shutting_down() {
                        spool.remove_file();
                        return Ok(false);
                    }
                    spool.read_stripe(stripe, &mut entries, &mut raw)?;
                    if !entries.is_empty() {
                        entries.par_sort_unstable();
                        entries.dedup();
                    }
                    let stripe_start = stripe * stripe_width;
                    let stripe_end = (stripe + 1) * stripe_width;
                    writer.write_stripe(stripe_start, stripe_end, &entries, &mut ing)?;
                }
                let _lock = exit.lock();
                let dense = Arc::new(writer.finish()?);
                id.select(&self.frozen_a2t).store(Some(dense));
                ing.finish()?;
            }
            spool.remove_file();
        }

        info!("Bulk-built a2t0..7 in {:.2?}", t.elapsed());
        Ok(true)
    }
}
