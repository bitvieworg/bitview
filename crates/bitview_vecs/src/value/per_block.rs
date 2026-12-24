use bitview_traversable::AtLastBlock;
use bitview_compute::NumericValue;
use bitview_error::Result;
use bitview_primitives::{Bitcoin, Cents, Dollars, ExactBitcoin, Sats, SatsSigned, Version};
use schemars::JsonSchema;
use vecdb::{Convert, Database, Rw};

use crate::{IndexSources, LazyPerBlock, PerBlock, Value};

/// A sats type that converts to bitcoin.
pub trait AmountType: NumericValue + JsonSchema + Into<Bitcoin> {}

impl AmountType for Sats {}

impl AmountType for SatsSigned {}

/// Sats and cents each own one shared source cache.
pub type ValuePerBlock<W, M = Rw> = Value<
    PerBlock<Sats, W, M>,
    PerBlock<Cents, W, M>,
    LazyPerBlock<ExactBitcoin, W, Sats>,
    LazyPerBlock<Dollars, W, Cents>,
>;

impl<W: AtLastBlock> ValuePerBlock<W> {
    pub(crate) fn import(
        db: &Database,
        name: &str,
        version: Version,
        indexes: &IndexSources,
    ) -> Result<Self> {
        let sats = PerBlock::import(db, &format!("{name}_sats"), version, indexes)?;
        let cents = PerBlock::import(db, &format!("{name}_cents"), version, indexes)?;
        Ok(Self::from_stored(name, version, sats, cents))
    }

    /// [`Self::import`] for a series trailing windows are made from ([`crate::import_windowed`]).
    pub(crate) fn import_windowed(
        db: &Database,
        name: &str,
        version: Version,
        indexes: &IndexSources,
    ) -> Result<Self> {
        let sats = PerBlock::import_windowed(db, &format!("{name}_sats"), version, indexes)?;
        let cents = PerBlock::import_windowed(db, &format!("{name}_cents"), version, indexes)?;
        Ok(Self::from_stored(name, version, sats, cents))
    }

    fn from_stored(
        name: &str,
        version: Version,
        sats: PerBlock<Sats, W>,
        cents: PerBlock<Cents, W>,
    ) -> Self {
        let btc = LazyPerBlock::from_resolutions::<Convert>(name, version, &sats);
        let usd =
            LazyPerBlock::from_resolutions::<Convert>(&format!("{name}_usd"), version, &cents);
        Self {
            btc,
            sats,
            usd,
            cents,
        }
    }
}
