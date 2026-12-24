use crate::{
    Amount, Creations, Cursor, Reader, Shared, Spends, State,
    replay::Changes,
    snapshot::Snapshot,
    snapshots::Snapshots,
    util::invalid,
};
use std::{fs, io::Result, path::Path, sync::Arc, thread};

/// Blocks between full snapshots. A restore loads the nearest one and sums the blocks between: at
/// most half this many, or up to all of them past the last snapshot. A history laid out at another
/// interval lays its snapshots out again on its next advance.
pub const SNAPSHOT_INTERVAL: usize = 1_000;

/// Retained snapshots compressed in parallel per batch before one `pages` index write.
/// Sized for 12-core parallelism while bounding transient column buffers (~188 MiB at 980k blocks).
const SNAPSHOT_BATCH: usize = 12;

struct PendingSlot {
    sats: Vec<u64>,
    counts: Vec<u64>,
    hash: [u8; 32],
}

/// Reusable de-interleaved column buffers for snapshots awaiting a parallel compression batch.
#[derive(Default)]
struct PendingBatch {
    slots: Vec<PendingSlot>,
    len: usize,
}
impl PendingBatch {
    fn push(&mut self, state: &State, max_len: usize) {
        if self.len == self.slots.len() {
            self.slots.push(PendingSlot {
                sats: Vec::with_capacity(max_len),
                counts: Vec::with_capacity(max_len),
                hash: [0; 32],
            });
        }
        let slot = &mut self.slots[self.len];
        slot.sats.clear();
        slot.sats.extend_from_slice(state.sats());
        slot.counts.clear();
        slot.counts
            .extend(state.counts().iter().map(|&c| u64::from(c)));
        slot.hash = state.hash();
        self.len += 1;
    }
    fn flush(&mut self, snapshots: &mut Snapshots, versions: (u64, u64)) -> Result<()> {
        if self.len == 0 {
            return Ok(());
        }
        let batch: Vec<_> = self.slots[..self.len]
            .iter()
            .map(|slot| (slot.sats.as_slice(), slot.counts.as_slice(), slot.hash))
            .collect();
        let result = snapshots.retain_batch(&batch, versions);
        self.len = 0;
        result
    }
}

/// A state and the producers' versions it was made from.
type Made = (Arc<State>, (u64, u64));

/// The state of the last publication, shared with the views of its history: a read near the tip
/// copies it instead of replaying the blocks since a full snapshot.
pub type SharedState = Shared<State, (u64, u64)>;

