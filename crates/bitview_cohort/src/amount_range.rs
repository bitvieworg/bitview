#[cfg(feature = "storage")]
use bitview_traversable::Traversable;
use bitview_primitives::Sats;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{CohortId, CohortName};

pub const AMOUNT_RANGE_NAMES: AmountRange<CohortName> = AmountRange {
    _0_sats: CohortName::new("0_sats", "0 sats", "0 Sats"),
    _1_to_10_sats: CohortName::new("1_to_10_sats", "1-10 sats", "1-10 Sats"),
    _10_to_100_sats: CohortName::new("10_to_100_sats", "10-100 sats", "10-100 Sats"),
    _100_to_1k_sats: CohortName::new("100_to_1k_sats", "100-1k sats", "100-1K Sats"),
    _1k_to_10k_sats: CohortName::new("1k_to_10k_sats", "1k-10k sats", "1K-10K Sats"),
    _10k_to_100k_sats: CohortName::new("10k_to_100k_sats", "10k-100k sats", "10K-100K Sats"),
    _100k_to_1m_sats: CohortName::new("100k_to_1m_sats", "100k-1M sats", "100K-1M Sats"),
    _1m_to_10m_sats: CohortName::new("1m_to_10m_sats", "1M-10M sats", "1M-10M Sats"),
    _10m_to_100m_sats: CohortName::new("10m_to_100m_sats", "0.1-1 BTC", "0.1-1 BTC"),
    _1_to_10_btc: CohortName::new("1_to_10_btc", "1-10 BTC", "1-10 BTC"),
    _10_to_100_btc: CohortName::new("10_to_100_btc", "10-100 BTC", "10-100 BTC"),
    _100_to_1k_btc: CohortName::new("100_to_1k_btc", "100-1k BTC", "100-1K BTC"),
    _1k_to_10k_btc: CohortName::new("1k_to_10k_btc", "1k-10k BTC", "1K-10K BTC"),
    _10k_to_100k_btc: CohortName::new("10k_to_100k_btc", "10k-100k BTC", "10K-100K BTC"),
    over_100k_btc: CohortName::new("over_100k_btc", "100k+ BTC", "100K+ BTC"),
};

#[derive(Debug, Default, Clone, Serialize, Deserialize, JsonSchema)]
#[cfg_attr(feature = "storage", derive(Traversable))]
/// The 15 amount bands. `Z`, the zero band's type, is the others' unless a family's zero band
/// holds less (its values all zero).
#[cfg_attr(feature = "storage", traversable(choice = "How much each holds", opens = _1_to_10_btc))]
pub struct AmountRange<T, Z = T> {
    /// Uses zero-satoshi values.
    #[cfg_attr(feature = "storage", traversable(lead = "0 sats.", choice = AMOUNT_RANGE_NAMES._0_sats.short))]
    _0_sats: Z,
    /// Uses values of at least 1 and less than 10 satoshis.
    #[cfg_attr(feature = "storage", traversable(lead = "1 to 10 sats.", choice = AMOUNT_RANGE_NAMES._1_to_10_sats.short))]
    _1_to_10_sats: T,
    /// Uses values of at least 10 and less than 100 satoshis.
    #[cfg_attr(feature = "storage", traversable(lead = "10 to 100 sats.", choice = AMOUNT_RANGE_NAMES._10_to_100_sats.short))]
    _10_to_100_sats: T,
    /// Uses values of at least 100 and less than 1,000 satoshis.
    #[cfg_attr(feature = "storage", traversable(lead = "100 to 1,000 sats.", choice = AMOUNT_RANGE_NAMES._100_to_1k_sats.short))]
    _100_to_1k_sats: T,
    /// Uses values of at least 1,000 and less than 10,000 satoshis.
    #[cfg_attr(feature = "storage", traversable(lead = "1,000 to 10,000 sats.", choice = AMOUNT_RANGE_NAMES._1k_to_10k_sats.short))]
    _1k_to_10k_sats: T,
    /// Uses values of at least 10,000 and less than 100,000 satoshis.
    #[cfg_attr(feature = "storage", traversable(lead = "10,000 to 100,000 sats.", choice = AMOUNT_RANGE_NAMES._10k_to_100k_sats.short))]
    _10k_to_100k_sats: T,
    /// Uses values of at least 100,000 and less than 1,000,000 satoshis.
    #[cfg_attr(feature = "storage", traversable(lead = "100,000 sats to 0.01 BTC.", choice = AMOUNT_RANGE_NAMES._100k_to_1m_sats.short))]
    _100k_to_1m_sats: T,
    /// Uses values of at least 1,000,000 and less than 10,000,000 satoshis.
    #[cfg_attr(feature = "storage", traversable(lead = "0.01 to 0.1 BTC.", choice = AMOUNT_RANGE_NAMES._1m_to_10m_sats.short))]
    _1m_to_10m_sats: T,
    /// Uses values of at least 10,000,000 satoshis and less than 1 BTC.
    #[cfg_attr(feature = "storage", traversable(lead = "0.1 to 1 BTC.", choice = AMOUNT_RANGE_NAMES._10m_to_100m_sats.short))]
    _10m_to_100m_sats: T,
    /// Uses values of at least 1 and less than 10 BTC.
    #[cfg_attr(feature = "storage", traversable(lead = "1 to 10 BTC.", choice = AMOUNT_RANGE_NAMES._1_to_10_btc.short))]
    _1_to_10_btc: T,
    /// Uses values of at least 10 and less than 100 BTC.
    #[cfg_attr(feature = "storage", traversable(lead = "10 to 100 BTC.", choice = AMOUNT_RANGE_NAMES._10_to_100_btc.short))]
    _10_to_100_btc: T,
    /// Uses values of at least 100 and less than 1,000 BTC.
    #[cfg_attr(feature = "storage", traversable(lead = "100 to 1,000 BTC.", choice = AMOUNT_RANGE_NAMES._100_to_1k_btc.short))]
    _100_to_1k_btc: T,
    /// Uses values of at least 1,000 and less than 10,000 BTC.
    #[cfg_attr(feature = "storage", traversable(lead = "1,000 to 10,000 BTC.", choice = AMOUNT_RANGE_NAMES._1k_to_10k_btc.short))]
    _1k_to_10k_btc: T,
    /// Uses values of at least 10,000 and less than 100,000 BTC.
    #[cfg_attr(feature = "storage", traversable(lead = "10,000 to 100,000 BTC.", choice = AMOUNT_RANGE_NAMES._10k_to_100k_btc.short))]
    _10k_to_100k_btc: T,
    /// Uses values of at least 100,000 BTC.
    #[cfg_attr(feature = "storage", traversable(lead = "100,000 BTC or more.", choice = AMOUNT_RANGE_NAMES.over_100k_btc.short))]
    over_100k_btc: T,
}

