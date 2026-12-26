//! Copy-on-write containers. Cloning one shares everything; a write copies only the shard or
//! chunk it lands in, and only while a clone still holds it. A publication (a clone) then costs
//! what changed since the last one, not the whole pool, and readers keep lock-free immutable
//! views.

use std::{
    collections::VecDeque,
    hash::{BuildHasher, Hash},
    sync::Arc,
};

use hashbrown::{HashTable, hash_table::Entry};

/// Shards a [`CowMap`] splits into: at 300k entries, about 75 each. Measured at 300k transactions,
/// with 400 changing a cycle, when a shard was a std map: 4,096 shards and 64-element chunks cost
/// the least (2,048 or 8,192 shards, or 256-element chunks, cost more), and publish in ~0.4 ms
/// against 18 copying whole maps.
const SHARD_BITS: u32 = 12;
const SHARDS: usize = 1 << SHARD_BITS;
/// Elements a [`CowVec`] or [`CowQueue`] chunk holds.
const CHUNK: usize = 64;

/// One [`CowMap`] shard: shared by clones until one writes.
type Shard<K, V> = Arc<HashTable<(K, V)>>;

/// A hash map in [`SHARDS`] shards behind `Arc`s. Each operation hashes its key once: middle bits
/// of that hash, its halves folded, pick the shard, whose table keeps the low bits for buckets and
/// the top ones for its tags. A write copies its shard if a clone shares it.
pub struct CowMap<K, V, S> {
    shards: Box<[Shard<K, V>]>,
    hasher: S,
}

impl<K, V, S: Clone> Clone for CowMap<K, V, S> {
    fn clone(&self) -> Self {
        Self {
            shards: self.shards.clone(),
            hasher: self.hasher.clone(),
        }
    }
}

impl<K, V, S: Default> Default for CowMap<K, V, S> {
    fn default() -> Self {
        Self {
            shards: (0..SHARDS).map(|_| Arc::new(HashTable::new())).collect(),
            hasher: S::default(),
        }
    }
}

impl<K: Hash + Eq + Clone, V: Clone, S: BuildHasher> CowMap<K, V, S> {
    /// `key`'s hash and shard.
    fn locate(&self, key: &K) -> (u64, usize) {
        let hash = self.hasher.hash_one(key);
        // The halves folded, then middle bits: a 32-bit hasher's (zero-extended) still spreads.
        (hash, ((hash ^ (hash >> 32)) >> 16) as usize & (SHARDS - 1))
    }

    /// `key`'s hash, shard and value.
    fn lookup(&self, key: &K) -> (u64, usize, Option<&V>) {
        let (hash, shard) = self.locate(key);
        let value = self.shards[shard]
            .find(hash, |(k, _)| k == key)
            .map(|(_, v)| v);
        (hash, shard, value)
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.lookup(key).2
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// Only a present key's shard is copied.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let (hash, shard, value) = self.lookup(key);
        value?;
        Arc::make_mut(&mut self.shards[shard])
            .find_mut(hash, |(k, _)| k == key)
            .map(|(_, v)| v)
    }

    /// `key`'s value, inserted as the default if absent.
    pub fn get_or_insert_default(&mut self, key: K) -> &mut V
    where
        V: Default,
    {
        &mut self
            .entry(&key)
            .or_insert_with(|| (key, V::default()))
            .into_mut()
            .1
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        match self.entry(&key) {
            Entry::Occupied(mut occupied) => {
                Some(std::mem::replace(&mut occupied.get_mut().1, value))
            }
            Entry::Vacant(vacant) => {
                vacant.insert((key, value));
                None
            }
        }
    }

    /// `key`'s slot in its shard, which is copied if shared.
    fn entry(&mut self, key: &K) -> Entry<'_, (K, V)> {
        let (hash, shard) = self.locate(key);
        let hasher = &self.hasher;
        Arc::make_mut(&mut self.shards[shard]).entry(
            hash,
            |(k, _)| k == key,
            |(k, _)| hasher.hash_one(k),
        )
    }

    /// Only a present key's shard is copied.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let (hash, shard, value) = self.lookup(key);
        value?;
        let occupied = Arc::make_mut(&mut self.shards[shard])
            .find_entry(hash, |(k, _)| k == key)
            .ok()?;
        Some(occupied.remove().0.1)
    }

    /// O(shards).
    pub fn len(&self) -> usize {
        self.shards.iter().map(|shard| shard.len()).sum()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.shards
            .iter()
            .flat_map(|shard| shard.iter().map(|(k, v)| (k, v)))
    }
}

/// A vector in [`CHUNK`]-element chunks behind `Arc`s: a write copies its chunk if a clone
/// shares it.
pub struct CowVec<T> {
    chunks: Vec<Arc<Vec<T>>>,
    len: usize,
}

impl<T> Clone for CowVec<T> {
    fn clone(&self) -> Self {
        Self {
            chunks: self.chunks.clone(),
            len: self.len,
        }
    }
}

impl<T> Default for CowVec<T> {
    fn default() -> Self {
        Self {
            chunks: Vec::new(),
            len: 0,
        }
    }
}