/// Owns full snapshots. Spends and creations remain their sole, separately produced diff columns.
pub struct History {
    snapshots: Snapshots,
    /// The producer's state after its last advance, or a view's as it was opened.
    state: Option<Made>,
    /// The state of the last [`Self::publish`].
    live: SharedState,
}
impl History {
    pub fn open(path: &Path) -> Result<Self> {
        fs::create_dir_all(path)?;
        Ok(Self {
            snapshots: Snapshots::open(&path.join("snapshots"), true)?,
            state: None,
            live: SharedState::default(),
        })
    }
    pub(crate) fn open_reader(path: &Path, live: SharedState) -> Result<Self> {
        Ok(Self {
            snapshots: Snapshots::open(&path.join("snapshots"), false)?,
            state: live.get(),
            live,
        })
    }
    /// The published state, for the views of this history.
    pub fn live(&self) -> SharedState {
        self.live.clone()
    }
    /// Shares the producer's state with the views: called once its blocks are published. Before,
    /// readers are still a block behind it, and need the state shared until then. The producer goes
    /// on in a copy, made here so that no block waits for it.
    pub fn publish(&mut self) {
        if let Some((state, versions)) = &mut self.state {
            self.live.set(Arc::clone(state), *versions);
            *state = Arc::new(state.grown(state.len() + 1));
        }
    }
    /// A reader of the producer's history: through its state, or the newest snapshot the producers
    /// carry when it has none.
    pub fn reader<'a>(
        &'a self,
        spends: &'a Spends,
        creations: &'a Creations,
    ) -> Result<Reader<'a>> {
        let limit = spends.end().min(creations.end());
        let tip = self.tip_within(spends, creations, limit)?;
        let mut end = tip.as_ref().map_or(0, |tip| tip.len);
        let versions = (spends.version(), creations.version());
        for snapshot in self.snapshots.between(end, limit, versions) {
            if let Some(snapshot) = snapshot?
                && Self::matches(&snapshot, spends, creations)?
            {
                end = snapshot.len;
                break;
            }
        }
        Ok(Reader {
            history: self,
            spends,
            creations,
            end,
            tip,
            checked: Default::default(),
        })
    }
    /// A reader through `end` blocks, no more than the producers hold, reading nothing past
    /// them: a rewind may be rewriting the producers' later rows. Snapshots only speed up its
    /// restores.
    pub(crate) fn reader_within<'a>(
        &'a self,
        spends: &'a Spends,
        creations: &'a Creations,
        end: usize,
    ) -> Result<Reader<'a>> {
        let tip = self.tip_within(spends, creations, end)?;
        Ok(Reader {
            history: self,
            spends,
            creations,
            end,
            tip,
            checked: Default::default(),
        })
    }
    /// The state in memory, when the producers carry it within `limit`.
    fn tip_within(
        &self,
        spends: &Spends,
        creations: &Creations,
        limit: usize,
    ) -> Result<Option<Snapshot>> {
        if let Some((state, versions)) = &self.state
            && *versions == (spends.version(), creations.version())
            && state.len() <= limit
            && continues(state.len(), state.hash(), spends, creations)?
        {
            return Ok(Some(Snapshot::live(Arc::clone(state))));
        }
        Ok(None)
    }
    fn matches(snapshot: &Snapshot, spends: &Spends, creations: &Creations) -> Result<bool> {
        continues(snapshot.len, snapshot.hash, spends, creations)
    }
    /// The state of the first `end` blocks, from the nearest snapshot within `limit` blocks and the
    /// blocks between: applied to one at or below `end`, taken back from one above. `tip` is the
    /// validated state of `tip_within`. The blocks are summed on two threads while this one
    /// decompresses the snapshot: neither waits for the other, and a request waits for the longest.
    pub(crate) fn restore(
        &self,
        end: usize,
        limit: usize,
        spends: &Spends,
        created: &Creations,
        tip: Option<&Snapshot>,
    ) -> Result<State> {
        debug_assert!(end <= limit && limit <= spends.end().min(created.end()));
        let versions = (spends.version(), created.version());
        let (under, over) = match tip {
            Some(tip) if tip.len <= end => (Some(tip), None),
            tip => (None, tip),
        };
        let floor = under.map_or(0, |tip| tip.len);
        let retained =
            Self::first_matching(self.snapshots.between(floor, end, versions), spends, created)?;
        let below = retained.as_ref().or(under);
        let replay = end - below.map_or(0, |snapshot| snapshot.len);
        // One above serves only when strictly nearer.
        let bound = limit.min(end + replay.saturating_sub(1));
        let over = over.filter(|tip| tip.len <= bound);
        let ceiling = over.map_or(bound, |tip| tip.len);
        // `between` runs newest first.
        let above = self.snapshots.between(end, ceiling, versions).rev();
        let retained_above = Self::first_matching(above, spends, created)?;
        let base = retained_above.as_ref().or(over).or(below);

        let (len, hash) = base.map_or((0, [0; 32]), |base| (base.len, base.hash));
        let (first, last) = (len.min(end), len.max(end));
        let middle = first.midpoint(last);
        let (columns, older, newer) = thread::scope(|scope| {
            let older = scope.spawn(|| Changes::read(first..middle, end, spends, created));
            let newer = scope.spawn(|| Changes::read(middle..last, end, spends, created));
            // With room for some three months of blocks: a full state takes twice its room at the next.
            let room = end + end / 64;
            let columns = base.map_or_else(|| Ok(Default::default()), |base| base.columns(room));
            (columns, older.join().unwrap(), newer.join().unwrap())
        });
        let ((mut sats, mut counts), older, newer) = (columns?, older?, newer?);
        let (from, to) = if len > end {
            (newer.hash, older.parent)
        } else {
            (older.parent, newer.hash)
        };
        // A rewind racing this read can hand it blocks of two chains.
        if from != hash || older.hash != newer.parent {
            return Err(invalid("snapshot does not continue the producer chain"));
        }
        sats.resize(end, 0);
        counts.resize(end, 0);
        older.add_to(&mut sats, &mut counts);
        newer.add_to(&mut sats, &mut counts);
        State::new(sats, counts, to)
    }
    /// Where the snapshots through `start` stop being one per [`SNAPSHOT_INTERVAL`]: `start` when
    /// none is missing, else where the next [`Self::advance`] replays from to lay them out again.
    pub fn laid_out_through(&self, start: usize) -> usize {
        self.snapshots.laid_out_through(SNAPSHOT_INTERVAL, start)
    }
    pub fn advance(
        &mut self,
        start: usize,
        end: usize,
        spends: &Spends,
        created: &Creations,
        mut visit: impl FnMut(usize, Amount) -> Result<()>,
    ) -> Result<()> {
        // Taken while it advances: a failed update leaves none.
        let state = self.state.take();
        if start > end || end > spends.end().min(created.end()) {
            return Err(invalid("invalid origin range"));
        }
        let versions = (spends.version(), created.version());
        // Snapshots missing below `start` (another interval's layout, or a relayout cut short) are
        // laid out again by a replay from the last one in place. `visit` sees every block replayed,
        // so a caller skips the rows below `start` and can stop a long relayout. The replay rewrites
        // snapshots below open views' ceilings, so it runs before any reader opens a view: the first
        // advance after the interval changes is bitview's bootstrap, before it serves.
        let from = self.laid_out_through(start);
        let warm = state.filter(|(state, made)| {
            *made == versions
                && state.len() == from
                && continues(from, state.hash(), spends, created).is_ok_and(|ok| ok)
        });
        let mut state = match warm {
            // The producer's alone since `publish`: nothing is copied.
            Some((state, _)) => Arc::unwrap_or_clone(state),
            None => self.restore(from, from, spends, created, None)?,
        };
        self.snapshots.truncate(from)?;
        debug_assert!(
            from == 0
                || !from.is_multiple_of(SNAPSHOT_INTERVAL)
                || self.snapshots.last_height() == Some(from)
        );
        let mut pending = PendingBatch::default();
        let replayed = (|| -> Result<()> {
            let mut cursor = Cursor::new(&mut state, end, spends, created)?;
            while let Some((_, state)) = cursor.advance()? {
                visit(state.len() - 1, state.total())?;
                if state.len().is_multiple_of(SNAPSHOT_INTERVAL) {
                    pending.push(state, end);
                    if pending.len == SNAPSHOT_BATCH {
                        pending.flush(&mut self.snapshots, versions)?;
                    }
                }
            }
            Ok(())
        })();
        let flushed = pending.flush(&mut self.snapshots, versions);
        // The failed write first: the replay may only have been stopped.
        flushed?;
        replayed?;
        self.state = Some((Arc::new(state), versions));
        Ok(())
    }
    /// Drops the snapshots past `len`, as a history laid out at another interval lacks some.
    #[cfg(test)]
    pub(crate) fn drop_snapshots_past(&mut self, len: usize) -> Result<()> {
        self.snapshots.truncate(len)
    }
    #[cfg(test)]
    pub(crate) fn snapshot_heights(&self) -> Vec<usize> {
        self.snapshots.heights()
    }
    /// The first of `snapshots` on the producers' chain.
    fn first_matching(
        snapshots: impl Iterator<Item = Result<Option<Snapshot>>>,
        spends: &Spends,
        created: &Creations,
    ) -> Result<Option<Snapshot>> {
        for snapshot in snapshots {
            if let Some(snapshot) = snapshot?
                && Self::matches(&snapshot, spends, created)?
            {
                return Ok(Some(snapshot));
            }
        }
        Ok(None)
    }
}
/// The hash the first `len` blocks end in, zeros before genesis.
pub(crate) fn hash_at(len: usize, spends: &Spends, creations: &Creations) -> Result<[u8; 32]> {
    let Some(last) = len.checked_sub(1) else {
        return Ok([0; 32]);
    };
    let hash = spends.hash(last)?;
    if creations.hash(last)? != hash {
        return Err(invalid("origin producer chain mismatch"));
    }
    Ok(hash)
}
/// Whether the state of `len` blocks ending in `hash` is a prefix of both producers' chain.
pub(crate) fn continues(
    len: usize,
    hash: [u8; 32],
    spends: &Spends,
    creations: &Creations,
) -> Result<bool> {
    Ok(len == 0 || spends.hash(len - 1)? == hash && creations.hash(len - 1)? == hash)
}
