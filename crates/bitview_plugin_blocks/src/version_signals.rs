use std::ops::Range;

use bitview_compute::{Inputs, write_locked};
use bitview_plugin_indexer::Indexer;
use bitview_primitives::{Count, VersionSignal};
use bitview_traversable::Traversable;
use bitview_vecs::{CumulativeRolling, IndexSources, LazyWindowStartVec, shapes::Windows};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_primitives::{Height, Version};
use vecdb::{AnyVec, Database, ReadableVec, Rw, StorageMode, VecIndex};

/// One value for each signal, under its key in the series tree.
macro_rules! signals {
    ($($name:ident, $of:literal, $word:literal opens $opens:ident { $($key:ident: $signal:ident($number:literal),)+ })+) => {$(
        #[derive(Traversable)]
        #[traversable(choice = $of, opens = $opens)]
        struct $name<T> {
            $(#[traversable(choice = concat!($word, $number))] $key: T,)+
        }

        impl<T> $name<T> {
            fn try_from_fn(create: impl Fn(VersionSignal) -> Result<T>) -> Result<Self> {
                Ok(Self { $($key: create(VersionSignal::$signal($number))?,)+ })
            }

            fn iter_mut(&mut self) -> impl Iterator<Item = (VersionSignal, &mut T)> {
                [$((VersionSignal::$signal($number), &mut self.$key),)+].into_iter()
            }
        }
    )+};
}

signals! {
    VersionBits, "Bit", "bit " opens bit4 {
        bit0: Bit(0),
        bit1: Bit(1),
        bit2: Bit(2),
        bit3: Bit(3),
        bit4: Bit(4),
        bit5: Bit(5),
        bit6: Bit(6),
        bit7: Bit(7),
        bit8: Bit(8),
        bit9: Bit(9),
        bit10: Bit(10),
        bit11: Bit(11),
        bit12: Bit(12),
    }
    VersionNumbers, "This version or higher", "version " opens v2 {
        v2: Version(2),
        v3: Version(3),
        v4: Version(4),
    }
}

#[derive(Traversable)]
pub struct VersionSignals<M: StorageMode = Rw> {
    /// Blocks with a bit set in a BIP-9 version: the top three version bits are 001 and the bit
    /// is 1. Bits 0 to 12 only, since BIP-320 leaves 13 to 28 to version rolling. A bit means
    /// what the deployment using it at the time says: `GET /api/deployments` lists them.
    #[traversable(rename = "version_bits", lead = "Version bits: blocks with this bit set, which is how miners say they are ready for a change to Bitcoin's rules (BIP-9).")]
    bits: VersionBits<CumulativeRolling<Count, M>>,
    /// Blocks whose version, read as a signed integer, is the number or more: how Bitcoin Core's
    /// `IsSuperMajority` counted the version-number upgrades before BIP-9 (BIP-34 version 2,
    /// BIP-66 3, BIP-65 4), over the 1000 blocks before each block.
    #[traversable(
        rename = "version_numbers",
        lead = "Version numbers: blocks bearing this version or a higher one, which is how miners showed they were ready for the first upgrades, before version bits."
    )]
    numbers: VersionNumbers<CumulativeRolling<Count, M>>,
}

impl VersionSignals {
    pub(crate) fn import(
        db: &Database,
        version: Version,
        indexes: &IndexSources,
        window_starts: &Windows<&LazyWindowStartVec>,
    ) -> Result<Self> {
        let count = |signal| {
            let name = match signal {
                VersionSignal::Bit(bit) => format!("version_bit_{bit}_block_count"),
                VersionSignal::Version(number) => format!("version_{number}_or_higher_block_count"),
            };
            CumulativeRolling::import(db, &name, version, indexes, window_starts)
        };
        Ok(Self {
            bits: VersionBits::try_from_fn(count)?,
            numbers: VersionNumbers::try_from_fn(count)?,
        })
    }

    /// Every count in one pass over the block versions.
    pub(crate) fn compute(&mut self, indexer: &Indexer, from: Height, exit: &Exit) -> Result<()> {
        let versions = &indexer.vecs().blocks.version;
        let mut counts = self.bits.iter_mut().chain(self.numbers.iter_mut()).collect::<Vec<_>>();
        let Range { start, end } = Inputs::new(Version::ZERO, [versions as &dyn AnyVec]).prepare(
            counts.iter_mut().map(|(_, count)| count.stored_mut()).collect::<Vec<_>>(),
            from.to_usize(),
            exit,
        )?;
        for version in versions.collect_range_at(start, end) {
            for (signal, count) in &mut counts {
                count.push_block(Count::from(version.signals(*signal)));
            }
        }
        write_locked(counts.into_iter().map(|(_, count)| count.stored_mut()), exit)
    }
}
