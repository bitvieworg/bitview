use std::{cmp::Reverse, ops::AddAssign};

use bitview_primitives::{FeeRate, Sats, Timestamp, VSize};
use rustc_hash::FxHashMap;

use super::{
    level::Level,
    varint::{put, put_signed, take, take_signed},
};
use crate::state::TxEntry;

/// The waits a payment that left is told apart by, in seconds: under each, or longer.
const STEPS: [u32; 3] = [600, 1_800, 3_600];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    /// The hour the payment came in, counted from 1970.
    pub hour: u32,
    /// How many of [`STEPS`] it had waited when it left; 0 while it waits.
    pub step: u8,
    pub level: Level,
}

impl Key {
    pub fn waiting(first_seen: Timestamp, rate: FeeRate) -> Self {
        Self { hour: *first_seen / 3_600, step: 0, level: Level::of(rate) }
    }

    pub fn left(first_seen: Timestamp, rate: FeeRate, now: Timestamp) -> Self {
        let waited = now.saturating_sub(*first_seen);
        let step = STEPS.iter().filter(|&&step| waited >= step).count() as u8;
        Self { step, ..Self::waiting(first_seen, rate) }
    }
}

/// What some payments add up to, signed: a difference has both signs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub count: i64,
    pub vsize: i64,
    pub fees: i64,
}

impl Cell {
    const ZERO: Self = Self { count: 0, vsize: 0, fees: 0 };

    pub fn of(vsize: VSize, fee: Sats) -> Self {
        Self { count: 1, vsize: *vsize as i64, fees: *fee as i64 }
    }

    fn times(self, sign: i64) -> Self {
        Self { count: sign * self.count, vsize: sign * self.vsize, fees: sign * self.fees }
    }
}

impl From<&TxEntry> for Cell {
    fn from(entry: &TxEntry) -> Self {
        Self::of(entry.vsize, entry.fee)
    }
}

impl AddAssign for Cell {
    fn add_assign(&mut self, other: Self) {
        self.count += other.count;
        self.vsize += other.vsize;
        self.fees += other.fees;
    }
}

/// Payments summed by the hour they came in and their fee level.
#[derive(Clone, Debug, Default)]
pub struct Table(FxHashMap<Key, Cell>);

impl Table {
    pub fn add(&mut self, key: Key, cell: Cell) {
        *self.0.entry(key).or_default() += cell;
    }

    /// Adds `other` (or takes it away, `sign` -1), whatever its payments had waited.
    pub fn merge(&mut self, other: &Self, sign: i64) {
        for (key, cell) in &other.0 {
            self.add(Key { step: 0, ..*key }, cell.times(sign));
        }
    }

    pub fn total(&self) -> Cell {
        self.0.values().fold(Cell::ZERO, |mut total, cell| {
            total += *cell;
            total
        })
    }

    /// Whether each hour's cells add up to nothing.
    pub fn is_even(&self) -> bool {
        let mut hours = FxHashMap::<u32, Cell>::default();
        for (key, cell) in &self.0 {
            *hours.entry(key.hour).or_default() += *cell;
        }
        hours.values().all(|cell| *cell == Cell::ZERO)
    }

    /// Hours before `hourly_from` under the first of their UTC day.
    pub fn folded(&self, hourly_from: u32) -> Self {
        let mut folded = Self::default();
        for (&key, &cell) in &self.0 {
            let hour = if key.hour < hourly_from { key.hour / 24 * 24 } else { key.hour };
            folded.add(Key { hour, ..key }, cell);
        }
        folded
    }

    /// The cells that hold something: the newest hour first, then by wait and by level.
    pub fn cells(&self) -> Vec<(Key, Cell)> {
        let mut cells: Vec<_> = self
            .0
            .iter()
            .filter(|(_, cell)| **cell != Cell::ZERO)
            .map(|(&key, &cell)| (key, cell))
            .collect();
        cells.sort_unstable_by_key(|(key, _)| (Reverse(key.hour), key.step, key.level));
        cells
    }

    /// `hour`: that of the row's last second, which ages count from.
    pub fn encode(&self, out: &mut Vec<u8>, hour: u32, signed: bool) {
        let cells = self.cells();
        let groups = || cells.chunk_by(|(a, _), (b, _)| (a.hour, a.step) == (b.hour, b.step));
        put(out, groups().count() as u64);
        let mut last = 0;
        for group in groups() {
            let (key, _) = group[0];
            let age = 4 * (i64::from(hour) - i64::from(key.hour)) + i64::from(key.step);
            put_signed(out, age - last);
            last = age;
            put(out, group.len() as u64);
            let mut level = 0;
            for (key, cell) in group {
                put(out, u64::from(key.level.0 - level));
                level = key.level.0;
                for value in [cell.count, cell.vsize, cell.fees] {
                    if signed {
                        put_signed(out, value);
                    } else {
                        debug_assert!(value >= 0, "only moves go both ways");
                        put(out, value as u64);
                    }
                }
            }
        }
    }

    pub fn decode(bytes: &mut &[u8], hour: u32, signed: bool) -> Option<Self> {
        let mut table = Self::default();
        let mut age = 0i64;
        for _ in 0..take(bytes)? {
            age = age.checked_add(take_signed(bytes)?)?;
            let hour = u32::try_from(i64::from(hour) - age.div_euclid(4)).ok()?;
            let step = age.rem_euclid(4) as u8;
            let mut level = 0u16;
            for _ in 0..take(bytes)? {
                level = level.checked_add(u16::try_from(take(bytes)?).ok()?)?;
                let mut value = || if signed { take_signed(bytes) } else { take(bytes)?.try_into().ok() };
                let cell = Cell { count: value()?, vsize: value()?, fees: value()? };
                table.add(Key { hour, step, level: Level(level) }, cell);
            }
        }
        Some(table)
    }
}