impl<T: Clone> CowVec<T> {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        self.chunks.get(index / CHUNK)?.get(index % CHUNK)
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index >= self.len {
            return None;
        }
        Arc::make_mut(&mut self.chunks[index / CHUNK]).get_mut(index % CHUNK)
    }

    pub fn push(&mut self, value: T) {
        if self.len.is_multiple_of(CHUNK) {
            self.chunks.push(Arc::new(Vec::with_capacity(CHUNK)));
        }
        Arc::make_mut(self.chunks.last_mut().expect("a chunk to push into")).push(value);
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        let last = self.chunks.last_mut()?;
        let value = Arc::make_mut(last).pop();
        if last.is_empty() {
            self.chunks.pop();
        }
        self.len -= usize::from(value.is_some());
        value
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.chunks.iter().flat_map(|chunk| chunk.iter())
    }
}

/// An insertion-ordered map with dense positions (`IndexMap`'s `swap_remove` semantics): the
/// entries in a [`CowVec`], their positions in a [`CowMap`].
pub struct CowIndexMap<K, V, S> {
    positions: CowMap<K, u32, S>,
    entries: CowVec<(K, V)>,
}

impl<K: Clone, V: Clone, S: Clone> Clone for CowIndexMap<K, V, S> {
    fn clone(&self) -> Self {
        Self {
            positions: self.positions.clone(),
            entries: self.entries.clone(),
        }
    }
}

impl<K, V, S: Default> Default for CowIndexMap<K, V, S> {
    fn default() -> Self {
        Self {
            positions: CowMap::default(),
            entries: CowVec::default(),
        }
    }
}

impl<K: Hash + Eq + Clone, V: Clone, S: BuildHasher> CowIndexMap<K, V, S> {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let position = *self.positions.get(key)?;
        self.entries.get(position as usize).map(|(_, value)| value)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.positions.contains_key(key)
    }

    /// `key`'s position in dense order.
    pub fn position(&self, key: &K) -> Option<usize> {
        self.positions.get(key).map(|&position| position as usize)
    }

    /// Every key's position in dense order, shared until either side writes.
    pub fn positions(&self) -> &CowMap<K, u32, S> {
        &self.positions
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let position = *self.positions.get(key)?;
        self.entries
            .get_mut(position as usize)
            .map(|(_, value)| value)
    }

    /// The entry at `index` in dense order.
    pub fn get_index(&self, index: usize) -> Option<(&K, &V)> {
        self.entries.get(index).map(|(key, value)| (key, value))
    }

    /// Appends `key`, which must be absent.
    pub fn insert(&mut self, key: K, value: V) {
        let position = u32::try_from(self.entries.len()).expect("positions fit 32 bits");
        let previous = self.positions.insert(key.clone(), position);
        debug_assert!(previous.is_none(), "inserted keys are new");
        self.entries.push((key, value));
    }

    /// Removes `key`, moving the last entry into its place: its position, key and value.
    pub fn swap_remove_full(&mut self, key: &K) -> Option<(usize, K, V)> {
        let position = self.positions.remove(key)? as usize;
        let last = self.entries.pop().expect("a positioned key has an entry");
        if position == self.entries.len() {
            return Some((position, last.0, last.1));
        }
        self.positions.insert(last.0.clone(), position as u32);
        let slot = self.entries.get_mut(position).expect("an earlier position");
        let (key, value) = std::mem::replace(slot, last);
        Some((position, key, value))
    }

    /// `(key, value)` pairs in dense order.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.entries.iter().map(|(key, value)| (key, value))
    }
}

/// A first-in first-out queue in [`CHUNK`]-element chunks behind `Arc`s: pushing copies the
/// back chunk if a clone shares it, popping shares the front one (only an offset moves).
pub struct CowQueue<T> {
    chunks: VecDeque<Arc<Vec<T>>>,
    /// The front chunk's first element still queued.
    head: usize,
    len: usize,
}

impl<T> Clone for CowQueue<T> {
    fn clone(&self) -> Self {
        Self {
            chunks: self.chunks.clone(),
            head: self.head,
            len: self.len,
        }
    }
}

impl<T> Default for CowQueue<T> {
    fn default() -> Self {
        Self {
            chunks: VecDeque::new(),
            head: 0,
            len: 0,
        }
    }
}

impl<T: Clone> CowQueue<T> {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn front(&self) -> Option<&T> {
        self.chunks.front()?.get(self.head)
    }

    pub fn back(&self) -> Option<&T> {
        self.chunks.back()?.last()
    }

    pub fn push_back(&mut self, value: T) {
        if self.chunks.back().is_none_or(|chunk| chunk.len() == CHUNK) {
            self.chunks.push_back(Arc::new(Vec::with_capacity(CHUNK)));
        }
        Arc::make_mut(self.chunks.back_mut().expect("a chunk to push into")).push(value);
        self.len += 1;
    }

    pub fn pop_front(&mut self) -> Option<T> {
        let front = self.chunks.front()?;
        let value = front.get(self.head)?.clone();
        self.head += 1;
        self.len -= 1;
        if self.head == front.len() {
            self.chunks.pop_front();
            self.head = 0;
        }
        Some(value)
    }

    /// Front to back; `.rev()` back to front.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> {
        let head = self.head;
        self.chunks
            .iter()
            .enumerate()
            .flat_map(move |(index, chunk)| chunk[if index == 0 { head } else { 0 }..].iter())
    }

    /// Keeps what `keep` accepts, in order: O(len), the queue rebuilt.
    pub fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) {
        let kept: Vec<T> = self.iter().filter(|value| keep(value)).cloned().collect();
        *self = Self::default();
        for value in kept {
            self.push_back(value);
        }
    }
}