/// The band list, written once: the ids, and the methods that take the zero band apart.
macro_rules! amount_ranges {
    (Zero => $zero:ident, $($variant:ident => $field:ident),+ $(,)?) => {
        define_cohort_id!(AmountRangeId for AmountRange { Zero => $zero, $($variant => $field),+ });

        impl<T, Z> AmountRange<T, Z> {
            /// The zero band and the 14 others, apart.
            pub fn split(&self) -> (&Z, [&T; 14]) {
                (&self.$zero, [$(&self.$field),+])
            }

            pub fn split_mut(&mut self) -> (&mut Z, [&mut T; 14]) {
                (&mut self.$zero, [$(&mut self.$field),+])
            }

            /// Builds the zero band with `zero` and the others with `band`.
            pub fn try_from_fns<E>(
                zero: impl FnOnce(AmountRangeId) -> Result<Z, E>,
                mut band: impl FnMut(AmountRangeId) -> Result<T, E>,
            ) -> Result<Self, E> {
                Ok(Self {
                    $zero: zero(AmountRangeId::Zero)?,
                    $($field: band(AmountRangeId::$variant)?),+
                })
            }
        }
    };
}

amount_ranges!(
    Zero => _0_sats,
    From1SatTo10Sats => _1_to_10_sats,
    From10SatsTo100Sats => _10_to_100_sats,
    From100SatsTo1KSats => _100_to_1k_sats,
    From1KSatsTo10KSats => _1k_to_10k_sats,
    From10KSatsTo100KSats => _10k_to_100k_sats,
    From100KSatsTo1MSats => _100k_to_1m_sats,
    From1MSatsTo10MSats => _1m_to_10m_sats,
    From10MTo100MSats => _10m_to_100m_sats,
    From1BtcTo10Btc => _1_to_10_btc,
    From10BtcTo100Btc => _10_to_100_btc,
    From100BtcTo1KBtc => _100_to_1k_btc,
    From1KBtcTo10KBtc => _1k_to_10k_btc,
    From10KBtcTo100KBtc => _10k_to_100k_btc,
    Over100kBtc => over_100k_btc,
);

impl<T> AmountRange<T> {
    #[inline(always)]
    pub fn get_mut(&mut self, value: Sats) -> &mut T {
        AmountRangeId::from(value).select_mut(self)
    }
}

impl AmountRangeId {
    pub const fn cohort(self) -> CohortId {
        CohortId::Amount(self)
    }

    pub(crate) fn name(self) -> &'static CohortName {
        self.select(&AMOUNT_RANGE_NAMES)
    }

    /// The band's lowest amount.
    pub fn floor(self) -> Sats {
        Sats::new(self.index().checked_sub(1).map_or(0, |below| AMOUNT_RANGE_MAX[below] + 1))
    }
}

/// Inclusive upper bound of each `AmountRangeId` bucket, in sats.
const AMOUNT_RANGE_MAX: [u64; AmountRangeId::ALL.len()] = [
    0,
    9,
    99,
    999,
    9_999,
    99_999,
    999_999,
    9_999_999,
    99_999_999,
    999_999_999,
    9_999_999_999,
    99_999_999_999,
    999_999_999_999,
    9_999_999_999_999,
    u64::MAX,
];

/// Lowest possible `AmountRangeId` bucket for each `u64::leading_zeros()` count (`0..=64`).
/// Each power-of-two octave `[2^k, 2^(k+1))` straddles at most one power of ten, so the true
/// bucket is either `base` or `base + 1`, decided by one comparison against `AMOUNT_RANGE_MAX`.
const LEADING_ZERO_BASE: [u8; 65] = {
    let mut table = [0u8; 65];
    let mut lz = 0usize;
    while lz < 64 {
        let min_val = 1u64 << (63 - lz);
        let mut bucket = 1usize;
        while bucket < AMOUNT_RANGE_MAX.len() - 1 && min_val > AMOUNT_RANGE_MAX[bucket] {
            bucket += 1;
        }
        table[lz] = bucket as u8;
        lz += 1;
    }
    table[64] = 0;
    table
};

impl From<Sats> for AmountRangeId {
    #[inline(always)]
    fn from(value: Sats) -> Self {
        let value = u64::from(value);
        let base = usize::from(LEADING_ZERO_BASE[value.leading_zeros() as usize]);
        let index = base + usize::from(value > AMOUNT_RANGE_MAX[base]);
        Self::ALL[index]
    }
}
