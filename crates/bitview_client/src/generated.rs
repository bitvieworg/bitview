// Auto-generated Bitview Rust client
// Do not edit manually

#![allow(non_snake_case)]
#![allow(clippy::useless_format)]
#![allow(clippy::vec_init_then_push)]

use crate::{
    BitviewClientBase, BitviewClientOptions, BitviewError, DateSeriesEndpoint, FormatResponse,
    Node, Result, SeriesEndpoint, SeriesValue,
    address::validate_address_payload_for_type,
    address_hash_prefix, address_payload_hash_prefix,
    client_base::{parse_text, path_segment, query_pair},
};
pub use bitview_api::*;
pub use bitview_catalog::*;
pub use bitview_cohort::*;
pub use bitview_primitives::*;
use std::sync::{Arc, OnceLock};

const _I1: &[Index] = &[
    Index::Minute10,
    Index::Minute30,
    Index::Hour1,
    Index::Hour4,
    Index::Hour12,
    Index::Day1,
    Index::Day3,
    Index::Week1,
    Index::Month1,
    Index::Month3,
    Index::Month6,
    Index::Year1,
    Index::Year10,
    Index::HalvingEpoch,
    Index::DifficultyEpoch,
    Index::Height,
];
const _I2: &[Index] = &[
    Index::Minute10,
    Index::Minute30,
    Index::Hour1,
    Index::Hour4,
    Index::Hour12,
    Index::Day1,
    Index::Day3,
    Index::Week1,
    Index::Month1,
    Index::Month3,
    Index::Month6,
    Index::Year1,
    Index::Year10,
    Index::HalvingEpoch,
    Index::DifficultyEpoch,
    Index::Height,
];
const _I3: &[Index] = &[
    Index::Minute10,
    Index::Minute30,
    Index::Hour1,
    Index::Hour4,
    Index::Hour12,
    Index::Day1,
    Index::Day3,
    Index::Week1,
    Index::Month1,
    Index::Month3,
    Index::Month6,
    Index::Year1,
    Index::Year10,
    Index::HalvingEpoch,
    Index::DifficultyEpoch,
    Index::Height,
];
const _I4: &[Index] = &[
    Index::Minute10,
    Index::Minute30,
    Index::Hour1,
    Index::Hour4,
    Index::Hour12,
    Index::Day1,
    Index::Day3,
    Index::Week1,
    Index::Month1,
    Index::Month3,
    Index::Month6,
    Index::Year1,
    Index::Year10,
    Index::HalvingEpoch,
    Index::DifficultyEpoch,
];
const _I5: &[Index] = &[
    Index::Minute10,
    Index::Minute30,
    Index::Hour1,
    Index::Hour4,
    Index::Hour12,
    Index::Day1,
    Index::Day3,
    Index::Week1,
    Index::Month1,
    Index::Month3,
    Index::Month6,
    Index::Year1,
    Index::Year10,
    Index::HalvingEpoch,
    Index::DifficultyEpoch,
];
const _I6: &[Index] = &[
    Index::Minute10,
    Index::Minute30,
    Index::Hour1,
    Index::Hour4,
    Index::Hour12,
    Index::Day1,
    Index::Day3,
    Index::Week1,
    Index::Month1,
    Index::Month3,
    Index::Month6,
    Index::Year1,
    Index::Year10,
    Index::HalvingEpoch,
    Index::DifficultyEpoch,
];
const _I7: &[Index] = &[
    Index::Minute10,
    Index::Minute30,
    Index::Hour1,
    Index::Hour4,
    Index::Hour12,
    Index::Day1,
    Index::Day3,
    Index::Week1,
    Index::Month1,
    Index::Month3,
    Index::Month6,
    Index::Year1,
    Index::Year10,
    Index::HalvingEpoch,
    Index::DifficultyEpoch,
];
const _I8: &[Index] = &[
    Index::Day1,
    Index::Week1,
    Index::Month1,
    Index::Year1,
    Index::Height,
];
const _I9: &[Index] = &[Index::Day1, Index::Height];
const _I10: &[Index] = &[Index::Minute10];
const _I11: &[Index] = &[Index::Minute30];
const _I12: &[Index] = &[Index::Hour1];
const _I13: &[Index] = &[Index::Hour4];
const _I14: &[Index] = &[Index::Hour12];
const _I15: &[Index] = &[Index::Day1];
const _I16: &[Index] = &[Index::Day3];
const _I17: &[Index] = &[Index::Week1];
const _I18: &[Index] = &[Index::Month1];
const _I19: &[Index] = &[Index::Month3];
const _I20: &[Index] = &[Index::Month6];
const _I21: &[Index] = &[Index::Year1];
const _I22: &[Index] = &[Index::Year10];
const _I23: &[Index] = &[Index::HalvingEpoch];
const _I24: &[Index] = &[Index::DifficultyEpoch];
const _I25: &[Index] = &[Index::Height];
const _I26: &[Index] = &[Index::Height];
const _I27: &[Index] = &[Index::TxIndex];
const _I28: &[Index] = &[Index::TxInIndex];
const _I29: &[Index] = &[Index::TxInIndex];
const _I30: &[Index] = &[Index::TxOutIndex];
const _I31: &[Index] = &[Index::TxOutIndex];
const _I32: &[Index] = &[Index::EmptyScriptOutputIndex];
const _I33: &[Index] = &[Index::OpReturnOutputIndex];
const _I34: &[Index] = &[Index::P2AAddressIndex];
const _I35: &[Index] = &[Index::P2MSOutputIndex];
const _I36: &[Index] = &[Index::P2PK33AddressIndex];
const _I37: &[Index] = &[Index::P2PK65AddressIndex];
const _I38: &[Index] = &[Index::P2PKHAddressIndex];
const _I39: &[Index] = &[Index::P2SHAddressIndex];
const _I40: &[Index] = &[Index::P2TRAddressIndex];
const _I41: &[Index] = &[Index::P2WPKHAddressIndex];
const _I42: &[Index] = &[Index::P2WSHAddressIndex];
const _I43: &[Index] = &[Index::UnknownScriptOutputIndex];

accessor! { SeriesPattern1, SeriesPattern1By, _I1, T::Nullable {
    date minute10: Minute10 -> T::Nullable,
    date minute30: Minute30 -> T::Nullable,
    date hour1: Hour1 -> T::Nullable,
    date hour4: Hour4 -> T::Nullable,
    date hour12: Hour12 -> T::Nullable,
    date day1: Day1 -> T::Nullable,
    date day3: Day3 -> T::Nullable,
    date week1: Week1 -> T::Nullable,
    date month1: Month1 -> T::Nullable,
    date month3: Month3 -> T::Nullable,
    date month6: Month6 -> T::Nullable,
    date year1: Year1 -> T::Nullable,
    date year10: Year10 -> T::Nullable,
    plain halving_epoch: HalvingEpoch -> T,
    plain difficulty_epoch: DifficultyEpoch -> T,
    plain height: Height -> T,
} }
accessor! { SeriesPattern2, SeriesPattern2By, _I2, T::Nullable {
    date minute10: Minute10 -> T::Nullable,
    date minute30: Minute30 -> T::Nullable,
    date hour1: Hour1 -> T::Nullable,
    date hour4: Hour4 -> T::Nullable,
    date hour12: Hour12 -> T::Nullable,
    date day1: Day1 -> T::Nullable,
    date day3: Day3 -> T::Nullable,
    date week1: Week1 -> T::Nullable,
    date month1: Month1 -> T::Nullable,
    date month3: Month3 -> T::Nullable,
    date month6: Month6 -> T::Nullable,
    date year1: Year1 -> T::Nullable,
    date year10: Year10 -> T::Nullable,
    plain halving_epoch: HalvingEpoch -> T::Nullable,
    plain difficulty_epoch: DifficultyEpoch -> T::Nullable,
    plain height: Height -> T,
} }
accessor! { SeriesPattern3, SeriesPattern3By, _I3, T::Nullable {
    date minute10: Minute10 -> T::Nullable,
    date minute30: Minute30 -> T::Nullable,
    date hour1: Hour1 -> T::Nullable,
    date hour4: Hour4 -> T::Nullable,
    date hour12: Hour12 -> T::Nullable,
    date day1: Day1 -> T::Nullable,
    date day3: Day3 -> T::Nullable,
    date week1: Week1 -> T::Nullable,
    date month1: Month1 -> T::Nullable,
    date month3: Month3 -> T::Nullable,
    date month6: Month6 -> T::Nullable,
    date year1: Year1 -> T::Nullable,
    date year10: Year10 -> T::Nullable,
    plain halving_epoch: HalvingEpoch -> T::Nullable,
    plain difficulty_epoch: DifficultyEpoch -> T::Nullable,
    plain height: Height -> T::Nullable,
} }
accessor! { SeriesPattern4, SeriesPattern4By, _I4, T {
    date minute10: Minute10 -> T,
    date minute30: Minute30 -> T,
    date hour1: Hour1 -> T,
    date hour4: Hour4 -> T,
    date hour12: Hour12 -> T,
    date day1: Day1 -> T,
    date day3: Day3 -> T,
    date week1: Week1 -> T,
    date month1: Month1 -> T,
    date month3: Month3 -> T,
    date month6: Month6 -> T,
    date year1: Year1 -> T,
    date year10: Year10 -> T,
    plain halving_epoch: HalvingEpoch -> T,
    plain difficulty_epoch: DifficultyEpoch -> T,
} }
accessor! { SeriesPattern5, SeriesPattern5By, _I5, T::Nullable {
    date minute10: Minute10 -> T::Nullable,
    date minute30: Minute30 -> T::Nullable,
    date hour1: Hour1 -> T::Nullable,
    date hour4: Hour4 -> T::Nullable,
    date hour12: Hour12 -> T::Nullable,
    date day1: Day1 -> T::Nullable,
    date day3: Day3 -> T::Nullable,
    date week1: Week1 -> T::Nullable,
    date month1: Month1 -> T::Nullable,
    date month3: Month3 -> T::Nullable,
    date month6: Month6 -> T::Nullable,
    date year1: Year1 -> T::Nullable,
    date year10: Year10 -> T::Nullable,
    plain halving_epoch: HalvingEpoch -> T,
    plain difficulty_epoch: DifficultyEpoch -> T,
} }
accessor! { SeriesPattern6, SeriesPattern6By, _I6, T::Nullable {
    date minute10: Minute10 -> T::Nullable,
    date minute30: Minute30 -> T::Nullable,
    date hour1: Hour1 -> T::Nullable,
    date hour4: Hour4 -> T::Nullable,
    date hour12: Hour12 -> T::Nullable,
    date day1: Day1 -> T::Nullable,
    date day3: Day3 -> T::Nullable,
    date week1: Week1 -> T::Nullable,
    date month1: Month1 -> T::Nullable,
    date month3: Month3 -> T::Nullable,
    date month6: Month6 -> T::Nullable,
    date year1: Year1 -> T::Nullable,
    date year10: Year10 -> T::Nullable,
    plain halving_epoch: HalvingEpoch -> T,
    plain difficulty_epoch: DifficultyEpoch -> T::Nullable,
} }
accessor! { SeriesPattern7, SeriesPattern7By, _I7, T::Nullable {
    date minute10: Minute10 -> T::Nullable,
    date minute30: Minute30 -> T::Nullable,
    date hour1: Hour1 -> T::Nullable,
    date hour4: Hour4 -> T::Nullable,
    date hour12: Hour12 -> T::Nullable,
    date day1: Day1 -> T::Nullable,
    date day3: Day3 -> T::Nullable,
    date week1: Week1 -> T::Nullable,
    date month1: Month1 -> T::Nullable,
    date month3: Month3 -> T::Nullable,
    date month6: Month6 -> T::Nullable,
    date year1: Year1 -> T::Nullable,
    date year10: Year10 -> T::Nullable,
    plain halving_epoch: HalvingEpoch -> T::Nullable,
    plain difficulty_epoch: DifficultyEpoch -> T::Nullable,
} }
accessor! { SeriesPattern8, SeriesPattern8By, _I8, T {
    date day1: Day1 -> T,
    date week1: Week1 -> T,
    date month1: Month1 -> T,
    date year1: Year1 -> T,
    plain height: Height -> T,
} }
accessor! { SeriesPattern9, SeriesPattern9By, _I9, T {
    date day1: Day1 -> T,
    plain height: Height -> T,
} }
accessor! { SeriesPattern10, SeriesPattern10By, _I10, T {
    date minute10: Minute10 -> T,
} }
accessor! { SeriesPattern11, SeriesPattern11By, _I11, T {
    date minute30: Minute30 -> T,
} }
accessor! { SeriesPattern12, SeriesPattern12By, _I12, T {
    date hour1: Hour1 -> T,
} }
accessor! { SeriesPattern13, SeriesPattern13By, _I13, T {
    date hour4: Hour4 -> T,
} }
accessor! { SeriesPattern14, SeriesPattern14By, _I14, T {
    date hour12: Hour12 -> T,
} }
accessor! { SeriesPattern15, SeriesPattern15By, _I15, T {
    date day1: Day1 -> T,
} }
accessor! { SeriesPattern16, SeriesPattern16By, _I16, T {
    date day3: Day3 -> T,
} }
accessor! { SeriesPattern17, SeriesPattern17By, _I17, T {
    date week1: Week1 -> T,
} }
accessor! { SeriesPattern18, SeriesPattern18By, _I18, T {
    date month1: Month1 -> T,
} }
accessor! { SeriesPattern19, SeriesPattern19By, _I19, T {
    date month3: Month3 -> T,
} }
accessor! { SeriesPattern20, SeriesPattern20By, _I20, T {
    date month6: Month6 -> T,
} }
accessor! { SeriesPattern21, SeriesPattern21By, _I21, T {
    date year1: Year1 -> T,
} }
accessor! { SeriesPattern22, SeriesPattern22By, _I22, T {
    date year10: Year10 -> T,
} }
accessor! { SeriesPattern23, SeriesPattern23By, _I23, T {
    plain halving_epoch: HalvingEpoch -> T,
} }
accessor! { SeriesPattern24, SeriesPattern24By, _I24, T {
    plain difficulty_epoch: DifficultyEpoch -> T,
} }
accessor! { SeriesPattern25, SeriesPattern25By, _I25, T {
    plain height: Height -> T,
} }
accessor! { SeriesPattern26, SeriesPattern26By, _I26, T::Nullable {
    plain height: Height -> T::Nullable,
} }
accessor! { SeriesPattern27, SeriesPattern27By, _I27, T {
    plain tx_index: TxIndex -> T,
} }
accessor! { SeriesPattern28, SeriesPattern28By, _I28, T {
    plain txin_index: TxInIndex -> T,
} }
accessor! { SeriesPattern29, SeriesPattern29By, _I29, T::Nullable {
    plain txin_index: TxInIndex -> T::Nullable,
} }
accessor! { SeriesPattern30, SeriesPattern30By, _I30, T {
    plain txout_index: TxOutIndex -> T,
} }
accessor! { SeriesPattern31, SeriesPattern31By, _I31, T::Nullable {
    plain txout_index: TxOutIndex -> T::Nullable,
} }
accessor! { SeriesPattern32, SeriesPattern32By, _I32, T {
    plain empty_script_output_index: EmptyScriptOutputIndex -> T,
} }
accessor! { SeriesPattern33, SeriesPattern33By, _I33, T {
    plain op_return_output_index: OpReturnOutputIndex -> T,
} }
accessor! { SeriesPattern34, SeriesPattern34By, _I34, T {
    plain p2a_address_index: P2AAddressIndex -> T,
} }
accessor! { SeriesPattern35, SeriesPattern35By, _I35, T {
    plain p2ms_output_index: P2MSOutputIndex -> T,
} }
accessor! { SeriesPattern36, SeriesPattern36By, _I36, T {
    plain p2pk33_address_index: P2PK33AddressIndex -> T,
} }
accessor! { SeriesPattern37, SeriesPattern37By, _I37, T {
    plain p2pk65_address_index: P2PK65AddressIndex -> T,
} }
accessor! { SeriesPattern38, SeriesPattern38By, _I38, T {
    plain p2pkh_address_index: P2PKHAddressIndex -> T,
} }
accessor! { SeriesPattern39, SeriesPattern39By, _I39, T {
    plain p2sh_address_index: P2SHAddressIndex -> T,
} }
accessor! { SeriesPattern40, SeriesPattern40By, _I40, T {
    plain p2tr_address_index: P2TRAddressIndex -> T,
} }
accessor! { SeriesPattern41, SeriesPattern41By, _I41, T {
    plain p2wpkh_address_index: P2WPKHAddressIndex -> T,
} }
accessor! { SeriesPattern42, SeriesPattern42By, _I42, T {
    plain p2wsh_address_index: P2WSHAddressIndex -> T,
} }
accessor! { SeriesPattern43, SeriesPattern43By, _I43, T {
    plain unknown_script_output_index: UnknownScriptOutputIndex -> T,
} }
impl SeriesValue for Address {
    type Nullable = Option<Address>;
}
impl SeriesValue for BlockHash {
    type Nullable = Option<BlockHash>;
}
impl SeriesValue for Boolean {
    type Nullable = Option<Boolean>;
}
impl SeriesValue for Bytes {
    type Nullable = Option<Bytes>;
}
impl SeriesValue for CoinbaseTag {
    type Nullable = Option<CoinbaseTag>;
}
impl SeriesValue for Count {
    type Nullable = Option<Count>;
}
impl SeriesValue for Count32 {
    type Nullable = Option<Count32>;
}
impl SeriesValue for CountSigned {
    type Nullable = Option<CountSigned>;
}
impl SeriesValue for Date {
    type Nullable = Option<Date>;
}
impl SeriesValue for Day1 {
    type Nullable = Option<Day1>;
}
impl SeriesValue for Day3 {
    type Nullable = Option<Day3>;
}
impl SeriesValue for DifficultyEpoch {
    type Nullable = Option<DifficultyEpoch>;
}
impl SeriesValue for EmptyScriptOutputIndex {
    type Nullable = Option<EmptyScriptOutputIndex>;
}
impl SeriesValue for HalvingEpoch {
    type Nullable = Option<HalvingEpoch>;
}
impl SeriesValue for Height {
    type Nullable = Option<Height>;
}
impl SeriesValue for Hour1 {
    type Nullable = Option<Hour1>;
}
impl SeriesValue for Hour12 {
    type Nullable = Option<Hour12>;
}
impl SeriesValue for Hour4 {
    type Nullable = Option<Hour4>;
}
impl SeriesValue for Minute10 {
    type Nullable = Option<Minute10>;
}
impl SeriesValue for Minute30 {
    type Nullable = Option<Minute30>;
}
impl SeriesValue for Month1 {
    type Nullable = Option<Month1>;
}
impl SeriesValue for Month3 {
    type Nullable = Option<Month3>;
}
impl SeriesValue for Month6 {
    type Nullable = Option<Month6>;
}
impl SeriesValue for OHLCDollars {
    type Nullable = Option<OHLCDollars>;
}
impl SeriesValue for OpReturnKind {
    type Nullable = Option<OpReturnKind>;
}
impl SeriesValue for OpReturnOutputIndex {
    type Nullable = Option<OpReturnOutputIndex>;
}
impl SeriesValue for OutPoint {
    type Nullable = Option<OutPoint>;
}
impl SeriesValue for OutputType {
    type Nullable = Option<OutputType>;
}
impl SeriesValue for P2AAddressIndex {
    type Nullable = Option<P2AAddressIndex>;
}
impl SeriesValue for P2ABytes {
    type Nullable = Option<P2ABytes>;
}
impl SeriesValue for P2MSOutputIndex {
    type Nullable = Option<P2MSOutputIndex>;
}
impl SeriesValue for P2PK33AddressIndex {
    type Nullable = Option<P2PK33AddressIndex>;
}
impl SeriesValue for P2PK33Bytes {
    type Nullable = Option<P2PK33Bytes>;
}
impl SeriesValue for P2PK65AddressIndex {
    type Nullable = Option<P2PK65AddressIndex>;
}
impl SeriesValue for P2PK65Bytes {
    type Nullable = Option<P2PK65Bytes>;
}
impl SeriesValue for P2PKHAddressIndex {
    type Nullable = Option<P2PKHAddressIndex>;
}
impl SeriesValue for P2PKHBytes {
    type Nullable = Option<P2PKHBytes>;
}
impl SeriesValue for P2SHAddressIndex {
    type Nullable = Option<P2SHAddressIndex>;
}
impl SeriesValue for P2SHBytes {
    type Nullable = Option<P2SHBytes>;
}
impl SeriesValue for P2TRAddressIndex {
    type Nullable = Option<P2TRAddressIndex>;
}
impl SeriesValue for P2TRBytes {
    type Nullable = Option<P2TRBytes>;
}
impl SeriesValue for P2WPKHAddressIndex {
    type Nullable = Option<P2WPKHAddressIndex>;
}
impl SeriesValue for P2WPKHBytes {
    type Nullable = Option<P2WPKHBytes>;
}
impl SeriesValue for P2WSHAddressIndex {
    type Nullable = Option<P2WSHAddressIndex>;
}
impl SeriesValue for P2WSHBytes {
    type Nullable = Option<P2WSHBytes>;
}
impl SeriesValue for PoolSlug {
    type Nullable = Option<PoolSlug>;
}
impl SeriesValue for RawLockTime {
    type Nullable = Option<RawLockTime>;
}
impl SeriesValue for Sats {
    type Nullable = Option<Sats>;
}
impl SeriesValue for Seconds {
    type Nullable = Option<Seconds>;
}
impl SeriesValue for SigOps {
    type Nullable = Option<SigOps>;
}
impl SeriesValue for Timestamp {
    type Nullable = Option<Timestamp>;
}
impl SeriesValue for TxInIndex {
    type Nullable = Option<TxInIndex>;
}
impl SeriesValue for TxIndex {
    type Nullable = Option<TxIndex>;
}
impl SeriesValue for TxOutIndex {
    type Nullable = Option<TxOutIndex>;
}
impl SeriesValue for TxVersion {
    type Nullable = Option<TxVersion>;
}
impl SeriesValue for Txid {
    type Nullable = Option<Txid>;
}
impl SeriesValue for TypeIndex {
    type Nullable = Option<TypeIndex>;
}
impl SeriesValue for UnknownScriptOutputIndex {
    type Nullable = Option<UnknownScriptOutputIndex>;
}
impl SeriesValue for VSize {
    type Nullable = Option<VSize>;
}
impl SeriesValue for Week1 {
    type Nullable = Option<Week1>;
}
impl SeriesValue for Weight {
    type Nullable = Option<Weight>;
}
impl SeriesValue for Year1 {
    type Nullable = Option<Year1>;
}
impl SeriesValue for Year10 {
    type Nullable = Option<Year10>;
}
/// The series tree's node types, one generic struct per shape.
pub mod tree {
    use super::*;

    shape! { Awake at "series().rarity_meter.compass.awake" {
        index: SeriesPattern15<Option<Float>> = "*_index",
        short_term_cloud_position: SeriesPattern15<Option<Float>> = "*_short_term_cloud_position",
        long_term_cloud_position: SeriesPattern15<Option<Float>> = "*_long_term_cloud_position",
        mood: SeriesPattern15<Option<Mood>> = "*_mood",
        extreme: SeriesPattern15<Option<Flag>> = "*_extreme",
        mood_days: SeriesPattern15<Option<Days>> = "*_mood_days",
    } }
    shape! { PendulumSeries at "series().rarity_meter.pendulum.awake" {
        index: SeriesPattern15<Option<Float>> = "*_index",
        index_at_extreme_low: SeriesPattern15<Option<Float>> = "*_index_at_extreme_low",
        index_at_extreme_high: SeriesPattern15<Option<Float>> = "*_index_at_extreme_high",
        short_term_cloud_position: SeriesPattern15<Option<Float>> = "*_short_term_cloud_position",
        long_term_cloud_position: SeriesPattern15<Option<Float>> = "*_long_term_cloud_position",
        short_term_cloud_low_price: SeriesPattern15<Option<Dollars>> = "*_short_term_cloud_low_price",
        short_term_cloud_high_price: SeriesPattern15<Option<Dollars>> = "*_short_term_cloud_high_price",
        long_term_cloud_low_price: SeriesPattern15<Option<Dollars>> = "*_long_term_cloud_low_price",
        long_term_cloud_high_price: SeriesPattern15<Option<Dollars>> = "*_long_term_cloud_high_price",
        extreme_low_price: SeriesPattern15<Option<Dollars>> = "*_extreme_low_price",
        extreme_high_price: SeriesPattern15<Option<Dollars>> = "*_extreme_high_price",
        mood: SeriesPattern15<Option<Mood>> = "*_mood",
        mood_days: SeriesPattern15<Option<Days>> = "*_mood_days",
        extreme: SeriesPattern15<Option<Flag>> = "*_extreme",
    } }
    shape! { Pendulum<A> at "series().rarity_meter.pendulum" {
        mobile: A = "mobile_*",
        awake: A = "awake_*",
    } }
    shape! { Meter at "series().rarity_meter.cycle" {
        p0_1: SeriesPattern1<Option<Dollars>> = "*_p0_1",
        p0_5: SeriesPattern1<Option<Dollars>> = "*_p0_5",
        p1: SeriesPattern1<Option<Dollars>> = "*_p1",
        p2: SeriesPattern1<Option<Dollars>> = "*_p2",
        p5: SeriesPattern1<Option<Dollars>> = "*_p5",
        p10: SeriesPattern1<Option<Dollars>> = "*_interpolated_p10",
        p20: SeriesPattern1<Option<Dollars>> = "*_interpolated_p20",
        p30: SeriesPattern1<Option<Dollars>> = "*_interpolated_p30",
        p40: SeriesPattern1<Option<Dollars>> = "*_interpolated_p40",
        median: SeriesPattern1<Option<Dollars>> = "*_interpolated_midpoint",
        p60: SeriesPattern1<Option<Dollars>> = "*_interpolated_p60",
        p70: SeriesPattern1<Option<Dollars>> = "*_interpolated_p70",
        p80: SeriesPattern1<Option<Dollars>> = "*_interpolated_p80",
        p90: SeriesPattern1<Option<Dollars>> = "*_interpolated_p90",
        p95: SeriesPattern1<Option<Dollars>> = "*_p95",
        p98: SeriesPattern1<Option<Dollars>> = "*_p98",
        p99: SeriesPattern1<Option<Dollars>> = "*_p99",
        p99_5: SeriesPattern1<Option<Dollars>> = "*_p99_5",
        p99_9: SeriesPattern1<Option<Dollars>> = "*_p99_9",
        level: SeriesPattern1<Option<Score>> = "*_level",
        score: SeriesPattern1<Option<Score>> = "*_score",
    } }
    shape! { Extreme<A> at "series().rarity_meter.extremes.realized_loss_sum_24h" {
        value: SeriesPattern1<A> = "*",
        p0_1: SeriesPattern1<A> = "*_rarity_p0_1",
        p0_5: SeriesPattern1<A> = "*_rarity_p0_5",
        p1: SeriesPattern1<A> = "*_rarity_p1",
        p2: SeriesPattern1<A> = "*_rarity_p2",
        p5: SeriesPattern1<A> = "*_rarity_p5",
        p10: SeriesPattern1<A> = "*_rarity_p10",
        p20: SeriesPattern1<A> = "*_rarity_p20",
        p30: SeriesPattern1<A> = "*_rarity_p30",
        p40: SeriesPattern1<A> = "*_rarity_p40",
        median: SeriesPattern1<A> = "*_rarity_median",
        p60: SeriesPattern1<A> = "*_rarity_p60",
        p70: SeriesPattern1<A> = "*_rarity_p70",
        p80: SeriesPattern1<A> = "*_rarity_p80",
        p90: SeriesPattern1<A> = "*_rarity_p90",
        p95: SeriesPattern1<A> = "*_rarity_p95",
        p98: SeriesPattern1<A> = "*_rarity_p98",
        p99: SeriesPattern1<A> = "*_rarity_p99",
        p99_5: SeriesPattern1<A> = "*_rarity_p99_5",
        p99_9: SeriesPattern1<A> = "*_rarity_p99_9",
    } }
    shape! { Extremes at "series().rarity_meter.extremes" {
        supply_in_loss: Extreme<Option<Bitcoin>> = "supply_in_loss",
        realized_profit_sum_24h: Extreme<Option<Dollars>> = "realized_profit_sum_*",
        realized_loss_sum_24h: Extreme<Option<Dollars>> = "realized_loss_sum_*",
        realized_peak_regret_sum_24h: Extreme<Option<Dollars>> = "realized_peak_regret_sum_*",
        sell_side_risk_ratio_24h: Extreme<Option<Ratio>> = "sell_side_risk_ratio_*",
    } }
    shape! { P99_9 at "series().rarity_meter.components.all.active_price.p99_9" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p99_9",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p99_9",
    } }
    shape! { P99_5 at "series().rarity_meter.components.all.active_price.p99_5" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p99_5",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p99_5",
    } }
    shape! { P99 at "series().rarity_meter.components.all.active_price.p99" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p99",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p99",
    } }
    shape! { P98 at "series().rarity_meter.components.all.active_price.p98" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p98",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p98",
    } }
    shape! { P95 at "series().rarity_meter.components.all.active_price.p95" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p95",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p95",
    } }
    shape! { P90 at "series().rarity_meter.components.all.active_price.p90" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p90",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p90",
    } }
    shape! { P80 at "series().rarity_meter.components.all.active_price.p80" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p80",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p80",
    } }
    shape! { P70 at "series().rarity_meter.components.all.active_price.p70" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p70",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p70",
    } }
    shape! { P60 at "series().rarity_meter.components.all.active_price.p60" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p60",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p60",
    } }
    shape! { Median at "series().rarity_meter.components.all.active_price.median" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_median",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_median",
    } }
    shape! { P40 at "series().rarity_meter.components.all.active_price.p40" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p40",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p40",
    } }
    shape! { P30 at "series().rarity_meter.components.all.active_price.p30" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p30",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p30",
    } }
    shape! { P20 at "series().rarity_meter.components.all.active_price.p20" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p20",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p20",
    } }
    shape! { P10 at "series().rarity_meter.components.all.active_price.p10" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p10",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p10",
    } }
    shape! { P5 at "series().rarity_meter.components.all.active_price.p5" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p5",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p5",
    } }
    shape! { P2 at "series().rarity_meter.components.all.active_price.p2" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p2",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p2",
    } }
    shape! { P1 at "series().rarity_meter.components.all.active_price.p1" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p1",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p1",
    } }
    shape! { P0_5 at "series().rarity_meter.components.all.active_price.p0_5" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p0_5",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p0_5",
    } }
    shape! { P0_1 at "series().rarity_meter.components.all.active_price.p0_1" {
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio_rarity_p0_1",
        band: SeriesPattern1<Option<Dollars>> = "*_rarity_p0_1",
    } }
    shape! { LazyComponent at "series().rarity_meter.components.all.balanced_price" {
        value: SeriesPattern1<Option<Dollars>> = "*",
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio",
        p0_1: P0_1 = "*",
        p0_5: P0_5 = "*",
        p1: P1 = "*",
        p2: P2 = "*",
        p5: P5 = "*",
        p10: P10 = "*",
        p20: P20 = "*",
        p30: P30 = "*",
        p40: P40 = "*",
        median: Median = "*",
        p60: P60 = "*",
        p70: P70 = "*",
        p80: P80 = "*",
        p90: P90 = "*",
        p95: P95 = "*",
        p98: P98 = "*",
        p99: P99 = "*",
        p99_5: P99_5 = "*",
        p99_9: P99_9 = "*",
    } }
    shape! { RarityPercentiles at "series().rarity_meter.components.all.active_price" {
        p0_1: P0_1 = "*",
        p0_5: P0_5 = "*",
        p1: P1 = "*",
        p2: P2 = "*",
        p5: P5 = "*",
        p10: P10 = "*",
        p20: P20 = "*",
        p30: P30 = "*",
        p40: P40 = "*",
        median: Median = "*",
        p60: P60 = "*",
        p70: P70 = "*",
        p80: P80 = "*",
        p90: P90 = "*",
        p95: P95 = "*",
        p98: P98 = "*",
        p99: P99 = "*",
        p99_5: P99_5 = "*",
        p99_9: P99_9 = "*",
    } }
    shape! { CohortComponents at "series().rarity_meter.components.all.awake" {
        realized_price: RarityPercentiles = "*_realized_price",
        capitalized_price: RarityPercentiles = "*_capitalized_price",
        median_realized_price: LazyComponent = "*_median_realized_price",
        median_capitalized_price: LazyComponent = "*_median_capitalized_price",
    } }
    shape! { BySupply at "series().rarity_meter.components.lth" {
        realized_price: RarityPercentiles = "*_realized_price",
        capitalized_price: RarityPercentiles = "*_capitalized_price",
        median_realized_price: LazyComponent = "*_median_realized_price",
        median_capitalized_price: LazyComponent = "*_median_capitalized_price",
        awake: CohortComponents = "*_awake",
        mobile: CohortComponents = "*_mobile",
    } }
    shape! { AllComponents at "series().rarity_meter.components.all" {
        realized_price: RarityPercentiles = "realized_*",
        capitalized_price: RarityPercentiles = "capitalized_*",
        median_realized_price: LazyComponent = "median_realized_*",
        median_capitalized_price: LazyComponent = "median_capitalized_*",
        awake: CohortComponents = "awake",
        mobile: CohortComponents = "mobile",
        vaulted_price: RarityPercentiles = "vaulted_*",
        true_market_mean: RarityPercentiles = "true_market_mean",
        cointime_price: RarityPercentiles = "cointime_*",
        active_price: RarityPercentiles = "active_*",
        cvdd: LazyComponent = "cvdd",
        balanced_price: LazyComponent = "balanced_*",
        delta_price: LazyComponent = "delta_*",
    } }
    shape! { RarityMeterAgeAggregate at "series().rarity_meter.components" {
        all: AllComponents = "price",
        sth: BySupply = "sth",
        lth: BySupply = "lth",
        under_4m: BySupply = "*_under_4m",
        under_6m: BySupply = "*_under_6m",
        over_4m: BySupply = "*_over_4m",
        over_6m: BySupply = "*_over_6m",
    } }
    shape! { RarityMeter at "series().rarity_meter" {
        components: RarityMeterAgeAggregate = "age",
        extremes: Extremes = "24h",
        full: Meter = "*_meter",
        local: Meter = "local_*_meter",
        cycle: Meter = "cycle_*_meter",
        pendulum: Pendulum<PendulumSeries> = "pendulum",
        trend: SeriesPattern15<Option<Dollars>> = "active_price_*_p5_power_law",
        low: SeriesPattern15<Option<Dollars>> = "active_price_*_p5_power_law_low",
        high: SeriesPattern15<Option<Dollars>> = "active_price_*_p5_power_law_high",
        #[deprecated(note = "Use `pendulum`: the same series, by their current ids.")]
        compass: Pendulum<Awake> = "compass",
    } }
    shape! { Bears at "series().bedrock.bottoms.awake.capital" {
        _2018: SeriesPattern15<Option<Dollars>> = "*_2018",
        _2022: SeriesPattern15<Option<Dollars>> = "*_2022",
        _2026: SeriesPattern15<Option<Dollars>> = "*_2026",
    } }
    shape! { BedrockMode at "series().bedrock.bottoms.awake" {
        supply: Bears = "*_supply_bottom",
        capital: Bears = "*_capital_bottom",
    } }
    shape! { Bottoms at "series().bedrock.bottoms" {
        mobile: BedrockMode = "*_mobile",
        awake: BedrockMode = "*_awake",
    } }
    shape! { Plan at "series().bedrock.plan" {
        step: SeriesPattern15<Option<PlanStep>> = "*_step",
        spend_share: SeriesPattern15<Option<Percent>> = "*_spend_share",
        close_ath: SeriesPattern15<Option<Dollars>> = "price_close_ath",
    } }
    shape! { UnweightedEntrySupplyBetweenP95AndP98Floors at "series().bedrock.unweighted.entry_supply.between_p95_and_p98_floors" {
        btc: SeriesPattern1<Option<Bitcoin>> = "bedrock_unweighted_entry_supply_*",
        usd: SeriesPattern1<Option<Dollars>> = "bedrock_unweighted_entry_supply_*_usd",
        market_cap: SeriesPattern1<Option<Dollars>> = "bedrock_unweighted_entry_market_cap_*",
    } }
    shape! { MobileEntrySupplyBetweenP95AndP98Floors at "series().bedrock.mobile.entry_supply.between_p95_and_p98_floors" {
        btc: SeriesPattern1<Option<Bitcoin>> = "bedrock_mobile_entry_supply_*",
        usd: SeriesPattern1<Option<Dollars>> = "bedrock_mobile_entry_supply_*_usd",
        market_cap: SeriesPattern1<Option<Dollars>> = "bedrock_mobile_entry_market_cap_*",
    } }
    shape! { Floor<A> at "series().bedrock.awake.floor" {
        p95: SeriesPattern1<A> = "*_p95",
        p98: SeriesPattern1<A> = "*_p98",
        p99: SeriesPattern1<A> = "*_p99",
        p99_5: SeriesPattern1<A> = "*_p99_5",
        p99_9: SeriesPattern1<A> = "*_p99_9",
    } }
    shape! { SupplyInProfitShareThreshold at "series().bedrock.awake.supply_in_profit_share_threshold" {
        p5: SeriesPattern1<Option<Percent>> = "*_p5",
        p2: SeriesPattern1<Option<Percent>> = "*_p2",
        p1: SeriesPattern1<Option<Percent>> = "*_p1",
        p0_5: SeriesPattern1<Option<Percent>> = "*_p0_5",
        p0_1: SeriesPattern1<Option<Percent>> = "*_p0_1",
    } }
    shape! { AwakeEntryCapital at "series().bedrock.awake.entry_capital" {
        below_p99_9_floor: SeriesPattern1<Option<Dollars>> = "*_below_p99_9_floor",
        #[deprecated(note = "Use `../supply.entry_capital.between_p95_and_p98_floors`: the same series, by their current ids.")]
        between_p95_and_p98_floors: SeriesPattern1<Option<Dollars>> = "*_between_p95_and_p98_floors",
        #[deprecated(note = "Use `../supply.entry_capital.between_p95_and_p98_floors`: the same series, by their current ids.")]
        p95_to_p98: SeriesPattern1<Option<Dollars>> = "*_p95_to_p98",
        #[deprecated(note = "Use `../supply.entry_capital.between_p98_and_p99_floors`: the same series, by their current ids.")]
        between_p98_and_p99_floors: SeriesPattern1<Option<Dollars>> = "*_between_p98_and_p99_floors",
        #[deprecated(note = "Use `../supply.entry_capital.between_p98_and_p99_floors`: the same series, by their current ids.")]
        p98_to_p99: SeriesPattern1<Option<Dollars>> = "*_p98_to_p99",
        #[deprecated(note = "Use `../supply.entry_capital.between_p99_and_p99_5_floors`: the same series, by their current ids.")]
        between_p99_and_p99_5_floors: SeriesPattern1<Option<Dollars>> = "*_between_p99_and_p99_5_floors",
        #[deprecated(note = "Use `../supply.entry_capital.between_p99_and_p99_5_floors`: the same series, by their current ids.")]
        p99_to_p99_5: SeriesPattern1<Option<Dollars>> = "*_p99_to_p99_5",
        #[deprecated(note = "Use `../supply.entry_capital.between_p99_5_and_p99_9_floors`: the same series, by their current ids.")]
        between_p99_5_and_p99_9_floors: SeriesPattern1<Option<Dollars>> = "*_between_p99_5_and_p99_9_floors",
        #[deprecated(note = "Use `../supply.entry_capital.between_p99_5_and_p99_9_floors`: the same series, by their current ids.")]
        p99_5_to_p99_9: SeriesPattern1<Option<Dollars>> = "*_p99_5_to_p99_9",
        #[deprecated(note = "Use `below_p99_9_floor`: the same series, by their current ids.")]
        below_p99_9: SeriesPattern1<Option<Dollars>> = "*_below_p99_9",
    } }
    shape! { AwakeEntrySupplyBetweenP95AndP98Floors at "series().bedrock.awake.entry_supply.between_p95_and_p98_floors" {
        btc: SeriesPattern1<Option<Bitcoin>> = "bedrock_awake_entry_supply_*",
        usd: SeriesPattern1<Option<Dollars>> = "bedrock_awake_entry_supply_*_usd",
        market_cap: SeriesPattern1<Option<Dollars>> = "bedrock_awake_entry_market_cap_*",
    } }
    shape! { BelowP99_9Floor at "series().bedrock.awake.entry_supply.below_p99_9_floor" {
        btc: SeriesPattern1<Option<Bitcoin>> = "*_supply_below_p99_9_floor",
        usd: SeriesPattern1<Option<Dollars>> = "*_supply_below_p99_9_floor_usd",
        #[deprecated(note = "Use `usd`: the same series, by their current ids.")]
        market_cap: SeriesPattern1<Option<Dollars>> = "*_market_cap_below_p99_9_floor",
    } }
    shape! { EntryLayers at "series().bedrock.awake.capital.entry_capital" {
        cost_basis_above_p95_floor_above_p90: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_capital_floor_above_p90",
        cost_basis_above_p95_floor_between_p80_and_p90: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_capital_floor_between_p80_and_p90",
        cost_basis_above_p95_floor_between_p70_and_p80: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_capital_floor_between_p70_and_p80",
        cost_basis_above_p95_floor_between_p60_and_p70: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_capital_floor_between_p60_and_p70",
        cost_basis_above_p95_floor_between_median_and_p60: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_capital_floor_between_median_and_p60",
        cost_basis_above_p95_floor_between_p40_and_median: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_capital_floor_between_p40_and_median",
        cost_basis_above_p95_floor_between_p30_and_p40: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_capital_floor_between_p30_and_p40",
        cost_basis_above_p95_floor_between_p20_and_p30: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_capital_floor_between_p20_and_p30",
        cost_basis_above_p95_floor_between_p10_and_p20: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_capital_floor_between_p10_and_p20",
        cost_basis_above_p95_floor_below_p10: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_capital_floor_below_p10",
        between_p95_and_p98_floors: SeriesPattern1<Option<Dollars>> = "*_between_p95_and_p98_capital_floors",
        between_p98_and_p99_floors: SeriesPattern1<Option<Dollars>> = "*_between_p98_and_p99_capital_floors",
        between_p99_and_p99_5_floors: SeriesPattern1<Option<Dollars>> = "*_between_p99_and_p99_5_capital_floors",
        between_p99_5_and_p99_9_floors: SeriesPattern1<Option<Dollars>> = "*_between_p99_5_and_p99_9_capital_floors",
        between_p99_9_and_p99_99_floors: SeriesPattern1<Option<Dollars>> = "*_between_p99_9_and_p99_99_capital_floors",
        between_p99_99_and_p99_999_floors: SeriesPattern1<Option<Dollars>> = "*_between_p99_99_and_p99_999_capital_floors",
        below_p99_999_floor: SeriesPattern1<Option<Dollars>> = "*_below_p99_999_capital_floor",
        before_floors: SeriesPattern1<Option<Dollars>> = "*_before_capital_floors",
    } }
    shape! { SupplyEntryCapital at "series().bedrock.awake.supply.entry_capital" {
        cost_basis_above_p95_floor_above_p90: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_supply_floor_above_p90",
        cost_basis_above_p95_floor_between_p80_and_p90: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_supply_floor_between_p80_and_p90",
        cost_basis_above_p95_floor_between_p70_and_p80: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_supply_floor_between_p70_and_p80",
        cost_basis_above_p95_floor_between_p60_and_p70: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_supply_floor_between_p60_and_p70",
        cost_basis_above_p95_floor_between_median_and_p60: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_supply_floor_between_median_and_p60",
        cost_basis_above_p95_floor_between_p40_and_median: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_supply_floor_between_p40_and_median",
        cost_basis_above_p95_floor_between_p30_and_p40: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_supply_floor_between_p30_and_p40",
        cost_basis_above_p95_floor_between_p20_and_p30: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_supply_floor_between_p20_and_p30",
        cost_basis_above_p95_floor_between_p10_and_p20: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_supply_floor_between_p10_and_p20",
        cost_basis_above_p95_floor_below_p10: SeriesPattern1<Option<Dollars>> = "*_cost_basis_above_p95_supply_floor_below_p10",
        between_p95_and_p98_floors: SeriesPattern1<Option<Dollars>> = "*_between_p95_and_p98_supply_floors",
        between_p98_and_p99_floors: SeriesPattern1<Option<Dollars>> = "*_between_p98_and_p99_supply_floors",
        between_p99_and_p99_5_floors: SeriesPattern1<Option<Dollars>> = "*_between_p99_and_p99_5_supply_floors",
        between_p99_5_and_p99_9_floors: SeriesPattern1<Option<Dollars>> = "*_between_p99_5_and_p99_9_supply_floors",
        between_p99_9_and_p99_99_floors: SeriesPattern1<Option<Dollars>> = "*_between_p99_9_and_p99_99_supply_floors",
        between_p99_99_and_p99_999_floors: SeriesPattern1<Option<Dollars>> = "*_between_p99_99_and_p99_999_supply_floors",
        below_p99_999_floor: SeriesPattern1<Option<Dollars>> = "*_below_p99_999_supply_floor",
        before_floors: SeriesPattern1<Option<Dollars>> = "*_before_supply_floors",
    } }
    shape! { Levels at "series().bedrock.awake.capital.cost_basis_above_p95_floor" {
        p10: SeriesPattern1<Option<Dollars>> = "*_p10",
        p20: SeriesPattern1<Option<Dollars>> = "*_p20",
        p30: SeriesPattern1<Option<Dollars>> = "*_p30",
        p40: SeriesPattern1<Option<Dollars>> = "*_p40",
        median: SeriesPattern1<Option<Dollars>> = "*_median",
        p60: SeriesPattern1<Option<Dollars>> = "*_p60",
        p70: SeriesPattern1<Option<Dollars>> = "*_p70",
        p80: SeriesPattern1<Option<Dollars>> = "*_p80",
        p90: SeriesPattern1<Option<Dollars>> = "*_p90",
    } }
    shape! { BedrockPercentiles at "series().bedrock.awake.capital.in_loss_share_threshold_block_count" {
        p95: SeriesPattern1<Option<NullableCount>> = "*_p95_block_count",
        p98: SeriesPattern1<Option<NullableCount>> = "*_p98_block_count",
        p99: SeriesPattern1<Option<NullableCount>> = "*_p99_block_count",
        p99_5: SeriesPattern1<Option<NullableCount>> = "*_p99_5_block_count",
        p99_9: SeriesPattern1<Option<NullableCount>> = "*_p99_9_block_count",
        p99_99: SeriesPattern1<Option<NullableCount>> = "*_p99_99_block_count",
        p99_999: SeriesPattern1<Option<NullableCount>> = "*_p99_999_block_count",
    } }
    shape! { Percentiles<A> at "series().bedrock.awake.capital.floor" {
        p95: SeriesPattern1<A> = "*_p95",
        p98: SeriesPattern1<A> = "*_p98",
        p99: SeriesPattern1<A> = "*_p99",
        p99_5: SeriesPattern1<A> = "*_p99_5",
        p99_9: SeriesPattern1<A> = "*_p99_9",
        p99_99: SeriesPattern1<A> = "*_p99_99",
        p99_999: SeriesPattern1<A> = "*_p99_999",
    } }
    shape! { ProfitPercentiles at "series().bedrock.awake.capital.in_profit_share_threshold" {
        p5: SeriesPattern1<Option<Percent>> = "*_p5",
        p2: SeriesPattern1<Option<Percent>> = "*_p2",
        p1: SeriesPattern1<Option<Percent>> = "*_p1",
        p0_5: SeriesPattern1<Option<Percent>> = "*_p0_5",
        p0_1: SeriesPattern1<Option<Percent>> = "*_p0_1",
        p0_01: SeriesPattern1<Option<Percent>> = "*_p0_01",
        p0_001: SeriesPattern1<Option<Percent>> = "*_p0_001",
    } }
    shape! { CointimePriceWithRatio at "series().cointime.prices.true_market_mean" {
        value: SeriesPattern1<Option<Dollars>> = "*",
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio",
        aviv: SeriesPattern1<Option<Multiple>> = "aviv",
        aviv_nupl: SeriesPattern1<Option<Ratio>> = "aviv_nupl",
    } }
    shape! { CointimePriceWithMvrv at "series().cointime.prices.active" {
        value: SeriesPattern1<Option<Dollars>> = "*_price",
        ratio: SeriesPattern1<Option<Multiple>> = "*_price_ratio",
        mvrv: SeriesPattern1<Option<Multiple>> = "*_mvrv",
    } }
    shape! { Prices at "series().cointime.prices" {
        vaulted: CointimePriceWithMvrv = "vaulted",
        active: CointimePriceWithMvrv = "active",
        true_market_mean: CointimePriceWithRatio = "true_market_mean",
        cointime: CointimePriceWithMvrv = "cointime",
        transferred: SeriesPattern1<Option<Dollars>> = "transferred_*",
        balanced: SeriesPattern1<Option<Dollars>> = "balanced_*",
        terminal: SeriesPattern1<Option<Dollars>> = "terminal_*",
        cvdd: SeriesPattern1<Option<Dollars>> = "cvdd",
        delta: SeriesPattern1<Option<Dollars>> = "delta_*",
    } }
    shape! { Caps at "series().cointime.caps" {
        thermo: SeriesPattern1<Option<Dollars>> = "thermo_*",
        investor: SeriesPattern1<Option<Dollars>> = "investor_*",
        active: SeriesPattern1<Option<Dollars>> = "active_*",
        vaulted: SeriesPattern1<Option<Dollars>> = "vaulted_*",
        cointime: SeriesPattern1<Option<Dollars>> = "cointime_*",
        investorness: SeriesPattern1<Option<Percent>> = "investorness",
        producerness: SeriesPattern1<Option<Percent>> = "producerness",
    } }
    shape! { Velocity at "series().supply.velocity" {
        btc: SeriesPattern1<Option<Ratio>> = "*_btc",
        usd: SeriesPattern1<Option<Ratio>> = "*_usd",
    } }
    shape! { Adjusted at "series().cointime.adjusted" {
        inflation_rate: SeriesPattern1<Option<Percent>> = "*_inflation_rate",
        velocity: Velocity = "*_velocity",
    } }
    shape! { BandCapital at "series().profitability.all.loss_0_to_10_percent.capital" {
        total: SeriesPattern1<Option<Dollars>> = "*_capital",
        realized_cap: SeriesPattern1<Option<Dollars>> = "*_realized_cap",
        share: SeriesPattern1<Option<Percent>> = "*_capital_share",
    } }
    shape! { RealizedToMarketCap at "series().holders.realized_to_market_cap" {
        profit: SeriesPattern1<Option<Percent>> = "realized_profit_*",
        loss: SeriesPattern1<Option<Percent>> = "realized_loss_*",
    } }
    shape! { Density at "series().holders.all.cost_basis.capital_density" {
        total: SeriesPattern1<Option<Percent>> = "*",
        in_profit: SeriesPattern1<Option<Percent>> = "*_in_profit",
        in_loss: SeriesPattern1<Option<Percent>> = "*_in_loss",
    } }
    shape! { PriceWithMvrv at "series().holders.all.cost_basis.by_coin.avg" {
        value: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_avg",
        ratio: SeriesPattern1<Option<Multiple>> = "*_cost_basis_by_coin_avg_ratio",
        mvrv: SeriesPattern1<Option<Multiple>> = "*_mvrv",
    } }
    shape! { CostBasisByCoin at "series().holders.all.cost_basis.by_coin" {
        avg: PriceWithMvrv = "*",
        realized_price: SeriesPattern1<Option<Dollars>> = "*_realized_price",
        p5: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p5",
        p10: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p10",
        p15: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p15",
        p20: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p20",
        p25: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p25",
        p30: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p30",
        p35: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p35",
        p40: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p40",
        p45: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p45",
        median: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_median",
        p55: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p55",
        p60: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p60",
        p65: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p65",
        p70: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p70",
        p75: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p75",
        p80: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p80",
        p85: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p85",
        p90: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p90",
        p95: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_p95",
        median_realized_price: SeriesPattern1<Option<Dollars>> = "*_median_realized_price",
    } }
    shape! { Unrealized at "series().holders.all.unrealized" {
        profit: SeriesPattern1<Option<Dollars>> = "*_unrealized_profit",
        loss: SeriesPattern1<Option<Dollars>> = "*_unrealized_loss",
        net_pnl: SeriesPattern1<Option<Dollars>> = "*_net_unrealized_pnl",
        gross_pnl: SeriesPattern1<Option<Dollars>> = "*_gross_unrealized_pnl",
        nupl: SeriesPattern1<Option<Ratio>> = "*_nupl",
    } }
    shape! { Part at "series().holders.all.capital.in_loss" {
        value: SeriesPattern1<Option<Dollars>> = "*",
        share: SeriesPattern1<Option<Percent>> = "*_share",
    } }
    shape! { AllSupplyInLoss at "series().holders.all.supply.in_loss" {
        btc: SeriesPattern1<Option<Bitcoin>> = "*_supply_in_loss",
        usd: SeriesPattern1<Option<Dollars>> = "*_supply_in_loss_usd",
        market_cap: SeriesPattern1<Option<Dollars>> = "*_market_cap_in_loss",
        share: SeriesPattern1<Option<Percent>> = "*_supply_in_loss_share",
    } }
    shape! { SupplyInProfit at "series().holders.all.supply.in_profit" {
        btc: SeriesPattern1<Option<Bitcoin>> = "*_supply_in_profit",
        usd: SeriesPattern1<Option<Dollars>> = "*_supply_in_profit_usd",
        market_cap: SeriesPattern1<Option<Dollars>> = "*_market_cap_in_profit",
        share: SeriesPattern1<Option<Percent>> = "*_supply_in_profit_share",
    } }
    shape! { HoldersSpotValue at "series().holders.all.supply.total" {
        btc: SeriesPattern1<Option<Bitcoin>> = "*",
        usd: SeriesPattern1<Option<Dollars>> = "*_usd",
        market_cap: SeriesPattern1<Option<Dollars>> = "market_cap",
    } }
    shape! { AddressesHolding at "series().addresses.holding" {
        _1m_sats: SeriesPattern1<Count> = "*_1m_sats_address_count",
        _10m_sats: SeriesPattern1<Count> = "*_10m_sats_address_count",
        _1_btc: SeriesPattern1<Count> = "*_1_btc_address_count",
        _10_btc: SeriesPattern1<Count> = "*_10_btc_address_count",
        _100_btc: SeriesPattern1<Count> = "*_100_btc_address_count",
        _1k_btc: SeriesPattern1<Count> = "*_1k_btc_address_count",
        _10k_btc: SeriesPattern1<Count> = "*_10k_btc_address_count",
    } }
    shape! { ExposedCount at "series().addresses.balances._0_sats.exposed" {
        count: SeriesPattern1<Count> = "*",
    } }
    shape! { FundedTotal at "series().addresses.exposed.count" {
        funded: SeriesPattern1<Count> = "*_funded_exposed_address_count",
        total: SeriesPattern1<Count> = "*_total_exposed_address_count",
    } }
    shape! { RespentCount at "series().addresses.respent.count" {
        funded: SeriesPattern1<Count> = "*_funded_respent_address_count",
        total: SeriesPattern1<Count> = "*_total_respent_address_count",
    } }
    shape! { PredicateSupply at "series().addresses.exposed.supply" {
        btc: SeriesPattern1<Option<Bitcoin>> = "*_supply",
        usd: SeriesPattern1<Option<Dollars>> = "*_supply_usd",
        market_cap: SeriesPattern1<Option<Dollars>> = "*_market_cap",
        share: SeriesPattern1<Option<Percent>> = "*_supply_share",
    } }
    shape! { BalanceExposed at "series().addresses.balances._100_to_1k_btc.exposed" {
        count: SeriesPattern1<Count> = "*_count",
        supply: PredicateSupply = "*",
    } }
    shape! { TopExposed at "series().addresses.exposed.top" {
        _1: PredicateSupply = "top_1_*",
        _10: PredicateSupply = "top_10_*",
        _100: PredicateSupply = "top_100_*",
        _1k: PredicateSupply = "top_1k_*",
        _10k: PredicateSupply = "top_10k_*",
        _100k: PredicateSupply = "top_100k_*",
        _1m: PredicateSupply = "top_1m_*",
    } }
    shape! { LastSigned at "series().addresses.exposed.last_signed" {
        _2009: PredicateSupply = "*_2009_exposed_address",
        _2010: PredicateSupply = "*_2010_exposed_address",
        _2011: PredicateSupply = "*_2011_exposed_address",
        _2012: PredicateSupply = "*_2012_exposed_address",
        _2013: PredicateSupply = "*_2013_exposed_address",
        _2014: PredicateSupply = "*_2014_exposed_address",
        _2015: PredicateSupply = "*_2015_exposed_address",
        _2016: PredicateSupply = "*_2016_exposed_address",
        _2017: PredicateSupply = "*_2017_exposed_address",
        _2018: PredicateSupply = "*_2018_exposed_address",
        _2019: PredicateSupply = "*_2019_exposed_address",
        _2020: PredicateSupply = "*_2020_exposed_address",
        _2021: PredicateSupply = "*_2021_exposed_address",
        _2022: PredicateSupply = "*_2022_exposed_address",
        _2023: PredicateSupply = "*_2023_exposed_address",
        _2024: PredicateSupply = "*_2024_exposed_address",
        _2025: PredicateSupply = "*_2025_exposed_address",
        _2026: PredicateSupply = "*_2026_exposed_address",
        _2027: PredicateSupply = "*_2027_exposed_address",
        _2028: PredicateSupply = "*_2028_exposed_address",
    } }
    shape! { ReusedCount at "series().addresses.reused.count" {
        funded: SeriesPattern1<Count> = "*_funded_reused_address_count",
        total: SeriesPattern1<Count> = "*_total_reused_address_count",
    } }
    shape! { TimeUnspent at "series().age.unspent" {
        _1h: SeriesPattern1<Option<Percent>> = "*_1h_share",
        _1d: SeriesPattern1<Option<Percent>> = "*_1d_share",
        _1w: SeriesPattern1<Option<Percent>> = "*_1w_share",
        _1m: SeriesPattern1<Option<Percent>> = "*_1m_share",
        _2m: SeriesPattern1<Option<Percent>> = "*_2m_share",
        _3m: SeriesPattern1<Option<Percent>> = "*_3m_share",
        _4m: SeriesPattern1<Option<Percent>> = "*_4m_share",
        _5m: SeriesPattern1<Option<Percent>> = "*_5m_share",
        _6m: SeriesPattern1<Option<Percent>> = "*_6m_share",
        _9m: SeriesPattern1<Option<Percent>> = "*_9m_share",
        _1y: SeriesPattern1<Option<Percent>> = "*_1y_share",
        _18m: SeriesPattern1<Option<Percent>> = "*_18m_share",
        _2y: SeriesPattern1<Option<Percent>> = "*_2y_share",
        _3y: SeriesPattern1<Option<Percent>> = "*_3y_share",
        _4y: SeriesPattern1<Option<Percent>> = "*_4y_share",
        _5y: SeriesPattern1<Option<Percent>> = "*_5y_share",
        _6y: SeriesPattern1<Option<Percent>> = "*_6y_share",
        _7y: SeriesPattern1<Option<Percent>> = "*_7y_share",
        _8y: SeriesPattern1<Option<Percent>> = "*_8y_share",
        _10y: SeriesPattern1<Option<Percent>> = "*_10y_share",
        _12y: SeriesPattern1<Option<Percent>> = "*_12y_share",
        _15y: SeriesPattern1<Option<Percent>> = "*_15y_share",
    } }
    shape! { SupplyShare at "series().age.unmoved.supply_share" {
        _1y: SeriesPattern1<Option<Percent>> = "*_1y_supply_share",
        _2y: SeriesPattern1<Option<Percent>> = "*_2y_supply_share",
        _3y: SeriesPattern1<Option<Percent>> = "*_3y_supply_share",
        _4y: SeriesPattern1<Option<Percent>> = "*_4y_supply_share",
        _5y: SeriesPattern1<Option<Percent>> = "*_5y_supply_share",
        _6y: SeriesPattern1<Option<Percent>> = "*_6y_supply_share",
        _7y: SeriesPattern1<Option<Percent>> = "*_7y_supply_share",
        _8y: SeriesPattern1<Option<Percent>> = "*_8y_supply_share",
        _10y: SeriesPattern1<Option<Percent>> = "*_10y_supply_share",
        _12y: SeriesPattern1<Option<Percent>> = "*_12y_supply_share",
    } }
    shape! { ByCoin at "series().entry.discount.cost_basis.by_coin" {
        avg: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_coin_avg",
        realized_price: SeriesPattern1<Option<Dollars>> = "*_realized_price",
    } }
    shape! { CohortCostBasis at "series().entry.discount.cost_basis" {
        by_coin: ByCoin = "*",
    } }
    shape! { CreationUnrealized at "series().entry.discount.unrealized" {
        profit: SeriesPattern1<Option<Dollars>> = "*_unrealized_profit",
        loss: SeriesPattern1<Option<Dollars>> = "*_unrealized_loss",
        net_pnl: SeriesPattern1<Option<Dollars>> = "*_net_unrealized_pnl",
    } }
    shape! { InLoss at "series().entry.discount.supply.in_loss" {
        btc: SeriesPattern1<Option<Bitcoin>> = "*_supply_in_loss",
        usd: SeriesPattern1<Option<Dollars>> = "*_supply_in_loss_usd",
        market_cap: SeriesPattern1<Option<Dollars>> = "*_market_cap_in_loss",
    } }
    shape! { InProfit at "series().entry.discount.supply.in_profit" {
        btc: SeriesPattern1<Option<Bitcoin>> = "*_supply_in_profit",
        usd: SeriesPattern1<Option<Dollars>> = "*_supply_in_profit_usd",
        market_cap: SeriesPattern1<Option<Dollars>> = "*_market_cap_in_profit",
    } }
    shape! { AddressesWindows at "series().addresses.capital.delta.percent" {
        _24h: SeriesPattern1<Option<Percent>> = "*_24h_percent",
        _1w: SeriesPattern1<Option<Percent>> = "*_1w_percent",
        _1m: SeriesPattern1<Option<Percent>> = "*_1m_percent",
        _1y: SeriesPattern1<Option<Percent>> = "*_1y_percent",
    } }
    shape! { PowerLaw at "series().market.power_law" {
        burger: SeriesPattern1<Option<Dollars>> = "burger_*",
        burger_floor: SeriesPattern1<Option<Dollars>> = "burger_*_floor",
        mooij_floor: SeriesPattern1<Option<Dollars>> = "mooij_*_floor",
        rainbow_lowest_band: SeriesPattern1<Option<Dollars>> = "rainbow_lowest_band",
        sminston_floor: SeriesPattern1<Option<Dollars>> = "sminston_*_floor",
    } }
    shape! { PiCycle at "series().market.pi_cycle" {
        sma_111d: SeriesPattern1<Option<Dollars>> = "*_111d",
        sma_111d_ratio: SeriesPattern1<Option<Multiple>> = "*_111d_ratio",
        sma_350d: SeriesPattern1<Option<Dollars>> = "*_350d",
        sma_350d_ratio: SeriesPattern1<Option<Multiple>> = "*_350d_ratio",
        line: SeriesPattern1<Option<Dollars>> = "pi_cycle_top_line",
        top: SeriesPattern1<Option<Multiple>> = "pi_cycle_top",
    } }
    shape! { MarketPriceWithRatio at "series().market.sma._200d" {
        value: SeriesPattern1<Option<Dollars>> = "*",
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio",
        mayer_multiple: SeriesPattern1<Option<Multiple>> = "mayer_multiple",
    } }
    shape! { PriceWithRatio at "series().market.ema._13d" {
        value: SeriesPattern1<Option<Dollars>> = "*",
        ratio: SeriesPattern1<Option<Multiple>> = "*_ratio",
    } }
    shape! { CostBasisByDollar at "series().holders.all.cost_basis.by_dollar" {
        avg: PriceWithRatio = "*_cost_basis_by_dollar_avg",
        capitalized_price: SeriesPattern1<Option<Dollars>> = "*_capitalized_price",
        p5: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p5",
        p10: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p10",
        p15: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p15",
        p20: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p20",
        p25: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p25",
        p30: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p30",
        p35: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p35",
        p40: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p40",
        p45: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p45",
        median: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_median",
        p55: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p55",
        p60: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p60",
        p65: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p65",
        p70: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p70",
        p75: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p75",
        p80: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p80",
        p85: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p85",
        p90: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p90",
        p95: SeriesPattern1<Option<Dollars>> = "*_cost_basis_by_dollar_p95",
        median_capitalized_price: SeriesPattern1<Option<Dollars>> = "*_median_capitalized_price",
    } }
    shape! { CostBasis at "series().coinflow.cohorts.all.mobile.cost_basis" {
        by_coin: CostBasisByCoin = "*",
        by_dollar: CostBasisByDollar = "*",
        supply_density: Density = "*_supply_density",
        capital_density: Density = "*_capital_density",
    } }
    shape! { HoldersCostBasis at "series().holders.all.cost_basis" {
        by_coin: CostBasisByCoin = "*",
        by_dollar: CostBasisByDollar = "*",
        min: SeriesPattern1<Option<Dollars>> = "*_cost_basis_min",
        max: SeriesPattern1<Option<Dollars>> = "*_cost_basis_max",
        supply_density: Density = "*_supply_density",
        capital_density: Density = "*_capital_density",
    } }
    shape! { Ema<A> at "series().market.ema" {
        _1w: PriceWithRatio = "*_1w",
        _8d: PriceWithRatio = "*_8d",
        _13d: PriceWithRatio = "*_13d",
        _21d: PriceWithRatio = "*_21d",
        _1m: PriceWithRatio = "*_1m",
        _34d: PriceWithRatio = "*_34d",
        _50d: PriceWithRatio = "*_50d",
        _55d: PriceWithRatio = "*_55d",
        _89d: PriceWithRatio = "*_89d",
        _144d: PriceWithRatio = "*_144d",
        _200d: A = "*_200d",
        _1y: PriceWithRatio = "*_1y",
        _2y: PriceWithRatio = "*_2y",
        _200w: PriceWithRatio = "*_200w",
        _4y: PriceWithRatio = "*_4y",
    } }
    shape! { PriceMinMax at "series().market.range.max" {
        _1w: SeriesPattern1<Option<Dollars>> = "*_1w",
        _1m: SeriesPattern1<Option<Dollars>> = "*_1m",
        _1y: SeriesPattern1<Option<Dollars>> = "*_1y",
    } }
    shape! { MarketRange at "series().market.range" {
        min: PriceMinMax = "*_min",
        max: PriceMinMax = "*_max",
    } }
    shape! { ByLookbackPeriod at "series().market.returns" {
        _24h: SeriesPattern1<Option<Percent>> = "*_24h",
        _1w: SeriesPattern1<Option<Percent>> = "*_1w",
        _1m: SeriesPattern1<Option<Percent>> = "*_1m",
        _3m: SeriesPattern1<Option<Percent>> = "*_3m",
        _6m: SeriesPattern1<Option<Percent>> = "*_6m",
        _1y: SeriesPattern1<Option<Percent>> = "*_1y",
        _2y: SeriesPattern1<Option<Percent>> = "*_2y",
        _3y: SeriesPattern1<Option<Percent>> = "*_3y",
        _4y: SeriesPattern1<Option<Percent>> = "*_4y",
        _5y: SeriesPattern1<Option<Percent>> = "*_5y",
        _6y: SeriesPattern1<Option<Percent>> = "*_6y",
        _8y: SeriesPattern1<Option<Percent>> = "*_8y",
        _10y: SeriesPattern1<Option<Percent>> = "*_10y",
    } }
    shape! { Ath at "series().market.ath" {
        high: SeriesPattern1<Option<Dollars>> = "*_ath",
        drawdown: SeriesPattern1<Option<Percent>> = "*_drawdown",
        days_since: SeriesPattern1<Option<Days>> = "days_since_*_ath",
        days_between_max: SeriesPattern1<Option<Days>> = "days_between_*_ath_max",
    } }
    shape! { Market at "series().market" {
        ath: Ath = "*",
        returns: ByLookbackPeriod = "*_return",
        range: MarketRange = "*",
        sma: Ema<MarketPriceWithRatio> = "*_sma",
        pi_cycle: PiCycle = "*_sma",
        ema: Ema<PriceWithRatio> = "*_ema",
        power_law: PowerLaw = "power_law",
    } }
    shape! { UtxoSetSeries at "series().utxo_set" {
        supply: SeriesPattern1<Option<Bitcoin>> = "*",
        count: SeriesPattern1<Count> = "utxo_count",
    } }
    shape! { SpotValue at "series().patoshi.supply" {
        btc: SeriesPattern1<Option<Bitcoin>> = "*_supply",
        usd: SeriesPattern1<Option<Dollars>> = "*_supply_usd",
        market_cap: SeriesPattern1<Option<Dollars>> = "*_market_cap",
    } }
    shape! { CointimeSupply at "series().cointime.supply" {
        vaulted: SpotValue = "*",
        hodled_or_lost: SpotValue = "hodled_or_lost",
        active: SpotValue = "active",
    } }
    shape! { Side at "series().coinflow.age_ranges._10y_to_12y.immobile" {
        supply: SpotValue = "*",
    } }
    shape! { Range at "series().coinflow.age_ranges._10y_to_12y" {
        spending_rate: SeriesPattern1<Option<PerDay>> = "*_spending_rate",
        spending_exposure: SeriesPattern1<Option<Float>> = "*_spending_exposure",
        mobility: SeriesPattern1<Option<Ratio>> = "*_mobility",
        mobile: Side = "*_mobile",
        immobile: Side = "*_immobile",
    } }
    shape! { BandSupply at "series().profitability.all.loss_0_to_10_percent.supply" {
        total: SpotValue = "*",
        share: SeriesPattern1<Option<Percent>> = "*_supply_share",
    } }
    shape! { Band at "series().profitability.all.loss_0_to_10_percent" {
        supply: BandSupply = "*",
        capital: BandCapital = "*",
    } }
    shape! { ProfitabilityRange at "series().profitability.all" {
        profit_over_1000_percent: Band = "*_profit_over_1000_percent",
        profit_500_to_1000_percent: Band = "*_profit_500_to_1000_percent",
        profit_300_to_500_percent: Band = "*_profit_300_to_500_percent",
        profit_200_to_300_percent: Band = "*_profit_200_to_300_percent",
        profit_100_to_200_percent: Band = "*_profit_100_to_200_percent",
        profit_90_to_100_percent: Band = "*_profit_90_to_100_percent",
        profit_80_to_90_percent: Band = "*_profit_80_to_90_percent",
        profit_70_to_80_percent: Band = "*_profit_70_to_80_percent",
        profit_60_to_70_percent: Band = "*_profit_60_to_70_percent",
        profit_50_to_60_percent: Band = "*_profit_50_to_60_percent",
        profit_40_to_50_percent: Band = "*_profit_40_to_50_percent",
        profit_30_to_40_percent: Band = "*_profit_30_to_40_percent",
        profit_20_to_30_percent: Band = "*_profit_20_to_30_percent",
        profit_10_to_20_percent: Band = "*_profit_10_to_20_percent",
        profit_0_to_10_percent: Band = "*_profit_0_to_10_percent",
        loss_0_to_10_percent: Band = "*_loss_0_to_10_percent",
        loss_10_to_20_percent: Band = "*_loss_10_to_20_percent",
        loss_20_to_30_percent: Band = "*_loss_20_to_30_percent",
        loss_30_to_40_percent: Band = "*_loss_30_to_40_percent",
        loss_40_to_50_percent: Band = "*_loss_40_to_50_percent",
        loss_50_to_60_percent: Band = "*_loss_50_to_60_percent",
        loss_60_to_70_percent: Band = "*_loss_60_to_70_percent",
        loss_70_to_80_percent: Band = "*_loss_70_to_80_percent",
        loss_80_to_90_percent: Band = "*_loss_80_to_90_percent",
        loss_90_to_100_percent: Band = "*_loss_90_to_100_percent",
    } }
    shape! { Profitability at "series().profitability" {
        all: ProfitabilityRange = "",
        sth: ProfitabilityRange = "*",
        lth: ProfitabilityRange = "lth",
    } }
    shape! { NeverSpent at "series().addresses.exposed.never_spent" {
        _2009: SpotValue = "first_funded_2009_*",
        _2010: SpotValue = "first_funded_2010_*",
        _2011: SpotValue = "first_funded_2011_*",
        _2012: SpotValue = "first_funded_2012_*",
        _2013: SpotValue = "first_funded_2013_*",
        _2014: SpotValue = "first_funded_2014_*",
        _2015: SpotValue = "first_funded_2015_*",
        _2016: SpotValue = "first_funded_2016_*",
        _2017: SpotValue = "first_funded_2017_*",
        _2018: SpotValue = "first_funded_2018_*",
        _2019: SpotValue = "first_funded_2019_*",
        _2020: SpotValue = "first_funded_2020_*",
        _2021: SpotValue = "first_funded_2021_*",
        _2022: SpotValue = "first_funded_2022_*",
        _2023: SpotValue = "first_funded_2023_*",
        _2024: SpotValue = "first_funded_2024_*",
        _2025: SpotValue = "first_funded_2025_*",
        _2026: SpotValue = "first_funded_2026_*",
        _2027: SpotValue = "first_funded_2027_*",
        _2028: SpotValue = "first_funded_2028_*",
    } }
    shape! { Concentration at "series().pools.concentration" {
        top1: SeriesPattern15<Count32> = "top_1_*",
        top2: SeriesPattern15<Count32> = "top_2_*",
        top3: SeriesPattern15<Count32> = "top_3_*",
        top4: SeriesPattern15<Count32> = "top_4_*",
        top5: SeriesPattern15<Count32> = "top_5_*",
        top6: SeriesPattern15<Count32> = "top_6_*",
    } }
    shape! { HashPriceValue<A> at "series().mining.hash_price" {
        value: SeriesPattern1<A> = "*",
        atl: SeriesPattern1<A> = "*_atl",
        rebound: SeriesPattern1<Option<Percent>> = "*_rebound",
    } }
    shape! { HashRateSma at "series().mining.hashrate.sma" {
        _1w: SeriesPattern1<Option<Hashrate>> = "*_1w",
        _1m: SeriesPattern1<Option<Hashrate>> = "*_1m",
        _2m: SeriesPattern1<Option<Hashrate>> = "*_2m",
        _1y: SeriesPattern1<Option<Hashrate>> = "*_1y",
    } }
    shape! { Rate at "series().mining.hashrate" {
        value: SeriesPattern1<Option<Hashrate>> = "*",
        sma: HashRateSma = "*_sma",
        ath: SeriesPattern1<Option<Hashrate>> = "*_ath",
        drawdown: SeriesPattern1<Option<Percent>> = "*_drawdown",
    } }
    shape! { MiningAverageFee at "series().mining.rewards.fees.per_transaction._1m" {
        sats: SeriesPattern1<Option<SatsFract>> = "*",
        usd: SeriesPattern1<Option<Dollars>> = "*_usd",
    } }
    shape! { AverageFee at "series().mining.rewards.fees.per_transaction" {
        sats: SeriesPattern1<Option<SatsFract>> = "*",
        usd: SeriesPattern1<Option<Dollars>> = "*_usd",
        _24h: MiningAverageFee = "*_24h",
        _1w: MiningAverageFee = "*_1w",
        _1m: MiningAverageFee = "*_1m",
        _1y: MiningAverageFee = "*_1y",
    } }
    shape! { EffectiveFeeRate at "series().transactions.fees.effective_fee_rate" {
        tx: SeriesPattern27<Option<FeeRate>> = "*",
        min: SeriesPattern25<Option<FeeRate>> = "*_low_estimate",
        max: SeriesPattern25<Option<FeeRate>> = "*_high_estimate",
        p10: SeriesPattern8<Option<FeeRate>> = "*_p10",
        p25: SeriesPattern8<Option<FeeRate>> = "*_p25",
        median: SeriesPattern8<Option<FeeRate>> = "*_median",
        p75: SeriesPattern8<Option<FeeRate>> = "*_p75",
        p90: SeriesPattern8<Option<FeeRate>> = "*_p90",
    } }
    shape! { Fee at "series().transactions.fees.fee" {
        tx: SeriesPattern27<Sats> = "*",
        min: SeriesPattern2<Sats> = "*_min",
        max: SeriesPattern2<Sats> = "*_max",
        p10: SeriesPattern8<Sats> = "*_p10",
        p25: SeriesPattern8<Sats> = "*_p25",
        median: SeriesPattern8<Sats> = "*_median",
        p75: SeriesPattern8<Sats> = "*_p75",
        p90: SeriesPattern8<Sats> = "*_p90",
    } }
    shape! { Value at "series().addresses.avg_balance" {
        btc: SeriesPattern1<Option<Bitcoin>> = "*",
        usd: SeriesPattern1<Option<Dollars>> = "*_usd",
    } }
    shape! { AwakeEntrySupply<A> at "series().bedrock.awake.entry_supply" {
        below_p99_9_floor: BelowP99_9Floor = "*",
        #[deprecated(note = "Use `../supply.entry_supply.between_p95_and_p98_floors`: the same series, by their current ids.")]
        between_p95_and_p98_floors: A = "between_p95_and_p98_floors",
        #[deprecated(note = "Use `../supply.entry_supply.between_p95_and_p98_floors`: the same series, by their current ids.")]
        p95_to_p98: Value = "*_supply_p95_to_p98",
        #[deprecated(note = "Use `../supply.entry_supply.between_p98_and_p99_floors`: the same series, by their current ids.")]
        between_p98_and_p99_floors: A = "between_p98_and_p99_floors",
        #[deprecated(note = "Use `../supply.entry_supply.between_p98_and_p99_floors`: the same series, by their current ids.")]
        p98_to_p99: Value = "*_supply_p98_to_p99",
        #[deprecated(note = "Use `../supply.entry_supply.between_p99_and_p99_5_floors`: the same series, by their current ids.")]
        between_p99_and_p99_5_floors: A = "between_p99_and_p99_5_floors",
        #[deprecated(note = "Use `../supply.entry_supply.between_p99_and_p99_5_floors`: the same series, by their current ids.")]
        p99_to_p99_5: Value = "*_supply_p99_to_p99_5",
        #[deprecated(note = "Use `../supply.entry_supply.between_p99_5_and_p99_9_floors`: the same series, by their current ids.")]
        between_p99_5_and_p99_9_floors: A = "between_p99_5_and_p99_9_floors",
        #[deprecated(note = "Use `../supply.entry_supply.between_p99_5_and_p99_9_floors`: the same series, by their current ids.")]
        p99_5_to_p99_9: Value = "*_supply_p99_5_to_p99_9",
        #[deprecated(note = "Use `below_p99_9_floor`: the same series, by their current ids.")]
        below_p99_9: Value = "*_supply_below_p99_9",
    } }
    shape! { CapitalEntrySupply at "series().bedrock.awake.capital.entry_supply" {
        cost_basis_above_p95_floor_above_p90: Value = "*_cost_basis_above_p95_capital_floor_above_p90",
        cost_basis_above_p95_floor_between_p80_and_p90: Value = "*_cost_basis_above_p95_capital_floor_between_p80_and_p90",
        cost_basis_above_p95_floor_between_p70_and_p80: Value = "*_cost_basis_above_p95_capital_floor_between_p70_and_p80",
        cost_basis_above_p95_floor_between_p60_and_p70: Value = "*_cost_basis_above_p95_capital_floor_between_p60_and_p70",
        cost_basis_above_p95_floor_between_median_and_p60: Value = "*_cost_basis_above_p95_capital_floor_between_median_and_p60",
        cost_basis_above_p95_floor_between_p40_and_median: Value = "*_cost_basis_above_p95_capital_floor_between_p40_and_median",
        cost_basis_above_p95_floor_between_p30_and_p40: Value = "*_cost_basis_above_p95_capital_floor_between_p30_and_p40",
        cost_basis_above_p95_floor_between_p20_and_p30: Value = "*_cost_basis_above_p95_capital_floor_between_p20_and_p30",
        cost_basis_above_p95_floor_between_p10_and_p20: Value = "*_cost_basis_above_p95_capital_floor_between_p10_and_p20",
        cost_basis_above_p95_floor_below_p10: Value = "*_cost_basis_above_p95_capital_floor_below_p10",
        between_p95_and_p98_floors: Value = "*_between_p95_and_p98_capital_floors",
        between_p98_and_p99_floors: Value = "*_between_p98_and_p99_capital_floors",
        between_p99_and_p99_5_floors: Value = "*_between_p99_and_p99_5_capital_floors",
        between_p99_5_and_p99_9_floors: Value = "*_between_p99_5_and_p99_9_capital_floors",
        between_p99_9_and_p99_99_floors: Value = "*_between_p99_9_and_p99_99_capital_floors",
        between_p99_99_and_p99_999_floors: Value = "*_between_p99_99_and_p99_999_capital_floors",
        below_p99_999_floor: Value = "*_below_p99_999_capital_floor",
        before_floors: Value = "*_before_capital_floors",
    } }
    shape! { BedrockCapital at "series().bedrock.awake.capital" {
        in_profit_share_threshold: ProfitPercentiles = "*_capital_in_profit_share_threshold",
        in_loss_share_threshold: Percentiles<Option<Percent>> = "*_capital_in_loss_share_threshold",
        in_loss_share_threshold_block_count: BedrockPercentiles = "*_capital_in_loss_share_threshold",
        in_loss_share_depth: SeriesPattern1<Option<NullableCount>> = "*_capital_in_loss_share_depth",
        in_profit_share_rank: SeriesPattern15<Option<Ratio>> = "*_capital_in_profit_share_rank",
        in_profit_share_low: SeriesPattern15<Option<Percent>> = "*_capital_in_profit_share_low",
        in_profit_share_low_rank: SeriesPattern15<Option<Ratio>> = "*_capital_in_profit_share_low_rank",
        floor: Percentiles<Option<Dollars>> = "*_capital_floor",
        cost_basis_above_p95_floor: Levels = "*_cost_basis_above_p95_capital_floor",
        entry_supply: CapitalEntrySupply = "*_entry_supply",
        entry_capital: EntryLayers = "*_entry_capital",
    } }
    shape! { SupplyEntrySupply at "series().bedrock.awake.supply.entry_supply" {
        cost_basis_above_p95_floor_above_p90: Value = "*_cost_basis_above_p95_supply_floor_above_p90",
        cost_basis_above_p95_floor_between_p80_and_p90: Value = "*_cost_basis_above_p95_supply_floor_between_p80_and_p90",
        cost_basis_above_p95_floor_between_p70_and_p80: Value = "*_cost_basis_above_p95_supply_floor_between_p70_and_p80",
        cost_basis_above_p95_floor_between_p60_and_p70: Value = "*_cost_basis_above_p95_supply_floor_between_p60_and_p70",
        cost_basis_above_p95_floor_between_median_and_p60: Value = "*_cost_basis_above_p95_supply_floor_between_median_and_p60",
        cost_basis_above_p95_floor_between_p40_and_median: Value = "*_cost_basis_above_p95_supply_floor_between_p40_and_median",
        cost_basis_above_p95_floor_between_p30_and_p40: Value = "*_cost_basis_above_p95_supply_floor_between_p30_and_p40",
        cost_basis_above_p95_floor_between_p20_and_p30: Value = "*_cost_basis_above_p95_supply_floor_between_p20_and_p30",
        cost_basis_above_p95_floor_between_p10_and_p20: Value = "*_cost_basis_above_p95_supply_floor_between_p10_and_p20",
        cost_basis_above_p95_floor_below_p10: Value = "*_cost_basis_above_p95_supply_floor_below_p10",
        between_p95_and_p98_floors: Value = "*_between_p95_and_p98_supply_floors",
        between_p98_and_p99_floors: Value = "*_between_p98_and_p99_supply_floors",
        between_p99_and_p99_5_floors: Value = "*_between_p99_and_p99_5_supply_floors",
        between_p99_5_and_p99_9_floors: Value = "*_between_p99_5_and_p99_9_supply_floors",
        between_p99_9_and_p99_99_floors: Value = "*_between_p99_9_and_p99_99_supply_floors",
        between_p99_99_and_p99_999_floors: Value = "*_between_p99_99_and_p99_999_supply_floors",
        below_p99_999_floor: Value = "*_below_p99_999_supply_floor",
        before_floors: Value = "*_before_supply_floors",
    } }
    shape! { BedrockSupply at "series().bedrock.awake.supply" {
        in_profit_share_threshold: ProfitPercentiles = "*_supply_in_profit_share_threshold",
        in_loss_share_threshold: Percentiles<Option<Percent>> = "*_supply_in_loss_share_threshold",
        in_loss_share_threshold_block_count: BedrockPercentiles = "*_supply_in_loss_share_threshold",
        in_loss_share_depth: SeriesPattern1<Option<NullableCount>> = "*_supply_in_loss_share_depth",
        in_profit_share_rank: SeriesPattern15<Option<Ratio>> = "*_supply_in_profit_share_rank",
        in_profit_share_low: SeriesPattern15<Option<Percent>> = "*_supply_in_profit_share_low",
        in_profit_share_low_rank: SeriesPattern15<Option<Ratio>> = "*_supply_in_profit_share_low_rank",
        floor: Percentiles<Option<Dollars>> = "*_supply_floor",
        cost_basis_above_p95_floor: Levels = "*_cost_basis_above_p95_supply_floor",
        entry_supply: SupplyEntrySupply = "*_entry_supply",
        entry_capital: SupplyEntryCapital = "*_entry_capital",
    } }
    shape! { Mode<A> at "series().bedrock.awake" {
        supply: BedrockSupply = "*",
        capital: BedrockCapital = "*",
        entry_supply: AwakeEntrySupply<A> = "*_entry",
        entry_capital: AwakeEntryCapital = "*_entry_capital",
        #[deprecated(note = "Use `supply.in_profit_share_threshold`: the same series, by their current ids.")]
        supply_in_profit_share_threshold: SupplyInProfitShareThreshold = "*_supply_in_profit_share_threshold",
        #[deprecated(note = "Use `supply.in_loss_share_threshold`: the same series, by their current ids.")]
        supply_in_loss_share_threshold: Floor<Option<Percent>> = "*_supply_in_loss_share_threshold",
        #[deprecated(note = "Use `supply.in_profit_share_rank`: the same series, by their current ids.")]
        supply_in_profit_share_rank: SeriesPattern15<Option<Ratio>> = "*_supply_in_profit_share_rank",
        #[deprecated(note = "Use `supply.floor`: the same series, by their current ids.")]
        floor: Floor<Option<Dollars>> = "*_floor",
        #[deprecated(note = "Use `supply.cost_basis_above_p95_floor`: the same series, by their current ids.")]
        cost_basis_above_p95_floor: Levels = "*_cost_basis_above_p95_floor",
    } }
    shape! { Bedrock at "series().bedrock" {
        awake: Mode<AwakeEntrySupplyBetweenP95AndP98Floors> = "*_awake",
        mobile: Mode<MobileEntrySupplyBetweenP95AndP98Floors> = "*_mobile",
        unweighted: Mode<UnweightedEntrySupplyBetweenP95AndP98Floors> = "*_unweighted",
        plan: Plan = "*_plan",
        bottoms: Bottoms = "*",
    } }
    shape! { UnmovedSupply at "series().age.unmoved.supply" {
        _1y: Value = "*_1y_supply",
        _2y: Value = "*_2y_supply",
        _3y: Value = "*_3y_supply",
        _4y: Value = "*_4y_supply",
        _5y: Value = "*_5y_supply",
        _6y: Value = "*_6y_supply",
        _7y: Value = "*_7y_supply",
        _8y: Value = "*_8y_supply",
        _10y: Value = "*_10y_supply",
        _12y: Value = "*_12y_supply",
    } }
    shape! { OpReturnWindows at "series().op_return.fees.sum" {
        _24h: Value = "*_24h",
        _1w: Value = "*_1w",
        _1m: Value = "*_1m",
        _1y: Value = "*_1y",
    } }
    shape! { PoolFees at "series().pools._175btc.fees" {
        cumulative: Value = "*_cumulative",
        sum: OpReturnWindows = "*_sum",
        avg: OpReturnWindows = "*_avg",
    } }
    shape! { Amount at "series().pools._175btc.coinbase" {
        cumulative: Value = "*_cumulative",
        sum: OpReturnWindows = "*_sum",
    } }
    shape! { ValueFlow at "series().outputs.op_return_value" {
        block: Value = "*",
        cumulative: Value = "*_cumulative",
        sum: OpReturnWindows = "*_sum",
    } }
    shape! { Hidden at "series().addresses.hidden" {
        outflow: ValueFlow = "*",
    } }
    shape! { Activity at "series().addresses.balances._100_to_1k_btc.activity" {
        transfer_volume: ValueFlow = "*",
    } }
    shape! { TransferVolume at "series().age.unmoved.transfer_volume" {
        _1y: ValueFlow = "*_1y_transfer_volume",
        _2y: ValueFlow = "*_2y_transfer_volume",
        _3y: ValueFlow = "*_3y_transfer_volume",
        _4y: ValueFlow = "*_4y_transfer_volume",
        _5y: ValueFlow = "*_5y_transfer_volume",
        _6y: ValueFlow = "*_6y_transfer_volume",
        _7y: ValueFlow = "*_7y_transfer_volume",
        _8y: ValueFlow = "*_8y_transfer_volume",
        _10y: ValueFlow = "*_10y_transfer_volume",
        _12y: ValueFlow = "*_12y_transfer_volume",
    } }
    shape! { HoldersValueFlow at "series().holders.all.activity.transfer_volume" {
        block: Value = "*",
        cumulative: Value = "*_cumulative",
        sum: OpReturnWindows = "*_sum",
        in_profit: ValueFlow = "*_in_profit",
        in_loss: ValueFlow = "*_in_loss",
    } }
    shape! { Patoshi at "series().patoshi" {
        is_patoshi: SeriesPattern25<Boolean> = "is_*",
        supply: SpotValue = "*",
        outflow: ValueFlow = "*_outflow",
        last_outflow_height: SeriesPattern3<Height> = "*_last_outflow_height",
    } }
    shape! { Share at "series().op_return.tx_share" {
        cumulative: SeriesPattern1<Option<Percent>> = "*_cumulative",
        _24h: SeriesPattern1<Option<Percent>> = "*_24h",
        _1w: SeriesPattern1<Option<Percent>> = "*_1w",
        _1m: SeriesPattern1<Option<Percent>> = "*_1m",
        _1y: SeriesPattern1<Option<Percent>> = "*_1y",
    } }
    shape! { ValueFlowStats at "series().mining.rewards.fees" {
        block: Value = "*",
        cumulative: Value = "*_cumulative",
        sum: OpReturnWindows = "*_sum",
        avg: OpReturnWindows = "*_avg",
        min: OpReturnWindows = "*_min",
        max: OpReturnWindows = "*_max",
        p10: OpReturnWindows = "*_p10",
        p25: OpReturnWindows = "*_p25",
        median: OpReturnWindows = "*_median",
        p75: OpReturnWindows = "*_p75",
        p90: OpReturnWindows = "*_p90",
        per_transaction: AverageFee = "tx_fee_avg",
        share: Share = "fee_share",
    } }
    shape! { FeesSeries at "series().op_return.fees" {
        block: Value = "*_fees",
        cumulative: Value = "*_fees_cumulative",
        sum: OpReturnWindows = "*_fees_sum",
        chain_share: Share = "*_fee_chain_share",
    } }
    shape! { TxValue at "series().mining.rewards.subsidy" {
        block: Value = "*",
        cumulative: Value = "*_cumulative",
        sum: OpReturnWindows = "*_sum",
        share: Share = "*_share",
    } }
    shape! { Rewards at "series().mining.rewards" {
        coinbase: ValueFlow = "coinbase",
        subsidy: TxValue = "subsidy",
        puell_multiple: SeriesPattern1<Option<Multiple>> = "puell_multiple",
        stock_to_flow: SeriesPattern1<Option<Float>> = "*",
        stock_to_flow_price: SeriesPattern1<Option<Dollars>> = "*_price",
        fees: ValueFlowStats = "fees",
        unclaimed: ValueFlow = "unclaimed_rewards",
    } }
    shape! { Mining at "series().mining" {
        rewards: Rewards = "stock_to_flow",
        hashrate: Rate = "hashrate",
        hash_price: HashPriceValue<Option<HashPrice>> = "*_price",
        hash_value: HashPriceValue<Option<HashValue>> = "*_value",
    } }
    shape! { Halving at "series().blocks.halving" {
        epoch: SeriesPattern1<HalvingEpoch> = "*_epoch",
        blocks_to_halving: SeriesPattern1<Count> = "blocks_to_*",
        days_to_halving: SeriesPattern1<Option<Days>> = "days_to_*",
    } }
    shape! { BlocksDifficulty at "series().blocks.difficulty" {
        value: SeriesPattern1<Option<Difficulty>> = "*",
        hashrate: SeriesPattern1<Option<Hashrate>> = "*_hashrate",
        adjustment: SeriesPattern1<Option<Percent>> = "*_adjustment",
        epoch: SeriesPattern1<DifficultyEpoch> = "*_epoch",
        blocks_to_retarget: SeriesPattern1<Count> = "blocks_to_retarget",
        days_to_retarget: SeriesPattern1<Option<Days>> = "days_to_retarget",
    } }
    shape! { Windows<A> at "series().inputs.per_second" {
        _24h: SeriesPattern1<A> = "*_24h",
        _1w: SeriesPattern1<A> = "*_1w",
        _1m: SeriesPattern1<A> = "*_1m",
        _1y: SeriesPattern1<A> = "*_1y",
    } }
    shape! { AddressCount at "series().addresses.activity.active" {
        block: SeriesPattern9<Count> = "*",
        avg: Windows<Option<CountFract>> = "*_avg",
    } }
    shape! { AddressesAddressCount at "series().addresses.activity.reactivated" {
        block: SeriesPattern25<Count> = "*",
        avg: Windows<Option<CountFract>> = "*_avg",
    } }
    shape! { AddressesActivity at "series().addresses.activity" {
        reactivated: AddressesAddressCount = "*_reactivated_address_count",
        sending: AddressCount = "*_sending_address_count",
        receiving: AddressCount = "*_receiving_address_count",
        bidirectional: AddressCount = "*_bidirectional_address_count",
        active: AddressCount = "*_active_address_count",
    } }
    shape! { NewAddressCount at "series().addresses.new" {
        block: SeriesPattern1<Count> = "*",
        sum: Windows<Count> = "*_sum",
    } }
    shape! { Delta<A> at "series().addresses.capital.delta" {
        absolute: Windows<A> = "*",
        percent: AddressesWindows = "*",
    } }
    shape! { SharedCapital at "series().holders.lth.capital" {
        total: SeriesPattern1<Option<Dollars>> = "*_capital",
        realized_cap: SeriesPattern1<Option<Dollars>> = "*_realized_cap",
        in_profit: Part = "*_capital_in_profit",
        in_loss: Part = "*_capital_in_loss",
        delta: Delta<Option<Dollars>> = "*_capital_delta",
        share: SeriesPattern1<Option<Percent>> = "*_capital_share",
    } }
    shape! { SharedSupply at "series().holders.lth.supply" {
        total: SpotValue = "*",
        in_profit: SupplyInProfit = "*",
        in_loss: AllSupplyInLoss = "*",
        delta: Delta<Option<Bitcoin>> = "*_supply_delta",
        share: SeriesPattern1<Option<Percent>> = "*_supply_share",
    } }
    shape! { WeightedCohort at "series().coinflow.cohorts.all.mobile" {
        supply: SharedSupply = "*",
        capital: SharedCapital = "*",
        unrealized: Unrealized = "*",
        cost_basis: CostBasis = "*",
    } }
    shape! { CoinflowCohort at "series().coinflow.cohorts.all" {
        mobile: WeightedCohort = "*_mobile",
        immobile: Side = "*_immobile",
    } }
    shape! { CointimeCohort at "series().cointime.cohorts.all" {
        awake: WeightedCohort = "*_awake",
        dormant: Side = "*_dormant",
    } }
    shape! { AgeAggregate<A> at "series().coinflow.cohorts" {
        all: A = "",
        sth: A = "sth",
        lth: A = "lth",
        under_4m: A = "*_under_4m",
        under_6m: A = "*_under_6m",
        over_4m: A = "*_over_4m",
        over_6m: A = "*_over_6m",
    } }
    shape! { Capital at "series().holders.all.capital" {
        total: SeriesPattern1<Option<Dollars>> = "*",
        realized_cap: SeriesPattern1<Option<Dollars>> = "realized_cap",
        in_profit: Part = "*_in_profit",
        in_loss: Part = "*_in_loss",
        delta: Delta<Option<Dollars>> = "*_delta",
    } }
    shape! { HoldersSupply at "series().holders.all.supply" {
        total: HoldersSpotValue = "circulating_*",
        in_profit: SupplyInProfit = "",
        in_loss: AllSupplyInLoss = "",
        delta: Delta<Option<Bitcoin>> = "*_delta",
    } }
    shape! { UtxosCohortSupply at "series().utxos.post_quantum_script.supply" {
        total: Value = "*",
        delta: Delta<Option<Bitcoin>> = "*_delta",
        share: SeriesPattern1<Option<Percent>> = "*_share",
    } }
    shape! { CapitalViews at "series().addresses.capital" {
        total: SeriesPattern1<Option<Dollars>> = "*_capital",
        realized_cap: SeriesPattern1<Option<Dollars>> = "*_realized_cap",
        delta: Delta<Option<Dollars>> = "*_capital_delta",
        share: SeriesPattern1<Option<Percent>> = "*_capital_share",
    } }
    shape! { CohortSupply at "series().addresses.supply" {
        total: SpotValue = "*",
        delta: Delta<Option<Bitcoin>> = "*_supply_delta",
        share: SeriesPattern1<Option<Percent>> = "*_supply_share",
    } }
    shape! { CreationSupply at "series().entry.discount.supply" {
        total: SpotValue = "*",
        delta: Delta<Option<Bitcoin>> = "*_supply_delta",
        share: SeriesPattern1<Option<Percent>> = "*_supply_share",
        in_profit: InProfit = "*",
        in_loss: InLoss = "*",
    } }
    shape! { WithDelta<A, B> at "series().addresses.funded" {
        value: SeriesPattern1<A> = "*",
        delta: Delta<B> = "*_delta",
    } }
    shape! { Supply at "series().supply" {
        circulating: SeriesPattern1<Option<Bitcoin>> = "circulating_*",
        burned: ValueFlow = "burned",
        unspendable_script: Value = "unspendable_script_*",
        inflation_rate: SeriesPattern1<Option<Percent>> = "inflation_rate",
        unmined: SeriesPattern1<Option<Bitcoin>> = "unmined_*",
        velocity: Velocity = "velocity",
        market_cap: WithDelta<Option<Dollars>, Option<Dollars>> = "market_cap",
        nvt: SeriesPattern1<Option<Multiple>> = "nvt",
        nvt_signal: SeriesPattern1<Option<Multiple>> = "nvt_signal",
    } }
    shape! { BalanceUtxos at "series().addresses.balances._0_sats.utxos" {
        count: WithDelta<Count, CountSigned> = "*",
    } }
    shape! { ZeroBalance at "series().addresses.balances._0_sats" {
        funded: WithDelta<Count, CountSigned> = "*_address_count",
        utxos: BalanceUtxos = "*_utxo_count",
        exposed: ExposedCount = "*_exposed_address_count",
    } }
    shape! { CreationCapital at "series().entry.discount.capital" {
        total: SeriesPattern1<Option<Dollars>> = "*_capital",
        realized_cap: SeriesPattern1<Option<Dollars>> = "*_realized_cap",
        delta: Delta<Option<Dollars>> = "*_capital_delta",
        share: SeriesPattern1<Option<Percent>> = "*_capital_share",
        in_profit: SeriesPattern1<Option<Dollars>> = "*_capital_in_profit",
        in_loss: SeriesPattern1<Option<Dollars>> = "*_capital_in_loss",
    } }
    shape! { AgeCreationSupply at "series().age.ranges._10y_to_12y.supply" {
        total: SpotValue = "*",
        delta: Delta<Option<Bitcoin>> = "*_supply_delta",
        share: SeriesPattern1<Option<Percent>> = "*_supply_share",
        in_profit: InProfit = "*",
        in_loss: InLoss = "*",
        aged_out: ValueFlow = "*_aged_out_supply",
    } }
    shape! { DataBytesSeries at "series().op_return.data_bytes" {
        block: SeriesPattern1<Bytes> = "*_bytes",
        cumulative: SeriesPattern1<Bytes> = "*_bytes_cumulative",
        sum: Windows<Bytes> = "*_bytes_sum",
        chain_share: Share = "*_chain_share",
    } }
    shape! { Inscription at "series().transactions.inscription" {
        flag: SeriesPattern27<Boolean> = "has_*",
        block: SeriesPattern1<Count> = "*_tx_count",
        cumulative: SeriesPattern1<Count> = "*_tx_count_cumulative",
        sum: Windows<Count> = "*_tx_count_sum",
        share: Share = "*_tx_share",
        value: TxValue = "*_tx_value",
        fees: FeesSeries = "*",
    } }
    shape! { Vsize at "series().transactions.vsize" {
        tx: SeriesPattern27<VSize> = "*",
        min: SeriesPattern2<VSize> = "*_min",
        max: SeriesPattern2<VSize> = "*_max",
        p10: SeriesPattern8<VSize> = "*_p10",
        p25: SeriesPattern8<VSize> = "*_p25",
        median: SeriesPattern8<VSize> = "*_median",
        p75: SeriesPattern8<VSize> = "*_p75",
        p90: SeriesPattern8<VSize> = "*_p90",
        block: SeriesPattern5<VSize> = "*",
        cumulative: SeriesPattern1<VSize> = "*_cumulative",
        sum: Windows<VSize> = "*_sum",
    } }
    shape! { TransactionsFlagged at "series().transactions.nonstandard" {
        flag: SeriesPattern27<Boolean> = "is_*",
        block: SeriesPattern1<Count> = "*_tx_count",
        cumulative: SeriesPattern1<Count> = "*_tx_count_cumulative",
        sum: Windows<Count> = "*_tx_count_sum",
        share: Share = "*_tx_share",
        value: TxValue = "*_tx_value",
    } }
    shape! { Patterns at "series().transactions.patterns" {
        coinjoin: TransactionsFlagged = "*",
        consolidation: TransactionsFlagged = "consolidation",
        batch_payout: TransactionsFlagged = "batch_payout",
    } }
    shape! { Flagged at "series().transactions.features.dust_output" {
        flag: SeriesPattern27<Boolean> = "has_*",
        block: SeriesPattern1<Count> = "*_tx_count",
        cumulative: SeriesPattern1<Count> = "*_tx_count_cumulative",
        sum: Windows<Count> = "*_tx_count_sum",
        share: Share = "*_tx_share",
        value: TxValue = "*_tx_value",
    } }
    shape! { Signatures at "series().transactions.features.signatures" {
        annex: Flagged = "annex",
        sighash_all: Flagged = "*_all",
        sighash_none: Flagged = "*_none",
        sighash_single: Flagged = "*_single",
        sighash_default: Flagged = "*_default",
        sighash_anyone_can_pay: Flagged = "*_anyone_can_pay",
    } }
    shape! { TransactionsScripts at "series().transactions.features.scripts" {
        p2pk: Flagged = "p2pk",
        p2pkh: Flagged = "p2pkh",
        p2ms: Flagged = "p2ms",
        p2sh: Flagged = "p2sh",
        p2wpkh: Flagged = "p2wpkh",
        p2wsh: Flagged = "p2wsh",
        p2tr: Flagged = "p2tr",
        p2a: Flagged = "p2a",
        empty_script: Flagged = "empty_*",
        unknown_script: Flagged = "unknown_*",
        post_quantum_script: Flagged = "post_quantum_*",
        fake_pubkey: Flagged = "fake_pubkey",
        fake_scripthash: Flagged = "fake_scripthash",
    } }
    shape! { TxCount at "series().transactions.plain" {
        block: SeriesPattern1<Count> = "*_count",
        cumulative: SeriesPattern1<Count> = "*_count_cumulative",
        sum: Windows<Count> = "*_count_sum",
        share: Share = "*_share",
        value: TxValue = "*_value",
    } }
    shape! { InputsFlowStats at "series().inputs.count" {
        block: SeriesPattern1<Count> = "*",
        cumulative: SeriesPattern1<Count> = "*_cumulative",
        sum: Windows<Count> = "*_sum",
        avg: Windows<Option<CountFract>> = "*_avg",
        min: Windows<Count> = "*_min",
        max: Windows<Count> = "*_max",
        p10: Windows<Count> = "*_p10",
        p25: Windows<Count> = "*_p25",
        median: Windows<Count> = "*_median",
        p75: Windows<Count> = "*_p75",
        p90: Windows<Count> = "*_p90",
    } }
    shape! { Fullness at "series().blocks.fullness" {
        block: SeriesPattern25<Option<Percent>> = "*",
        avg: Windows<Option<Percent>> = "*_avg",
        min: Windows<Option<Percent>> = "*_min",
        max: Windows<Option<Percent>> = "*_max",
        p10: Windows<Option<Percent>> = "*_p10",
        p25: Windows<Option<Percent>> = "*_p25",
        median: Windows<Option<Percent>> = "*_median",
        p75: Windows<Option<Percent>> = "*_p75",
        p90: Windows<Option<Percent>> = "*_p90",
    } }
    shape! { Flow<A> at "series().blocks.sigop_cost" {
        block: SeriesPattern1<A> = "*",
        cumulative: SeriesPattern1<A> = "*_cumulative",
        sum: Windows<A> = "*_sum",
    } }
    shape! { ReserveRisk at "series().cointime.reserve_risk" {
        value: SeriesPattern1<Option<Float>> = "*",
        hodl_bank: SeriesPattern1<Option<Float>> = "hodl_bank",
        vocdd: Flow<Option<DollarDaysPerCoin>> = "vocdd",
    } }
    shape! { CointimeValue at "series().cointime.value" {
        destroyed: Flow<Option<DollarBlocks>> = "*_destroyed",
        created: Flow<Option<DollarBlocks>> = "*_created",
        stored: Flow<Option<DollarBlocks>> = "*_stored",
    } }
    shape! { CointimeRange at "series().cointime.age_ranges._10y_to_12y" {
        coindays_created: Flow<Option<CoinDays>> = "*_coindays_created",
        coindays_consumed: Flow<Option<CoinDays>> = "*_coindays_consumed",
        wakefulness: SeriesPattern1<Option<Ratio>> = "*_wakefulness",
        awake_to_dormant: SeriesPattern1<Option<Multiple>> = "*_awake_to_dormant",
        awake: Side = "*_awake",
        dormant: Side = "*_dormant",
    } }
    shape! { CointimeActivity at "series().cointime.activity" {
        coinblocks_created: Flow<Option<CoinBlocks>> = "*_created",
        coinblocks_destroyed: Flow<Option<CoinBlocks>> = "*_destroyed",
        coinblocks_stored: Flow<Option<CoinBlocks>> = "*_stored",
        liveliness: SeriesPattern1<Option<Ratio>> = "liveliness",
        vaultedness: SeriesPattern1<Option<Ratio>> = "vaultedness",
        liveliness_to_vaultedness: SeriesPattern1<Option<Multiple>> = "liveliness_to_vaultedness",
        concurrent_liveliness: Windows<Option<Ratio>> = "concurrent_liveliness",
    } }
    shape! { HoldersRealized at "series().holders.lth.realized" {
        profit: Flow<Option<Dollars>> = "*_realized_profit",
        loss: Flow<Option<Dollars>> = "*_realized_loss",
        net_pnl: Flow<Option<Dollars>> = "*_net_realized_pnl",
        gross_pnl: Flow<Option<Dollars>> = "*_gross_realized_pnl",
        profit_to_loss: Windows<Option<Multiple>> = "*_realized_profit_to_loss",
        value_destroyed: Flow<Option<Dollars>> = "*_value_destroyed",
        peak_regret: Flow<Option<Dollars>> = "*_realized_peak_regret",
        sopr: Windows<Option<Multiple>> = "*_sopr",
        sell_side_risk_ratio: Windows<Option<Ratio>> = "*_sell_side_risk_ratio",
    } }
    shape! { AdjustedSopr at "series().holders.all.realized.adjusted_sopr" {
        _24h: SeriesPattern1<Option<Multiple>> = "*_sopr_24h",
        _1w: SeriesPattern1<Option<Multiple>> = "*_sopr_1w",
        _1m: SeriesPattern1<Option<Multiple>> = "*_sopr_1m",
        _1y: SeriesPattern1<Option<Multiple>> = "*_sopr_1y",
        value_created: Flow<Option<Dollars>> = "*_value_created",
        value_destroyed: Flow<Option<Dollars>> = "*_value_destroyed",
    } }
    shape! { AdjustedRealized at "series().holders.all.realized" {
        profit: Flow<Option<Dollars>> = "*_realized_profit",
        loss: Flow<Option<Dollars>> = "*_realized_loss",
        net_pnl: Flow<Option<Dollars>> = "*_net_realized_pnl",
        gross_pnl: Flow<Option<Dollars>> = "*_gross_realized_pnl",
        profit_to_loss: Windows<Option<Multiple>> = "*_realized_profit_to_loss",
        value_destroyed: Flow<Option<Dollars>> = "*_value_destroyed",
        peak_regret: Flow<Option<Dollars>> = "*_realized_peak_regret",
        sopr: Windows<Option<Multiple>> = "*_sopr",
        sell_side_risk_ratio: Windows<Option<Ratio>> = "*_sell_side_risk_ratio",
        adjusted_sopr: AdjustedSopr = "*_adjusted",
    } }
    shape! { HoldersActivity at "series().holders.all.activity" {
        transfer_volume: HoldersValueFlow = "*_transfer_volume",
        coindays_destroyed: Flow<Option<CoinDays>> = "*_coindays_destroyed",
        dormancy: Windows<Option<Days>> = "*_dormancy",
    } }
    shape! { EventCount<A> at "series().addresses.exposed.events.active" {
        count: A = "*_count",
        share: Share = "*_share",
    } }
    shape! { ReuseEvents at "series().addresses.exposed.events" {
        outputs: EventCount<Flow<Count>> = "*_output_to_exposed_address",
        inputs: EventCount<Flow<Count>> = "*_input_from_exposed_address",
        active: EventCount<AddressesAddressCount> = "*_active_exposed_address",
    } }
    shape! { AddressesReuse at "series().addresses.types.p2pk.exposed" {
        count: FundedTotal = "*",
        supply: PredicateSupply = "*_exposed_address",
        events: ReuseEvents = "*",
        last_signed: LastSigned = "*_last_signed",
    } }
    shape! { Reuse at "series().addresses.exposed" {
        count: FundedTotal = "",
        supply: PredicateSupply = "*_address",
        events: ReuseEvents = "",
        last_signed: LastSigned = "last_signed",
        all: CohortSupply = "*",
        inflow: ValueFlow = "*_address_inflow",
        revealed: ValueFlow = "*_address_revealed",
        outflow: ValueFlow = "*_address_outflow",
        top: TopExposed = "*_address",
        half_address_count: SeriesPattern1<Count> = "*_address_supply_half_address_count",
        outflow_to_hidden_address: ValueFlow = "*_address_outflow_to_hidden_address",
        p2pk_outflow_to_hidden_address: ValueFlow = "p2pk_*_address_outflow_to_hidden_address",
        never_spent: NeverSpent = "never_spent_*_address",
    } }
    shape! { RespentEvents at "series().addresses.respent.events" {
        outputs: EventCount<Flow<Count>> = "*_output_to_respent_address",
        inputs: EventCount<Flow<Count>> = "*_input_from_respent_address",
        active: EventCount<AddressesAddressCount> = "*_active_respent_address",
    } }
    shape! { Respent at "series().addresses.respent" {
        count: RespentCount = "*",
        supply: PredicateSupply = "*_respent_address",
        events: RespentEvents = "*",
    } }
    shape! { ReusedEvents at "series().addresses.reused.events" {
        outputs: EventCount<Flow<Count>> = "*_output_to_reused_address",
        inputs: EventCount<Flow<Count>> = "*_input_from_reused_address",
        active: EventCount<AddressesAddressCount> = "*_active_reused_address",
    } }
    shape! { AddressesReused at "series().addresses.types.p2pk.reused" {
        count: ReusedCount = "*",
        supply: PredicateSupply = "*_reused_address",
        events: ReusedEvents = "*",
    } }
    shape! { AddressSeries at "series().addresses.types.p2pk" {
        funded: WithDelta<Count, CountSigned> = "*_funded_address_count",
        empty: SeriesPattern1<Count> = "*_empty_address_count",
        total: SeriesPattern1<Count> = "*_total_address_count",
        new: NewAddressCount = "*_new_address_count",
        activity: AddressesActivity = "*",
        avg_balance: Value = "*_address_balance_avg",
        reused: AddressesReused = "*",
        respent: Respent = "*",
        exposed: AddressesReuse = "*",
    } }
    shape! { AddressType at "series().addresses.types" {
        p2pk: AddressSeries = "*",
        p2pkh: AddressSeries = "p2pkh",
        p2sh: AddressSeries = "p2sh",
        p2wpkh: AddressSeries = "p2wpkh",
        p2wsh: AddressSeries = "p2wsh",
        p2tr: AddressSeries = "p2tr",
    } }
    shape! { Realized at "series().addresses.balances._100_to_1k_btc.realized" {
        profit: Flow<Option<Dollars>> = "*_profit",
        loss: Flow<Option<Dollars>> = "*_loss",
    } }
    shape! { Balance at "series().addresses.balances._100_to_1k_btc" {
        funded: WithDelta<Count, CountSigned> = "*_address_count",
        supply: CohortSupply = "*",
        capital: CapitalViews = "*",
        utxos: BalanceUtxos = "*_utxo_count",
        activity: Activity = "*_transfer_volume",
        realized: Realized = "*_realized",
        exposed: BalanceExposed = "*_exposed_address",
    } }
    shape! { CreationActivity at "series().entry.discount.activity" {
        transfer_volume: ValueFlow = "*_transfer_volume",
        coindays_destroyed: Flow<Option<CoinDays>> = "*_coindays_destroyed",
    } }
    shape! { OverYears at "series().age.unmoved.realized_loss" {
        _1y: Flow<Option<Dollars>> = "age_over_1y_*",
        _2y: Flow<Option<Dollars>> = "age_over_2y_*",
        _3y: Flow<Option<Dollars>> = "age_over_3y_*",
        _4y: Flow<Option<Dollars>> = "age_over_4y_*",
        _5y: Flow<Option<Dollars>> = "age_over_5y_*",
        _6y: Flow<Option<Dollars>> = "age_over_6y_*",
        _7y: Flow<Option<Dollars>> = "age_over_7y_*",
        _8y: Flow<Option<Dollars>> = "age_over_8y_*",
        _10y: Flow<Option<Dollars>> = "age_over_10y_*",
        _12y: Flow<Option<Dollars>> = "age_over_12y_*",
    } }
    shape! { Unmoved at "series().age.unmoved" {
        supply: UnmovedSupply = "*",
        supply_share: SupplyShare = "*",
        transfer_volume: TransferVolume = "*",
        realized_profit: OverYears = "realized_profit",
        realized_loss: OverYears = "realized_loss",
    } }
    shape! { CreationRealized at "series().entry.discount.realized" {
        profit: Flow<Option<Dollars>> = "*_realized_profit",
        loss: Flow<Option<Dollars>> = "*_realized_loss",
        net_pnl: Flow<Option<Dollars>> = "*_net_realized_pnl",
        value_destroyed: Flow<Option<Dollars>> = "*_value_destroyed",
    } }
    shape! { AgeCreationActivity at "series().age.ranges._10y_to_12y.activity" {
        transfer_volume: HoldersValueFlow = "*_transfer_volume",
        coindays_destroyed: Flow<Option<CoinDays>> = "*_coindays_destroyed",
        coindays_created: Flow<Option<CoinDays>> = "*_coindays_created",
    } }
    shape! { CohortUtxos at "series().entry.discount.utxos" {
        count: WithDelta<Count, CountSigned> = "*_utxo_count",
        spent_count: Flow<Count> = "*_spent_utxo_count",
    } }
    shape! { Metrics at "series().holders.all" {
        supply: HoldersSupply = "*",
        capital: Capital = "capital",
        utxos: CohortUtxos = "",
        activity: HoldersActivity = "",
        realized: AdjustedRealized = "",
        unrealized: Unrealized = "",
        cost_basis: HoldersCostBasis = "",
    } }
    shape! { PostQuantum at "series().utxos.post_quantum_script" {
        supply: UtxosCohortSupply = "*_supply",
        utxos: CohortUtxos = "*",
        outputs: Flow<Count> = "*_output_count",
    } }
    shape! { Cohort at "series().utxos.amounts._100_to_1k_btc" {
        supply: CohortSupply = "*",
        capital: CapitalViews = "*",
        utxos: CohortUtxos = "*",
        activity: Activity = "*_transfer_volume",
        realized: Realized = "*_realized",
        cost_basis: CohortCostBasis = "*",
    } }
    shape! { UtxosSpendableTypeSeries at "series().utxos.types" {
        p2pk: Cohort = "p2pk",
        p2pkh: Cohort = "p2pkh",
        p2ms: Cohort = "p2ms",
        p2sh: Cohort = "p2sh",
        p2wpkh: Cohort = "p2wpkh",
        p2wsh: Cohort = "p2wsh",
        p2tr: Cohort = "p2tr",
        p2a: Cohort = "p2a",
        empty_script: Cohort = "empty_*",
        unknown_script: Cohort = "unknown_*",
    } }
    shape! { Zero at "series().utxos.amounts._0_sats" {
        utxos: CohortUtxos = "*",
    } }
    shape! { AmountRange<A, B> at "series().addresses.balances" {
        _0_sats: A = "*_0_sats",
        _1_to_10_sats: B = "*_1_to_10_sats",
        _10_to_100_sats: B = "*_10_to_100_sats",
        _100_to_1k_sats: B = "*_100_to_1k_sats",
        _1k_to_10k_sats: B = "*_1k_to_10k_sats",
        _10k_to_100k_sats: B = "*_10k_to_100k_sats",
        _100k_to_1m_sats: B = "*_100k_to_1m_sats",
        _1m_to_10m_sats: B = "*_1m_to_10m_sats",
        _10m_to_100m_sats: B = "*_10m_to_100m_sats",
        _1_to_10_btc: B = "*_1_to_10_btc",
        _10_to_100_btc: B = "*_10_to_100_btc",
        _100_to_1k_btc: B = "*_100_to_1k_btc",
        _1k_to_10k_btc: B = "*_1k_to_10k_btc",
        _10k_to_100k_btc: B = "*_10k_to_100k_btc",
        over_100k_btc: B = "*_over_100k_btc",
    } }
    shape! { Utxos at "series().utxos" {
        amounts: AmountRange<Zero, Cohort> = "*",
        types: UtxosSpendableTypeSeries = "script",
        post_quantum_script: PostQuantum = "post_quantum_script",
        amount_gini: SeriesPattern15<Option<Float>> = "utxo_*_gini",
    } }
    shape! { CreationCohort<A, B, C, D, E, F> at "series().entry.discount" {
        supply: A = "*",
        capital: B = "*",
        utxos: CohortUtxos = "*",
        activity: C = "*",
        realized: D = "*",
        unrealized: E = "*",
        cost_basis: F = "*",
    } }
    shape! { Entry at "series().entry" {
        discount: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_discount",
        premium: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_premium",
    } }
    shape! { Holders at "series().holders" {
        all: Metrics = "supply",
        sth: CreationCohort<SharedSupply, SharedCapital, HoldersActivity, AdjustedRealized, Unrealized, HoldersCostBasis> = "sth",
        lth: CreationCohort<SharedSupply, SharedCapital, HoldersActivity, HoldersRealized, Unrealized, HoldersCostBasis> = "lth",
        under_4m: CreationCohort<SharedSupply, SharedCapital, HoldersActivity, AdjustedRealized, Unrealized, HoldersCostBasis> = "*_under_4m",
        under_6m: CreationCohort<SharedSupply, SharedCapital, HoldersActivity, AdjustedRealized, Unrealized, HoldersCostBasis> = "*_under_6m",
        over_4m: CreationCohort<SharedSupply, SharedCapital, HoldersActivity, HoldersRealized, Unrealized, HoldersCostBasis> = "*_over_4m",
        over_6m: CreationCohort<SharedSupply, SharedCapital, HoldersActivity, HoldersRealized, Unrealized, HoldersCostBasis> = "*_over_6m",
        mvrv_z: SeriesPattern15<Option<Float>> = "mvrv_z",
        seller_exhaustion: SeriesPattern15<Option<Float>> = "seller_exhaustion",
        realized_to_market_cap: RealizedToMarketCap = "to_market_cap",
    } }
    shape! { Vintage at "series().age.vintages" {
        _2009: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2009",
        _2010: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2010",
        _2011: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2011",
        _2012: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2012",
        _2013: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2013",
        _2014: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2014",
        _2015: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2015",
        _2016: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2016",
        _2017: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2017",
        _2018: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2018",
        _2019: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2019",
        _2020: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2020",
        _2021: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2021",
        _2022: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2022",
        _2023: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2023",
        _2024: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2024",
        _2025: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2025",
        _2026: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2026",
        _2027: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2027",
        _2028: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2028",
    } }
    shape! { ByHalvingEpoch at "series().age.halving_epochs" {
        _0: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_0",
        _1: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_1",
        _2: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_2",
        _3: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_3",
        _4: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_4",
        _5: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis> = "*_5",
    } }
    shape! { AgeRange<A> at "series().age.ranges" {
        under_1h: A = "*_under_1h",
        _1h_to_1d: A = "*_1h_to_1d",
        _1d_to_1w: A = "*_1d_to_1w",
        _1w_to_1m: A = "*_1w_to_1m",
        _1m_to_2m: A = "*_1m_to_2m",
        _2m_to_3m: A = "*_2m_to_3m",
        _3m_to_4m: A = "*_3m_to_4m",
        _4m_to_5m: A = "*_4m_to_5m",
        _5m_to_6m: A = "*_5m_to_6m",
        _6m_to_9m: A = "*_6m_to_9m",
        _9m_to_1y: A = "*_9m_to_1y",
        _1y_to_18m: A = "*_1y_to_18m",
        _18m_to_2y: A = "*_18m_to_2y",
        _2y_to_3y: A = "*_2y_to_3y",
        _3y_to_4y: A = "*_3y_to_4y",
        _4y_to_5y: A = "*_4y_to_5y",
        _5y_to_6y: A = "*_5y_to_6y",
        _6y_to_7y: A = "*_6y_to_7y",
        _7y_to_8y: A = "*_7y_to_8y",
        _8y_to_10y: A = "*_8y_to_10y",
        _10y_to_12y: A = "*_10y_to_12y",
        _12y_to_15y: A = "*_12y_to_15y",
        over_15y: A = "*_over_15y",
    } }
    shape! { Coinflow at "series().coinflow" {
        age_ranges: AgeRange<Range> = "*",
        cohorts: AgeAggregate<CoinflowCohort> = "*",
    } }
    shape! { Cointime at "series().cointime" {
        activity: CointimeActivity = "coinblocks",
        age_ranges: AgeRange<CointimeRange> = "*",
        cohorts: AgeAggregate<CointimeCohort> = "*",
        supply: CointimeSupply = "vaulted",
        value: CointimeValue = "cointime_value",
        caps: Caps = "cap",
        prices: Prices = "price",
        adjusted: Adjusted = "cointime_adjusted",
        reserve_risk: ReserveRisk = "reserve_risk",
    } }
    shape! { Age at "series().age" {
        ranges: AgeRange<CreationCohort<AgeCreationSupply, CreationCapital, AgeCreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>> = "*",
        unmoved: Unmoved = "*_over",
        unspent: TimeUnspent = "received_unspent_after",
        rhodl_ratio: SeriesPattern1<Option<Ratio>> = "rhodl_ratio",
        halving_epochs: ByHalvingEpoch = "halving_epoch",
        vintages: Vintage = "vintage",
    } }
    shape! { StratumV2 at "series().pools.stratum_v2" {
        tagged_block_count: Flow<Count> = "*",
    } }
    shape! { OutputCount at "series().addresses.reused.direct" {
        output_count: Flow<Count> = "*",
    } }
    shape! { Reused at "series().addresses.reused" {
        count: ReusedCount = "",
        supply: PredicateSupply = "reused_*",
        events: ReusedEvents = "",
        direct: OutputCount = "output_back_to_input_*_count",
    } }
    shape! { Addresses at "series().addresses" {
        funded: WithDelta<Count, CountSigned> = "funded_*_count",
        empty: SeriesPattern1<Count> = "empty_*_count",
        total: SeriesPattern1<Count> = "total_*_count",
        new: NewAddressCount = "new_*_count",
        activity: AddressesActivity = "",
        avg_balance: Value = "*_balance_avg",
        reused: Reused = "*",
        respent: Respent = "",
        exposed: Reuse = "exposed",
        supply: CohortSupply = "*",
        capital: CapitalViews = "*",
        types: AddressType = "p2pk",
        hidden: Hidden = "hidden_*_outflow",
        balances: AmountRange<ZeroBalance, Balance> = "balance",
        holding: AddressesHolding = "balance_over",
    } }
    shape! { Sizes at "series().op_return.sizes" {
        over_42_bytes: OutputCount = "*_42_bytes_output_count",
        over_520_bytes: OutputCount = "*_520_bytes_output_count",
        over_10k_bytes: OutputCount = "*_10k_bytes_output_count",
    } }
    shape! { Bucket at "series().op_return.policies.beyond_pre_v30_relay_limits" {
        output_count: Flow<Count> = "*_output_count",
        data_bytes: DataBytesSeries = "*_data",
        tx_count: Flow<Count> = "*_tx_count",
        tx_share: Share = "*_tx_share",
        tx_vsize: Flow<VSize> = "*_tx_vsize",
        fees: FeesSeries = "*",
    } }
    shape! { Policy at "series().op_return.policies" {
        within_pre_v30_relay_limits: Bucket = "*_within_pre_v30_relay_limits",
        beyond_pre_v30_relay_limits: Bucket = "*_beyond_pre_v30_relay_limits",
        oversized: Bucket = "*_oversized",
        multiple: Bucket = "*_multiple",
        #[deprecated(note = "Use `within_pre_v30_relay_limits`: the same series, by their current ids.")]
        pre_v30_standard: Bucket = "*_pre_v30_standard",
        #[deprecated(note = "Use `beyond_pre_v30_relay_limits`: the same series, by their current ids.")]
        pre_v30_nonstandard: Bucket = "*_pre_v30_nonstandard",
    } }
    shape! { ByKind at "series().op_return.protocols" {
        runes: Bucket = "*_runes",
        witness_commitment: Bucket = "*_witness_commitment",
        veriblock: Bucket = "*_veriblock",
        omni: Bucket = "*_omni",
        stacks: Bucket = "*_stacks",
        blockstack: Bucket = "*_blockstack",
        colu: Bucket = "*_colu",
        open_assets: Bucket = "*_open_assets",
        komodo: Bucket = "*_komodo",
        coinspark: Bucket = "*_coinspark",
        poet: Bucket = "*_poet",
        docproof: Bucket = "*_docproof",
        factom: Bucket = "*_factom",
        eternity_wall: Bucket = "*_eternity_wall",
        bitproof: Bucket = "*_bitproof",
        ascribe: Bucket = "*_ascribe",
        stampery: Bucket = "*_stampery",
        bip47: Bucket = "*_bip47",
        bare_hash: Bucket = "*_bare_hash",
        text: Bucket = "*_text",
        empty: Bucket = "*_empty",
        unknown: Bucket = "*_unknown",
    } }
    shape! { OpReturn at "series().op_return" {
        flag: SeriesPattern27<Boolean> = "has_*",
        output_count: Flow<Count> = "*_output_count",
        data_bytes: DataBytesSeries = "*_data",
        tx_count: Flow<Count> = "*_tx_count",
        tx_share: Share = "*_tx_share",
        tx_vsize: Flow<VSize> = "*_tx_vsize",
        fees: FeesSeries = "*",
        protocols: ByKind = "*",
        policies: Policy = "*",
        sizes: Sizes = "*_data_over",
    } }
    shape! { Spending at "series().transactions.spending" {
        only_segwit: Flow<Count> = "only_segwit_*",
        only_legacy: Flow<Count> = "only_legacy_*",
        segwit_and_legacy: Flow<Count> = "segwit_and_legacy_*",
    } }
    shape! { Timelocks at "series().transactions.timelocks" {
        height: Flow<Count> = "height_*",
        time: Flow<Count> = "time_*",
        unenforced: Flow<Count> = "unenforced_*",
        relative_height: Flow<Count> = "relative_height_*",
        relative_time: Flow<Count> = "relative_time_*",
    } }
    shape! { Payments at "series().transactions.payments" {
        count: Flow<Count> = "*",
        segwit_spending: Flow<Count> = "segwit_spending_*",
        rbf_signaling: Flow<Count> = "rbf_signaling_*",
    } }
    shape! { VsizeByEffectiveFeeRate at "series().transactions.fees.vsize_by_effective_fee_rate" {
        under_0p1_sat_vb: Flow<VSize> = "effective_fee_rate_under_0p1_*",
        _0p1_to_0p25_sat_vb: Flow<VSize> = "effective_fee_rate_0p1_to_0p25_*",
        _0p25_to_0p5_sat_vb: Flow<VSize> = "effective_fee_rate_0p25_to_0p5_*",
        _0p5_to_1_sat_vb: Flow<VSize> = "effective_fee_rate_0p5_to_1_*",
        _1_to_2_sat_vb: Flow<VSize> = "effective_fee_rate_1_to_2_*",
        _2_to_5_sat_vb: Flow<VSize> = "effective_fee_rate_2_to_5_*",
        _5_to_10_sat_vb: Flow<VSize> = "effective_fee_rate_5_to_10_*",
        _10_to_25_sat_vb: Flow<VSize> = "effective_fee_rate_10_to_25_*",
        _25_to_50_sat_vb: Flow<VSize> = "effective_fee_rate_25_to_50_*",
        _50_to_100_sat_vb: Flow<VSize> = "effective_fee_rate_50_to_100_*",
        _100_to_250_sat_vb: Flow<VSize> = "effective_fee_rate_100_to_250_*",
        _250_to_500_sat_vb: Flow<VSize> = "effective_fee_rate_250_to_500_*",
        _500_to_1k_sat_vb: Flow<VSize> = "effective_fee_rate_500_to_1k_*",
        over_1k_sat_vb: Flow<VSize> = "effective_fee_rate_over_1k_*",
    } }
    shape! { TxCountByFeeRate at "series().transactions.fees.tx_count_by_fee_rate" {
        under_0p1_sat_vb: Flow<Count> = "fee_rate_under_0p1_*",
        _0p1_to_0p25_sat_vb: Flow<Count> = "fee_rate_0p1_to_0p25_*",
        _0p25_to_0p5_sat_vb: Flow<Count> = "fee_rate_0p25_to_0p5_*",
        _0p5_to_1_sat_vb: Flow<Count> = "fee_rate_0p5_to_1_*",
        _1_to_2_sat_vb: Flow<Count> = "fee_rate_1_to_2_*",
        _2_to_5_sat_vb: Flow<Count> = "fee_rate_2_to_5_*",
        _5_to_10_sat_vb: Flow<Count> = "fee_rate_5_to_10_*",
        _10_to_25_sat_vb: Flow<Count> = "fee_rate_10_to_25_*",
        _25_to_50_sat_vb: Flow<Count> = "fee_rate_25_to_50_*",
        _50_to_100_sat_vb: Flow<Count> = "fee_rate_50_to_100_*",
        _100_to_250_sat_vb: Flow<Count> = "fee_rate_100_to_250_*",
        _250_to_500_sat_vb: Flow<Count> = "fee_rate_250_to_500_*",
        _500_to_1k_sat_vb: Flow<Count> = "fee_rate_500_to_1k_*",
        over_1k_sat_vb: Flow<Count> = "fee_rate_over_1k_*",
    } }
    shape! { ZeroFee at "series().transactions.fees.zero_fee" {
        tx_count: Flow<Count> = "*",
    } }
    shape! { Fees at "series().transactions.fees" {
        fee: Fee = "*_fee",
        above_cheapest_rate: TxValue = "fees_above_cheapest_rate",
        fee_rate: SeriesPattern27<Option<FeeRate>> = "*_fee_rate",
        effective_fee_rate: EffectiveFeeRate = "*_effective_fee_rate",
        cpfp_parent: TransactionsFlagged = "cpfp_parent",
        cpfp_child: TransactionsFlagged = "cpfp_child",
        zero_fee: ZeroFee = "zero_fee_*_count",
        tx_count_by_fee_rate: TxCountByFeeRate = "sat_vb_*_count",
        vsize_by_effective_fee_rate: VsizeByEffectiveFeeRate = "sat_vb_*_vsize",
    } }
    shape! { Features at "series().transactions.features" {
        one_input_one_output: Flow<Count> = "one_input_one_output_*_count",
        one_input_two_output: Flow<Count> = "one_input_two_output_*_count",
        bip69: Flow<Count> = "bip69_*_count",
        bip69_expected_by_chance: Flow<Option<ExpectedCount>> = "bip69_expected_by_chance_*_count",
        scripts: TransactionsScripts = "script",
        signatures: Signatures = "sighash",
        segwit: TxCount = "segwit_*",
        rbf_signaling: TransactionsFlagged = "rbf_signaling",
        dust_output: Flagged = "dust_output",
        epobc: TransactionsFlagged = "epobc",
        one_input: TxCount = "one_input_*",
        one_output: TxCount = "one_output_*",
    } }
    shape! { ByType at "series().outputs.coinbase.types" {
        p2pk: Flow<Count> = "coinbase_p2pk_*",
        p2pkh: Flow<Count> = "coinbase_p2pkh_*",
        p2ms: Flow<Count> = "coinbase_p2ms_*",
        p2sh: Flow<Count> = "coinbase_p2sh_*",
        p2wpkh: Flow<Count> = "coinbase_p2wpkh_*",
        p2wsh: Flow<Count> = "coinbase_p2wsh_*",
        p2tr: Flow<Count> = "coinbase_p2tr_*",
        p2a: Flow<Count> = "coinbase_p2a_*",
        empty_script: Flow<Count> = "coinbase_empty_script_*",
        unknown_script: Flow<Count> = "coinbase_unknown_script_*",
        op_return: Flow<Count> = "coinbase_op_return_*",
    } }
    shape! { Coinbase at "series().outputs.coinbase" {
        count: Flow<Count> = "coinbase_*",
        types: ByType = "*",
    } }
    shape! { OutputTypeSeries at "series().outputs.types.empty_script" {
        value: ValueFlow = "*_value",
        count: Flow<Count> = "*_count",
        share: Share = "*_share",
        tx_count: Flow<Count> = "*_tx_count",
        tx_share: Share = "*_tx_share",
    } }
    shape! { SpentWithin at "series().inputs.spent_within" {
        _1_block: Flow<Count> = "within_1_block_*",
        _6_blocks: Flow<Count> = "within_6_blocks_*",
        _144_blocks: Flow<Count> = "within_144_blocks_*",
        _2016_blocks: Flow<Count> = "within_2016_blocks_*",
    } }
    shape! { Opcodes at "series().inputs.opcodes" {
        checksig: Flow<Count> = "op_checksig_*",
        checksigverify: Flow<Count> = "op_checksigverify_*",
        checkmultisig: Flow<Count> = "op_checkmultisig_*",
        checksigadd: Flow<Count> = "op_checksigadd_*",
        checklocktimeverify: Flow<Count> = "op_checklocktimeverify_*",
        checksequenceverify: Flow<Count> = "op_checksequenceverify_*",
        hash160: Flow<Count> = "op_hash160_*",
        sha256: Flow<Count> = "op_sha256_*",
        if_: Flow<Count> = "op_if_*",
        notif: Flow<Count> = "op_notif_*",
    } }
    shape! { Multisig at "series().inputs.multisig" {
        p2sh: Flow<Count> = "p2sh_*",
        p2sh_p2wsh: Flow<Count> = "p2sh_p2wsh_*",
        p2wsh: Flow<Count> = "p2wsh_*",
    } }
    shape! { NestedSegwit at "series().inputs.nested_segwit" {
        p2wpkh: Flow<Count> = "p2sh_p2wpkh_*",
        p2wsh: Flow<Count> = "p2sh_p2wsh_*",
    } }
    shape! { Pubkeys at "series().inputs.pubkeys" {
        compressed: Flow<Count> = "compressed_*",
        uncompressed: Flow<Count> = "uncompressed_*",
    } }
    shape! { EcdsaSighashes at "series().inputs.signatures.ecdsa.sighash" {
        all: Flow<Count> = "sighash_all_*",
        none: Flow<Count> = "sighash_none_*",
        single: Flow<Count> = "sighash_single_*",
        all_anyone_can_pay: Flow<Count> = "sighash_all_anyone_can_pay_*",
        none_anyone_can_pay: Flow<Count> = "sighash_none_anyone_can_pay_*",
        single_anyone_can_pay: Flow<Count> = "sighash_single_anyone_can_pay_*",
    } }
    shape! { EcdsaLengths at "series().inputs.signatures.ecdsa.length" {
        _70_bytes: Flow<Count> = "ecdsa_70_*",
        _71_bytes: Flow<Count> = "ecdsa_71_*",
        _72_bytes: Flow<Count> = "ecdsa_72_*",
        _73_bytes: Flow<Count> = "ecdsa_73_*",
        _74_bytes: Flow<Count> = "ecdsa_74_*",
        over_74_bytes: Flow<Count> = "ecdsa_over_74_*",
    } }
    shape! { EcdsaSignatures at "series().inputs.signatures.ecdsa" {
        count: Flow<Count> = "ecdsa_*_count",
        bytes: Flow<Bytes> = "ecdsa_*_bytes",
        strict_der: Flow<Count> = "strict_der_ecdsa_*_count",
        low_r: Flow<Count> = "low_r_ecdsa_*_count",
        low_s: Flow<Count> = "low_s_ecdsa_*_count",
        low_r_low_s: Flow<Count> = "low_r_low_s_ecdsa_*_count",
        length: EcdsaLengths = "bytes_*_count",
        sighash: EcdsaSighashes = "ecdsa_*_count",
    } }
    shape! { SchnorrSignatures at "series().inputs.signatures.schnorr" {
        count: Flow<Count> = "*_count",
        bytes: Flow<Bytes> = "*_bytes",
    } }
    shape! { InputSignatures at "series().inputs.signatures" {
        schnorr: SchnorrSignatures = "schnorr_*",
        ecdsa: EcdsaSignatures = "*",
    } }
    shape! { TypeSeries at "series().inputs.types.empty_script" {
        count: Flow<Count> = "*_count",
        share: Share = "*_share",
        tx_count: Flow<Count> = "*_tx_count",
        tx_share: Share = "*_tx_share",
    } }
    shape! { Types at "series().outputs.types" {
        p2pk: OutputTypeSeries = "p2pk_*",
        p2pkh: OutputTypeSeries = "p2pkh_*",
        p2ms: OutputTypeSeries = "p2ms_*",
        p2sh: OutputTypeSeries = "p2sh_*",
        p2wpkh: OutputTypeSeries = "p2wpkh_*",
        p2wsh: OutputTypeSeries = "p2wsh_*",
        p2tr: OutputTypeSeries = "p2tr_*",
        p2a: OutputTypeSeries = "p2a_*",
        empty_script: OutputTypeSeries = "empty_script_*",
        unknown_script: OutputTypeSeries = "unknown_script_*",
        op_return: TypeSeries = "op_return_*",
    } }
    shape! { Outputs at "series().outputs" {
        spending_txin_index: SeriesPattern31<TxInIndex> = "spending_txin_index",
        spending_txin_height: SeriesPattern31<Height> = "spending_txin_height",
        count: InputsFlowStats = "*_count",
        per_second: Windows<Option<PerSecond>> = "outputs_per_second",
        non_op_return_count: Flow<Count> = "non_op_return_*_count",
        types: Types = "*",
        op_return_value: ValueFlow = "op_return_value",
        coinbase: Coinbase = "*_count",
        pubkeys: Pubkeys = "pubkey_in_*_count",
        #[deprecated(note = "Use `non_op_return_count`: the same series, by their current ids.")]
        spendable_count: Flow<Count> = "spendable_*_count",
    } }
    shape! { SpendableTypeSeries at "series().inputs.types" {
        p2pk: TypeSeries = "p2pk_*",
        p2pkh: TypeSeries = "p2pkh_*",
        p2ms: TypeSeries = "p2ms_*",
        p2sh: TypeSeries = "p2sh_*",
        p2wpkh: TypeSeries = "p2wpkh_*",
        p2wsh: TypeSeries = "p2wsh_*",
        p2tr: TypeSeries = "p2tr_*",
        p2a: TypeSeries = "p2a_*",
        empty_script: TypeSeries = "empty_script_*",
        unknown_script: TypeSeries = "unknown_script_*",
    } }
    shape! { FlowStats<A, B> at "series().blocks.size" {
        block: SeriesPattern25<A> = "*",
        cumulative: SeriesPattern1<A> = "*_cumulative",
        sum: Windows<A> = "*_sum",
        avg: Windows<B> = "*_avg",
        min: Windows<A> = "*_min",
        max: Windows<A> = "*_max",
        p10: Windows<A> = "*_p10",
        p25: Windows<A> = "*_p25",
        median: Windows<A> = "*_median",
        p75: Windows<A> = "*_p75",
        p90: Windows<A> = "*_p90",
    } }
    shape! { Averaged at "series().blocks.interval" {
        block: SeriesPattern25<Seconds> = "*",
        cumulative: SeriesPattern1<Seconds> = "*_cumulative",
        sum: Windows<Seconds> = "*_sum",
        avg: Windows<Option<SecondsFract>> = "*_avg",
        max: SeriesPattern7<Seconds> = "*_max",
    } }
    shape! { CumulativeFlow at "series().blocks.count" {
        block: SeriesPattern5<Count> = "*",
        cumulative: SeriesPattern1<Count> = "*_cumulative",
        sum: Windows<Count> = "*_sum",
    } }
    shape! { Antpool at "series().pools.groups.antpool" {
        block_count: CumulativeFlow = "*",
    } }
    shape! { Groups at "series().pools.groups" {
        antpool: Antpool = "*",
    } }
    shape! { Pool at "series().pools._175btc" {
        block_count: CumulativeFlow = "*_block_count",
        block_share: Share = "*_block_share",
        coinbase: Amount = "*_coinbase",
        fees: PoolFees = "*_fees",
        empty_block_count: CumulativeFlow = "*_empty_block_count",
        bip54_coinbase_locktime_block_count: CumulativeFlow = "*_bip54_coinbase_locktime_block_count",
        nonzero_coinbase_locktime_block_count: CumulativeFlow = "*_nonzero_coinbase_locktime_block_count",
        fee_rate_under_0p1_sat_vb_tx_count: CumulativeFlow = "*_fee_rate_under_0p1_sat_vb_tx_count",
        hashrate: Windows<Option<Hashrate>> = "*_hashrate",
    } }
    shape! { Pools at "series().pools" {
        block_pool: SeriesPattern25<PoolSlug> = "block_*",
        unknown: Pool = "*_unknown",
        blockfills: Pool = "*_blockfills",
        ultimuspool: Pool = "*_ultimuspool",
        terrapool: Pool = "*_terrapool",
        luxor: Pool = "*_luxor",
        _1thash: Pool = "*_1thash",
        cloverpool: Pool = "*_cloverpool",
        bitfarms: Pool = "*_bitfarms",
        huobipool: Pool = "*_huobipool",
        wayicn: Pool = "*_wayicn",
        canoepool: Pool = "*_canoepool",
        btctop: Pool = "*_btctop",
        bitcoincom: Pool = "*_bitcoincom",
        _175btc: Pool = "*_175btc",
        gbminers: Pool = "*_gbminers",
        axbt: Pool = "*_axbt",
        asicminer: Pool = "*_asicminer",
        bitminter: Pool = "*_bitminter",
        bitcoinrussia: Pool = "*_bitcoinrussia",
        btcserv: Pool = "*_btcserv",
        simplecoinus: Pool = "*_simplecoinus",
        btcguild: Pool = "*_btcguild",
        eligius: Pool = "*_eligius",
        ozcoin: Pool = "*_ozcoin",
        eclipsemc: Pool = "*_eclipsemc",
        maxbtc: Pool = "*_maxbtc",
        triplemining: Pool = "*_triplemining",
        coinlab: Pool = "*_coinlab",
        _50btc: Pool = "*_50btc",
        ghashio: Pool = "*_ghashio",
        stminingcorp: Pool = "*_stminingcorp",
        bitparking: Pool = "*_bitparking",
        mmpool: Pool = "*_mmpool",
        polmine: Pool = "*_polmine",
        kncminer: Pool = "*_kncminer",
        bitalo: Pool = "*_bitalo",
        f2pool: Pool = "*_f2pool",
        hhtt: Pool = "*_hhtt",
        megabigpower: Pool = "*_megabigpower",
        mtred: Pool = "*_mtred",
        nmcbit: Pool = "*_nmcbit",
        yourbtcnet: Pool = "*_yourbtcnet",
        givemecoins: Pool = "*_givemecoins",
        braiinspool: Pool = "*_braiinspool",
        antpool: Pool = "*_antpool",
        multicoinco: Pool = "*_multicoinco",
        bcpoolio: Pool = "*_bcpoolio",
        cointerra: Pool = "*_cointerra",
        kanopool: Pool = "*_kanopool",
        solock: Pool = "*_solock",
        ckpool: Pool = "*_ckpool",
        nicehash: Pool = "*_nicehash",
        bitclub: Pool = "*_bitclub",
        bitcoinaffiliatenetwork: Pool = "*_bitcoinaffiliatenetwork",
        btcc: Pool = "*_btcc",
        bwpool: Pool = "*_bwpool",
        exxbw: Pool = "*_exxbw",
        bitsolo: Pool = "*_bitsolo",
        bitfury: Pool = "*_bitfury",
        _21inc: Pool = "*_21inc",
        digitalbtc: Pool = "*_digitalbtc",
        _8baochi: Pool = "*_8baochi",
        mybtccoinpool: Pool = "*_mybtccoinpool",
        tbdice: Pool = "*_tbdice",
        hashpool: Pool = "*_hashpool",
        nexious: Pool = "*_nexious",
        bravomining: Pool = "*_bravomining",
        hotpool: Pool = "*_hotpool",
        okexpool: Pool = "*_okexpool",
        bcmonster: Pool = "*_bcmonster",
        _1hash: Pool = "*_1hash",
        bixin: Pool = "*_bixin",
        tatmaspool: Pool = "*_tatmaspool",
        viabtc: Pool = "*_viabtc",
        connectbtc: Pool = "*_connectbtc",
        batpool: Pool = "*_batpool",
        waterhole: Pool = "*_waterhole",
        dcexploration: Pool = "*_dcexploration",
        dcex: Pool = "*_dcex",
        btpool: Pool = "*_btpool",
        _58coin: Pool = "*_58coin",
        bitcoinindia: Pool = "*_bitcoinindia",
        shawnp0wers: Pool = "*_shawnp0wers",
        phashio: Pool = "*_phashio",
        rigpool: Pool = "*_rigpool",
        haozhuzhu: Pool = "*_haozhuzhu",
        _7pool: Pool = "*_7pool",
        miningkings: Pool = "*_miningkings",
        hashbx: Pool = "*_hashbx",
        dpool: Pool = "*_dpool",
        rawpool: Pool = "*_rawpool",
        haominer: Pool = "*_haominer",
        helix: Pool = "*_helix",
        bitcoinukraine: Pool = "*_bitcoinukraine",
        poolin: Pool = "*_poolin",
        secretsuperstar: Pool = "*_secretsuperstar",
        tigerpoolnet: Pool = "*_tigerpoolnet",
        sigmapoolcom: Pool = "*_sigmapoolcom",
        okpooltop: Pool = "*_okpooltop",
        hummerpool: Pool = "*_hummerpool",
        tangpool: Pool = "*_tangpool",
        bytepool: Pool = "*_bytepool",
        spiderpool: Pool = "*_spiderpool",
        novablock: Pool = "*_novablock",
        miningcity: Pool = "*_miningcity",
        binancepool: Pool = "*_binancepool",
        minerium: Pool = "*_minerium",
        lubiancom: Pool = "*_lubiancom",
        okkong: Pool = "*_okkong",
        aaopool: Pool = "*_aaopool",
        emcdpool: Pool = "*_emcdpool",
        foundryusa: Pool = "*_foundryusa",
        sbicrypto: Pool = "*_sbicrypto",
        arkpool: Pool = "*_arkpool",
        purebtccom: Pool = "*_purebtccom",
        marapool: Pool = "*_marapool",
        kucoinpool: Pool = "*_kucoinpool",
        entrustcharitypool: Pool = "*_entrustcharitypool",
        okminer: Pool = "*_okminer",
        titan: Pool = "*_titan",
        pegapool: Pool = "*_pegapool",
        btcnuggets: Pool = "*_btcnuggets",
        cloudhashing: Pool = "*_cloudhashing",
        digitalxmintsy: Pool = "*_digitalxmintsy",
        telco214: Pool = "*_telco214",
        btcpoolparty: Pool = "*_btcpoolparty",
        multipool: Pool = "*_multipool",
        transactioncoinmining: Pool = "*_transactioncoinmining",
        btcdig: Pool = "*_btcdig",
        trickysbtcpool: Pool = "*_trickysbtcpool",
        btcmp: Pool = "*_btcmp",
        eobot: Pool = "*_eobot",
        unomp: Pool = "*_unomp",
        patels: Pool = "*_patels",
        gogreenlight: Pool = "*_gogreenlight",
        bitcoinindiapool: Pool = "*_bitcoinindiapool",
        ekanembtc: Pool = "*_ekanembtc",
        canoe: Pool = "*_canoe",
        tiger: Pool = "*_tiger",
        _1m1x: Pool = "*_1m1x",
        zulupool: Pool = "*_zulupool",
        secpool: Pool = "*_secpool",
        ocean: Pool = "*_ocean",
        whitepool: Pool = "*_whitepool",
        wiz: Pool = "*_wiz",
        wk057: Pool = "*_wk057",
        futurebitapollosolo: Pool = "*_futurebitapollosolo",
        carbonnegative: Pool = "*_carbonnegative",
        portlandhodl: Pool = "*_portlandhodl",
        phoenix: Pool = "*_phoenix",
        neopool: Pool = "*_neopool",
        maxipool: Pool = "*_maxipool",
        bitfufupool: Pool = "*_bitfufupool",
        gdpool: Pool = "*_gdpool",
        miningdutch: Pool = "*_miningdutch",
        publicpool: Pool = "*_publicpool",
        miningsquared: Pool = "*_miningsquared",
        innopolistech: Pool = "*_innopolistech",
        btclab: Pool = "*_btclab",
        parasite: Pool = "*_parasite",
        redrockpool: Pool = "*_redrockpool",
        est3lar: Pool = "*_est3lar",
        braiinssolo: Pool = "*_braiinssolo",
        solopoolcom: Pool = "*_solopoolcom",
        noderunners: Pool = "*_noderunners",
        dmnd: Pool = "*_dmnd",
        trustpool: Pool = "*_trustpool",
        _2miners: Pool = "*_2miners",
        concentration: Concentration = "pools_block_count",
        concentration_grouped: Concentration = "pools_antpool_group_as_one_block_count",
        top_pool: SeriesPattern15<PoolSlug> = "top_*",
        groups: Groups = "*_antpool_group_block_count",
        stratum_v2: StratumV2 = "stratum_v2_tagged_block_count",
        #[deprecated(note = "Use `cloverpool`: the same series, by their current ids.")]
        btccom: Pool = "*_btccom",
    } }
    shape! { Inputs at "series().inputs" {
        count: InputsFlowStats = "input_*",
        per_second: Windows<Option<PerSecond>> = "inputs_per_second",
        types: SpendableTypeSeries = "input",
        signatures: InputSignatures = "signature",
        pubkeys: Pubkeys = "pubkey_in_input_*",
        nested_segwit: NestedSegwit = "input_*",
        multisig: Multisig = "multisig_input_*",
        opcodes: Opcodes = "in_input_*",
        p2tr_script_path: Flow<Count> = "p2tr_script_path_input_*",
        inscriptions: Flow<Count> = "inscription_input_*",
        spent_within: SpentWithin = "spent_utxo_*",
        same_block: Flow<Count> = "same_block_spent_utxo_*",
        oldest_output: SeriesPattern26<TxOutIndex> = "oldest_spent_txout_index",
        oldest_output_height: SeriesPattern26<Height> = "oldest_spent_txout_height",
        coinbase_witness: CumulativeFlow = "coinbase_witness_block_*",
        spent_txout_height: SeriesPattern29<Height> = "spent_txout_height",
    } }
    shape! { CoinbaseLocktime at "series().blocks.coinbase_locktime" {
        nonzero: CumulativeFlow = "nonzero_*",
        bip54: CumulativeFlow = "bip54_*",
    } }
    shape! { VersionNumbers at "series().blocks.version_numbers" {
        v2: CumulativeFlow = "version_2_*",
        v3: CumulativeFlow = "version_3_*",
        v4: CumulativeFlow = "version_4_*",
    } }
    shape! { VersionBits at "series().blocks.version_bits" {
        bit0: CumulativeFlow = "*_0_block_count",
        bit1: CumulativeFlow = "*_1_block_count",
        bit2: CumulativeFlow = "*_2_block_count",
        bit3: CumulativeFlow = "*_3_block_count",
        bit4: CumulativeFlow = "*_4_block_count",
        bit5: CumulativeFlow = "*_5_block_count",
        bit6: CumulativeFlow = "*_6_block_count",
        bit7: CumulativeFlow = "*_7_block_count",
        bit8: CumulativeFlow = "*_8_block_count",
        bit9: CumulativeFlow = "*_9_block_count",
        bit10: CumulativeFlow = "*_10_block_count",
        bit11: CumulativeFlow = "*_11_block_count",
        bit12: CumulativeFlow = "*_12_block_count",
    } }
    shape! { Blocks at "series().blocks" {
        count: CumulativeFlow = "*_count",
        interval: Averaged = "*_interval",
        size: FlowStats<Bytes, Option<BytesFract>> = "*_size",
        weight: FlowStats<Weight, Option<WeightFract>> = "*_weight",
        sigop_cost: Flow<SigOps> = "*_sigop_cost",
        fullness: Fullness = "*_fullness",
        difficulty: BlocksDifficulty = "difficulty",
        halving: Halving = "halving",
        empty_count: CumulativeFlow = "empty_*_count",
        work: Flow<Option<Work>> = "*_work",
        version_bits: VersionBits = "version_bit",
        version_numbers: VersionNumbers = "or_higher_*_count",
        coinbase_locktime: CoinbaseLocktime = "coinbase_locktime_*_count",
        coinbase_extra_nonce: SeriesPattern26<Count> = "coinbase_extra_nonce",
    } }
    shape! { Price at "series().price" {
        open: SeriesPattern4<Option<Dollars>> = "*_open",
        high: SeriesPattern4<Option<Dollars>> = "*_high",
        low: SeriesPattern4<Option<Dollars>> = "*_low",
        close: SeriesPattern4<Option<Dollars>> = "*_close",
        ohlc: SeriesPattern6<OHLCDollars> = "*_ohlc",
        spot: SeriesPattern1<Option<Dollars>> = "*",
        sats_per_dollar: SeriesPattern3<Sats> = "sats_per_dollar",
    } }
    shape! { Timestamps at "series().mappings.timestamp" {
        monotonic: SeriesPattern25<Timestamp> = "*_monotonic",
        period_start: SeriesPattern4<Timestamp> = "*",
    } }
    shape! { TxoutIndex at "series().mappings.txout_index" {
        identity: SeriesPattern30<TxOutIndex> = "*",
    } }
    shape! { TxinIndex at "series().mappings.txin_index" {
        identity: SeriesPattern28<TxInIndex> = "*",
    } }
    shape! { MappingsTxIndex at "series().mappings.tx_index" {
        identity: SeriesPattern27<TxIndex> = "*_index",
        input_count: SeriesPattern27<Count> = "*_input_count",
        output_count: SeriesPattern27<Count> = "*_output_count",
    } }
    shape! { MappingsYear10 at "series().mappings.year10" {
        date: SeriesPattern22<Date> = "*",
        first_height: SeriesPattern22<Height> = "first_height",
    } }
    shape! { MappingsYear1 at "series().mappings.year1" {
        date: SeriesPattern21<Date> = "*",
        first_height: SeriesPattern21<Height> = "first_height",
    } }
    shape! { MappingsMonth6 at "series().mappings.month6" {
        date: SeriesPattern20<Date> = "*",
        first_height: SeriesPattern20<Height> = "first_height",
    } }
    shape! { MappingsMonth3 at "series().mappings.month3" {
        date: SeriesPattern19<Date> = "*",
        first_height: SeriesPattern19<Height> = "first_height",
    } }
    shape! { MappingsMonth1 at "series().mappings.month1" {
        date: SeriesPattern18<Date> = "*",
        first_height: SeriesPattern18<Height> = "first_height",
    } }
    shape! { MappingsWeek1 at "series().mappings.week1" {
        date: SeriesPattern17<Date> = "*",
        first_height: SeriesPattern17<Height> = "first_height",
    } }
    shape! { MappingsDay3 at "series().mappings.day3" {
        date: SeriesPattern16<Date> = "*",
        first_height: SeriesPattern16<Height> = "first_height",
    } }
    shape! { MappingsDay1 at "series().mappings.day1" {
        date: SeriesPattern15<Date> = "*",
        first_height: SeriesPattern15<Height> = "first_height",
    } }
    shape! { MappingsHour12 at "series().mappings.hour12" {
        first_height: SeriesPattern14<Height> = "*",
    } }
    shape! { MappingsHour4 at "series().mappings.hour4" {
        first_height: SeriesPattern13<Height> = "*",
    } }
    shape! { MappingsHour1 at "series().mappings.hour1" {
        first_height: SeriesPattern12<Height> = "*",
    } }
    shape! { MappingsMinute30 at "series().mappings.minute30" {
        first_height: SeriesPattern11<Height> = "*",
    } }
    shape! { MappingsMinute10 at "series().mappings.minute10" {
        first_height: SeriesPattern10<Height> = "*",
    } }
    shape! { MappingsHalvingEpoch at "series().mappings.halving_epoch" {
        first_height: SeriesPattern23<Height> = "*",
    } }
    shape! { MappingsDifficultyEpoch at "series().mappings.difficulty_epoch" {
        first_height: SeriesPattern24<Height> = "*",
    } }
    shape! { MappingsHeight at "series().mappings.height" {
        minute10: SeriesPattern25<Minute10> = "*_minute10",
        minute30: SeriesPattern25<Minute30> = "*_minute30",
        hour1: SeriesPattern25<Hour1> = "*_hour1",
        hour4: SeriesPattern25<Hour4> = "*_hour4",
        hour12: SeriesPattern25<Hour12> = "*_hour12",
        day1: SeriesPattern25<Day1> = "*_day1",
        day3: SeriesPattern25<Day3> = "*_day3",
        difficulty_epoch: SeriesPattern25<DifficultyEpoch> = "difficulty_epoch",
        halving_epoch: SeriesPattern25<HalvingEpoch> = "halving_epoch",
        week1: SeriesPattern25<Week1> = "*_week1",
        month1: SeriesPattern25<Month1> = "*_month1",
        month3: SeriesPattern25<Month3> = "*_month3",
        month6: SeriesPattern25<Month6> = "*_month6",
        year1: SeriesPattern25<Year1> = "*_year1",
        year10: SeriesPattern25<Year10> = "*_year10",
    } }
    shape! { MappingsOpReturn at "series().mappings.scripts.op_return" {
        identity: SeriesPattern33<OpReturnOutputIndex> = "*",
    } }
    shape! { MappingsUnknownScript at "series().mappings.scripts.unknown_script" {
        identity: SeriesPattern43<UnknownScriptOutputIndex> = "*",
    } }
    shape! { EmptyScript at "series().mappings.scripts.empty_script" {
        identity: SeriesPattern32<EmptyScriptOutputIndex> = "*",
    } }
    shape! { MappingsP2ms at "series().mappings.scripts.p2ms" {
        identity: SeriesPattern35<P2MSOutputIndex> = "*",
    } }
    shape! { Script at "series().mappings.scripts" {
        p2ms: MappingsP2ms = "p2ms_*",
        empty_script: EmptyScript = "empty_script_*",
        unknown_script: MappingsUnknownScript = "unknown_script_*",
        op_return: MappingsOpReturn = "op_return_*",
    } }
    shape! { MappingsP2a at "series().mappings.addresses.p2a" {
        identity: SeriesPattern34<P2AAddressIndex> = "*_index",
        address: SeriesPattern34<Address> = "*",
    } }
    shape! { MappingsP2tr at "series().mappings.addresses.p2tr" {
        identity: SeriesPattern40<P2TRAddressIndex> = "*_index",
        address: SeriesPattern40<Address> = "*",
    } }
    shape! { MappingsP2wsh at "series().mappings.addresses.p2wsh" {
        identity: SeriesPattern42<P2WSHAddressIndex> = "*_index",
        address: SeriesPattern42<Address> = "*",
    } }
    shape! { MappingsP2wpkh at "series().mappings.addresses.p2wpkh" {
        identity: SeriesPattern41<P2WPKHAddressIndex> = "*_index",
        address: SeriesPattern41<Address> = "*",
    } }
    shape! { MappingsP2sh at "series().mappings.addresses.p2sh" {
        identity: SeriesPattern39<P2SHAddressIndex> = "*_index",
        address: SeriesPattern39<Address> = "*",
    } }
    shape! { MappingsP2pkh at "series().mappings.addresses.p2pkh" {
        identity: SeriesPattern38<P2PKHAddressIndex> = "*_index",
        address: SeriesPattern38<Address> = "*",
    } }
    shape! { MappingsP2pk33 at "series().mappings.addresses.p2pk33" {
        identity: SeriesPattern36<P2PK33AddressIndex> = "*_index",
        address: SeriesPattern36<Address> = "*",
    } }
    shape! { MappingsP2pk65 at "series().mappings.addresses.p2pk65" {
        identity: SeriesPattern37<P2PK65AddressIndex> = "*_index",
        address: SeriesPattern37<Address> = "*",
    } }
    shape! { IndexerOpReturn at "series().indexer.op_return" {
        first_index: SeriesPattern25<OpReturnOutputIndex> = "first_*_output_index",
        tx_index: SeriesPattern33<TxIndex> = "*_output_tx_index",
        protocol: SeriesPattern33<OpReturnKind> = "*_protocol",
        post_op_return_bytes: SeriesPattern33<Bytes> = "post_*_bytes",
    } }
    shape! { IndexerUnknownScript at "series().indexer.scripts.unknown_script" {
        first_index: SeriesPattern25<UnknownScriptOutputIndex> = "first_*_output_index",
        tx_index: SeriesPattern43<TxIndex> = "*_output_tx_index",
        legacy_sigop_cost: SeriesPattern43<SigOps> = "*_legacy_sigop_cost",
    } }
    shape! { ScriptType at "series().indexer.scripts.empty_script" {
        first_index: SeriesPattern25<EmptyScriptOutputIndex> = "first_*_index",
        tx_index: SeriesPattern32<TxIndex> = "*_tx_index",
    } }
    shape! { IndexerP2ms at "series().indexer.scripts.p2ms" {
        first_index: SeriesPattern25<P2MSOutputIndex> = "first_*_output_index",
        tx_index: SeriesPattern35<TxIndex> = "*_output_tx_index",
        legacy_sigop_cost: SeriesPattern35<SigOps> = "*_legacy_sigop_cost",
    } }
    shape! { Scripts at "series().indexer.scripts" {
        p2ms: IndexerP2ms = "p2ms",
        empty_script: ScriptType = "empty_*_output",
        unknown_script: IndexerUnknownScript = "unknown_*",
    } }
    shape! { IndexerP2a at "series().indexer.addresses.p2a" {
        first_index: SeriesPattern25<P2AAddressIndex> = "first_*_address_index",
        bytes: SeriesPattern34<P2ABytes> = "*_bytes",
    } }
    shape! { IndexerP2tr at "series().indexer.addresses.p2tr" {
        first_index: SeriesPattern25<P2TRAddressIndex> = "first_*_address_index",
        bytes: SeriesPattern40<P2TRBytes> = "*_bytes",
    } }
    shape! { IndexerP2wsh at "series().indexer.addresses.p2wsh" {
        first_index: SeriesPattern25<P2WSHAddressIndex> = "first_*_address_index",
        bytes: SeriesPattern42<P2WSHBytes> = "*_bytes",
    } }
    shape! { IndexerP2wpkh at "series().indexer.addresses.p2wpkh" {
        first_index: SeriesPattern25<P2WPKHAddressIndex> = "first_*_address_index",
        bytes: SeriesPattern41<P2WPKHBytes> = "*_bytes",
    } }
    shape! { IndexerP2sh at "series().indexer.addresses.p2sh" {
        first_index: SeriesPattern25<P2SHAddressIndex> = "first_*_address_index",
        bytes: SeriesPattern39<P2SHBytes> = "*_bytes",
    } }
    shape! { IndexerP2pkh at "series().indexer.addresses.p2pkh" {
        first_index: SeriesPattern25<P2PKHAddressIndex> = "first_*_address_index",
        bytes: SeriesPattern38<P2PKHBytes> = "*_bytes",
    } }
    shape! { IndexerP2pk33 at "series().indexer.addresses.p2pk33" {
        first_index: SeriesPattern25<P2PK33AddressIndex> = "first_*_address_index",
        bytes: SeriesPattern36<P2PK33Bytes> = "*_bytes",
    } }
    shape! { IndexerP2pk65 at "series().indexer.addresses.p2pk65" {
        first_index: SeriesPattern25<P2PK65AddressIndex> = "first_*_address_index",
        bytes: SeriesPattern37<P2PK65Bytes> = "*_bytes",
    } }
    shape! { Addrs<A, B, C, D, E, F, G, H> at "series().indexer.addresses" {
        p2pk65: A = "p2pk65_*",
        p2pk33: B = "p2pk33_*",
        p2pkh: C = "p2pkh_*",
        p2sh: D = "p2sh_*",
        p2wpkh: E = "p2wpkh_*",
        p2wsh: F = "p2wsh_*",
        p2tr: G = "p2tr_*",
        p2a: H = "p2a_*",
    } }
    shape! { Mappings at "series().mappings" {
        addresses: Addrs<MappingsP2pk65, MappingsP2pk33, MappingsP2pkh, MappingsP2sh, MappingsP2wpkh, MappingsP2wsh, MappingsP2tr, MappingsP2a> = "address",
        scripts: Script = "output_index",
        height: MappingsHeight = "block",
        difficulty_epoch: MappingsDifficultyEpoch = "first_height",
        halving_epoch: MappingsHalvingEpoch = "first_height",
        minute10: MappingsMinute10 = "first_height",
        minute30: MappingsMinute30 = "first_height",
        hour1: MappingsHour1 = "first_height",
        hour4: MappingsHour4 = "first_height",
        hour12: MappingsHour12 = "first_height",
        day1: MappingsDay1 = "*",
        day3: MappingsDay3 = "*",
        week1: MappingsWeek1 = "*",
        month1: MappingsMonth1 = "*",
        month3: MappingsMonth3 = "*",
        month6: MappingsMonth6 = "*",
        year1: MappingsYear1 = "*",
        year10: MappingsYear10 = "*",
        tx_index: MappingsTxIndex = "tx",
        txin_index: TxinIndex = "txin_index",
        txout_index: TxoutIndex = "txout_index",
        timestamp: Timestamps = "timestamp",
    } }
    shape! { IndexerOutputs at "series().indexer.outputs" {
        first_txout_index: SeriesPattern25<TxOutIndex> = "first_txout_index",
        value: SeriesPattern30<Sats> = "*_value",
        output_type: SeriesPattern30<OutputType> = "*_type",
        type_index: SeriesPattern30<TypeIndex> = "type_index",
    } }
    shape! { IndexerInputs at "series().indexer.inputs" {
        first_txin_index: SeriesPattern25<TxInIndex> = "first_txin_*",
        outpoint: SeriesPattern29<OutPoint> = "outpoint",
        txout_index: SeriesPattern29<TxOutIndex> = "spent_txout_*",
        tx_index: SeriesPattern28<TxIndex> = "input_tx_*",
        output_type: SeriesPattern28<OutputType> = "output_type",
        type_index: SeriesPattern29<TypeIndex> = "type_*",
        value: SeriesPattern28<Sats> = "input_value",
    } }
    shape! { CountSeries at "series().indexer.transactions.features.one_input" {
        block: SeriesPattern25<Count> = "*",
    } }
    shape! { VersionCount<A> at "series().transactions.versions" {
        v1: A = "v1_*",
        v2: A = "v2_*",
        v3: A = "v3_*",
        other: A = "other_version_*",
    } }
    shape! { Transactions at "series().transactions" {
        count: InputsFlowStats = "*_count",
        plain: TxCount = "plain_*",
        features: Features = "*",
        vsize: Vsize = "*_vsize",
        fees: Fees = "*",
        inscription: Inscription = "inscription",
        patterns: Patterns = "coinjoin",
        nonstandard: TransactionsFlagged = "nonstandard",
        versions: VersionCount<TxCount> = "*",
        transfer_volume: ValueFlow = "transfer_volume",
        payments: Payments = "payment_count",
        timelocks: Timelocks = "locktime_*_count",
        spending: Spending = "spending_*_count",
        ephemeral_dust: Flow<Count> = "ephemeral_dust_spending_*_count",
        same_block_spending: Flow<Count> = "same_block_spending_*_count",
        per_second: Windows<Option<PerSecond>> = "*_per_second",
    } }
    shape! { IndexerFeature at "series().indexer.transactions.features.epobc" {
        flag: SeriesPattern27<Boolean> = "is_*",
        block: SeriesPattern25<Count> = "*_tx_count",
    } }
    shape! { Feature at "series().indexer.transactions.features.annex" {
        flag: SeriesPattern27<Boolean> = "has_*",
        block: SeriesPattern25<Count> = "*_tx_count",
    } }
    shape! { TransactionFeatures at "series().indexer.transactions.features" {
        p2pk: Feature = "p2pk",
        p2pkh: Feature = "p2pkh",
        p2ms: Feature = "p2ms",
        p2sh: Feature = "p2sh",
        p2wpkh: Feature = "p2wpkh",
        p2wsh: Feature = "p2wsh",
        p2tr: Feature = "p2tr",
        p2a: Feature = "p2a",
        empty_script: Feature = "empty_script",
        unknown_script: Feature = "unknown_script",
        post_quantum_script: Feature = "post_quantum_script",
        op_return: Feature = "op_return",
        fake_pubkey: Feature = "fake_pubkey",
        fake_scripthash: Feature = "fake_scripthash",
        inscription: Feature = "inscription",
        annex: Feature = "annex",
        sighash_all: Feature = "*_all",
        sighash_none: Feature = "*_none",
        sighash_single: Feature = "*_single",
        sighash_default: Feature = "*_default",
        sighash_anyone_can_pay: Feature = "*_anyone_can_pay",
        rbf_signaling: IndexerFeature = "rbf_signaling",
        dust_output: Feature = "dust_output",
        epobc: IndexerFeature = "epobc",
        one_input: CountSeries = "one_input_tx_count",
        one_output: CountSeries = "one_output_tx_count",
    } }
    shape! { IndexerTransactions at "series().indexer.transactions" {
        first_tx_index: SeriesPattern25<TxIndex> = "first_*_index",
        txid: SeriesPattern27<Txid> = "txid",
        version: SeriesPattern27<TxVersion> = "*_version",
        locktime: SeriesPattern27<RawLockTime> = "*_locktime",
        weight: SeriesPattern27<Weight> = "*_weight",
        size: SeriesPattern27<Bytes> = "*_size",
        sigop_cost: SeriesPattern27<SigOps> = "*_sigop_cost",
        first_txin_index: SeriesPattern27<TxInIndex> = "first_txin_index",
        first_txout_index: SeriesPattern27<TxOutIndex> = "first_txout_index",
        features: TransactionFeatures = "sighash",
        versions: VersionCount<CountSeries> = "*_count",
    } }
    shape! { IndexerBlocks at "series().indexer.blocks" {
        blockhash: SeriesPattern25<BlockHash> = "blockhash",
        coinbase_tag: SeriesPattern25<CoinbaseTag> = "coinbase_tag",
        timestamp: SeriesPattern25<Timestamp> = "timestamp",
        median_time: SeriesPattern25<Timestamp> = "median_time",
        size: SeriesPattern25<Bytes> = "block_size",
        weight: SeriesPattern25<Weight> = "block_weight",
        segwit_tx_count: SeriesPattern25<Count> = "*_count",
        segwit_tx_size: SeriesPattern25<Bytes> = "*_size",
        segwit_tx_weight: SeriesPattern25<Weight> = "*_weight",
    } }
    shape! { Indexer at "series().indexer" {
        blocks: IndexerBlocks = "segwit_*",
        transactions: IndexerTransactions = "*",
        inputs: IndexerInputs = "index",
        outputs: IndexerOutputs = "output",
        addresses: Addrs<IndexerP2pk65, IndexerP2pk33, IndexerP2pkh, IndexerP2sh, IndexerP2wpkh, IndexerP2wsh, IndexerP2tr, IndexerP2a> = "",
        scripts: Scripts = "script",
        op_return: IndexerOpReturn = "op_return",
    } }
    shape! { SeriesTree at "series()" {
        indexer: Indexer = "tx",
        mappings: Mappings = "date",
        price: Price = "price",
        blocks: Blocks = "block",
        inputs: Inputs = "count",
        outputs: Outputs = "output",
        transactions: Transactions = "tx",
        mining: Mining = "hash",
        op_return: OpReturn = "op_return",
        pools: Pools = "pool",
        patoshi: Patoshi = "patoshi",
        utxo_set: UtxoSetSeries = "circulating_supply",
        market: Market = "price",
        age: Age = "age",
        utxos: Utxos = "amount",
        addresses: Addresses = "address",
        holders: Holders = "age",
        entry: Entry = "entry",
        profitability: Profitability = "sth",
        supply: Supply = "supply",
        cointime: Cointime = "age",
        coinflow: Coinflow = "age",
        bedrock: Bedrock = "bedrock",
        rarity_meter: RarityMeter = "rarity",
    } }
    #[deprecated(
        note = "Use `Reuse`: the same type under its current name, with every field it had."
    )]
    pub type Exposed = Reuse;
    #[deprecated(
        note = "Use `ReusedEvents`: the same type under its current name, with every field it had."
    )]
    pub type AddressesReuseEvents = ReusedEvents;
    #[deprecated(
        note = "Use `AwakeEntrySupply`: the same type under its current name, with every field it had."
    )]
    pub type EntrySupply<A> = AwakeEntrySupply<A>;
    #[deprecated(
        note = "Use `AwakeEntryCapital`: the same type under its current name, with every field it had."
    )]
    pub type EntryCapital = AwakeEntryCapital;
    #[deprecated(
        note = "Use `AwakeEntrySupplyBetweenP95AndP98Floors`: the same type under its current name, with every field it had."
    )]
    pub type AwakeEntrySupplyBelowP99_9Floor = AwakeEntrySupplyBetweenP95AndP98Floors;
    #[deprecated(
        note = "Use `MobileEntrySupplyBetweenP95AndP98Floors`: the same type under its current name, with every field it had."
    )]
    pub type MobileEntrySupplyBelowP99_9Floor = MobileEntrySupplyBetweenP95AndP98Floors;
    #[deprecated(
        note = "Use `UnweightedEntrySupplyBetweenP95AndP98Floors`: the same type under its current name, with every field it had."
    )]
    pub type UnweightedEntrySupplyBelowP99_9Floor = UnweightedEntrySupplyBetweenP95AndP98Floors;
}
pub use tree::SeriesTree;
/// The optional parameters of [`BitviewClient::get_series_ranking`].
#[derive(Clone, Debug, Default)]
pub struct GetSeriesRankingOptions {
    /// `highest` (default) or `lowest` first.
    pub order: Option<RankingOrder>,
    /// How many rows to list, 1 to 100 (default: 10).
    pub limit: Option<usize>,
    /// The first row ranked. Without it, the first with a value other than 0: what didn't exist yet was counted 0.
    pub start: Option<RangeIndex>,
    /// The row after the last one ranked. Without it, all to the latest.
    pub end: Option<RangeIndex>,
    /// A row whose own rank is wanted, listed or not: `977698`, a day, or `-1` for the last one ranked.
    pub at: Option<RangeIndex>,
}

/// The optional parameters of [`BitviewClient::get_address_history`].
#[derive(Clone, Debug, Default)]
pub struct GetAddressHistoryOptions {
    /// From this block on: a height, a date (its first block, UTC) or a UTC time; a negative number counts back from the
    /// last block.
    pub start: Option<RangeIndex>,
    /// Up to this block, not included, written as `start`: `end=2026-01-01` ends with the last block of 2025. Payments not
    /// in a block yet are then left out.
    pub end: Option<RangeIndex>,
    /// `newest` (default) or `oldest` first.
    pub order: Option<HistoryOrder>,
    /// Only the payments older than this transaction, or with `order=oldest` the newer ones: one of the address's in a
    /// block, the last row's `txid` for the next page. Any other answers 422.
    pub after_txid: Option<Txid>,
    /// Rows to return, from the first in the order asked, at most 100, beside those of payments not in a block yet.
    /// Without it, everything asked for has to fit in 100, or the request is refused.
    pub limit: Option<usize>,
    pub format: Option<Format>,
}

/// A method per API endpoint, and the typed series tree.
pub struct BitviewClient {
    base: Arc<BitviewClientBase>,
    series: OnceLock<Box<SeriesTree>>,
}

impl BitviewClient {
    pub const VERSION: &'static str = "v2026.12.6";

    pub fn new(base_url: impl Into<String>) -> Self {
        let base = Arc::new(BitviewClientBase::new(base_url));
        Self {
            base,
            series: OnceLock::new(),
        }
    }

    pub fn with_options(options: BitviewClientOptions) -> Self {
        let base = Arc::new(BitviewClientBase::with_options(options));
        Self {
            base,
            series: OnceLock::new(),
        }
    }

    /// The typed series tree, built on first use.
    pub fn series(&self) -> &SeriesTree {
        self.series
            .get_or_init(|| Box::new(SeriesTree::build(self.base.clone(), String::new())))
    }

    /// A series by a name known only at runtime; [`series`](Self::series) has the typed paths.
    pub fn series_endpoint(
        &self,
        series: impl Into<SeriesName>,
        index: Index,
    ) -> SeriesEndpoint<serde_json::Value> {
        SeriesEndpoint::new(self.base.clone(), Arc::from(series.into().as_str()), index)
    }

    /// Like [`series_endpoint`](Self::series_endpoint) with date selectors; `Err` if the index is
    /// not date-based.
    pub fn date_series_endpoint(
        &self,
        series: impl Into<SeriesName>,
        index: Index,
    ) -> Result<DateSeriesEndpoint<serde_json::Value>> {
        if !index.is_date_based() {
            return Err(BitviewError::new(format!(
                "{} is not a date-based index",
                index.name()
            )));
        }
        Ok(SeriesEndpoint::new(
            self.base.clone(),
            Arc::from(series.into().as_str()),
            index,
        ))
    }

    /// Fetch address hash-prefix matches from raw payload bytes matching `address_type` length.
    pub fn get_address_payload_hash_prefix_matches(
        &self,
        address_type: AddressOutputType,
        payload: &[u8],
        nibbles: usize,
    ) -> Result<AddressHashPrefixMatches> {
        validate_address_payload_for_type(address_type, payload)?;
        let prefix = address_payload_hash_prefix(payload, nibbles)?;
        self.get_address_hash_prefix_matches(address_type, &prefix)
    }

    /// Fetch address hash-prefix matches for a mainnet Bitcoin address.
    pub fn get_address_hash_prefix_matches_for_address(
        &self,
        address: &str,
        nibbles: usize,
    ) -> Result<AddressHashPrefixMatches> {
        let hashed = address_hash_prefix(address, nibbles)?;
        self.get_address_hash_prefix_matches(hashed.address_type, &hashed.prefix)
    }

    /// Health check
    ///
    /// Whether the server is up, with its version, its uptime, how many requests it answered since it started, and how far its data is behind the chain. That last part is the answer of `GET /api/server/sync`. No request asks the Bitcoin node. `status` says the server answers, whatever `blocks_behind` is, whether its node answers (`node_silent_since`) and whether that node has lost its connections (`node_alone_since`). While a block is being processed it reads the last published state; an empty index answers 503 `state_updating` at once. Answers are not cached.
    ///
    /// Endpoint: `GET /health`
    pub fn get_health(&self) -> Result<Health> {
        self.base.get_json("/health")
    }

    /// API version
    ///
    /// The version of Bitview the server runs: a release's number, or the short id of the commit it was built from.
    ///
    /// Endpoint: `GET /version`
    pub fn get_version(&self) -> Result<ServerVersion> {
        self.base.get_json("/version")
    }

    /// Sync status
    ///
    /// How far the server's data is behind the Bitcoin chain: the last block it has indexed and the last one its node has seen. The server follows its node's tip by itself, and no request asks the node. The two heights differ while a new block is being indexed; the answer is one snapshot. `node_silent_since` says since when the node answers nothing, null while it answers. `node_alone_since` says since when it has been connected to no other node, so blocks may be missing from both heights.
    ///
    /// Endpoint: `GET /api/server/sync`
    pub fn get_sync_status(&self) -> Result<SyncStatus> {
        self.base.get_json("/api/server/sync")
    }

    /// Logs
    ///
    /// The server's last log lines, at most 1,000, oldest first: requests (status, method, path and duration; never who made them) and everything else it logs. To read on, send the answer's `next` back as `after`: the lines since, each once. A jump in `seq` shows lines that left memory before the next request; another `started_unix_ms` shows the server restarted, or another server answered, and that answer has every kept line. If an answer has a `bitview-origin` header, several servers share this address: send the next requests to the URL it names to stay on one. Answers are cached for a second.
    ///
    /// Endpoint: `GET /api/server/logs`
    pub fn get_logs(&self, after: Option<&str>) -> Result<Logs> {
        let mut query = Vec::new();
        if let Some(v) = after {
            query.push(query_pair("after", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/server/logs{}", query_str);
        self.base.get_json(&path)
    }

    /// Disk usage
    ///
    /// How much disk space Bitview's data and the Bitcoin node's block files take, in bytes. Bitview's total is its indexer stores' table files as the stores track them, plus the allocated bytes (file lengths on non-Unix platforms) of every other file in its data directory, the server's own logs left out, measured when the server starts and after each indexed block. The node's total is its own estimate (`getblockchaininfo`'s `size_on_disk`: block and undo files, without its block index), as of the node's last new tip. No request reads the filesystem or asks the node. The ETag is made from both totals.
    ///
    /// Endpoint: `GET /api/server/disk`
    pub fn get_disk_usage(&self) -> Result<DiskUsage> {
        self.base.get_json("/api/server/disk")
    }

    /// Series catalog
    ///
    /// The available series as a tree of categories and subcategories. A series renamed since a release sits at its released place too, under its released id, which answers as an alias: its description opens with `Earlier id of` and the current id.
    ///
    /// Endpoint: `GET /api/series`
    pub fn get_series_tree(&self) -> Result<TreeNode> {
        self.base.get_json("/api/series")
    }

    /// Catalog front
    ///
    /// The sheets the Catalog page sorts every series into, in its order, each with how many series it holds and the one that stands for it.
    ///
    /// Endpoint: `GET /api/catalog`
    pub fn get_catalog(&self) -> Result<Catalog> {
        self.base.get_json("/api/catalog")
    }

    /// Catalog sheet
    ///
    /// Every series of one sheet, under the names their own descriptions open with. Series that measure the same thing are one figure, whose id is its first series': `series` gives each its id and the words that tell it apart, as places in the sheet's `choices` laid end to end, the plainest first. The figures people ask for most stand first in their group, as of the release.
    ///
    /// Endpoint: `GET /api/catalog/{sheet}`
    pub fn get_catalog_sheet(&self, sheet: &str) -> Result<CatalogSheet> {
        self.base
            .get_json(&format!("/api/catalog/{}", path_segment(sheet)))
    }

    /// Series count
    ///
    /// How many series Bitview has: `distinct` counts each current series id once, whatever its indexes, and leaves out the earlier ids that renamed series still answer to. It is the number of names in `/api/series/list`, and of those in `/api/series` whose description doesn't open with `Earlier id of`.
    ///
    /// Endpoint: `GET /api/series/count`
    pub fn get_series_count(&self) -> Result<DetailedSeriesCount> {
        self.base.get_json("/api/series/count")
    }

    /// List available indexes
    ///
    /// Every index a series can be read at, such as one row a day (`day1`) or one a block (`height`), by the name the series calls take.
    ///
    /// Endpoint: `GET /api/series/indexes`
    pub fn list_indexes(&self) -> Result<Vec<Index>> {
        self.base.get_json("/api/series/indexes")
    }

    /// Series list
    ///
    /// The names of the available series, a page at a time: all of them, or with `q` only those that contain that text as written. `q` takes at most 1024 UTF-8 bytes; to find series by words, use `GET /api/series/search`.
    ///
    /// Endpoint: `GET /api/series/list`
    pub fn list_series(
        &self,
        page: Option<usize>,
        per_page: Option<usize>,
        q: Option<&str>,
    ) -> Result<PaginatedSeries> {
        let mut query = Vec::new();
        if let Some(v) = page {
            query.push(query_pair("page", v));
        }
        if let Some(v) = per_page {
            query.push(query_pair("per_page", v));
        }
        if let Some(v) = q {
            query.push(query_pair("q", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/series/list{}", query_str);
        self.base.get_json(&path)
    }

    /// Search series
    ///
    /// The ids of the series that fit a question or a few plain words, best match first: those whose name, id or one sentence about them says every word ("bitcoin" goes without saying); when none fits them all, the closest. `GET /api/series/search/latest` says which they are, with what each is, its latest value and how much of the question it meets. A series is an on-chain metric: MVRV, realized price, SOPR, NUPL, supply held by long-term or short-term holders, coin age, addresses by balance, hashrate, fees, volume, and thousands more. Start here for any metric question, then read an id with `GET /api/series/{series}/{index}/latest` or `GET /api/series/{series}/{index}`. The first results are each of another figure, its series that fits the words best; the other series of those figures follow. A word counts for more in a name than in a description, and a rare word for more than a common one; a typing error and a word cut short are read as the nearest word there is. The decoded q parameter is limited to 1024 UTF-8 bytes.
    ///
    /// Endpoint: `GET /api/series/search`
    pub fn search_series(&self, q: &str, limit: Option<usize>) -> Result<Vec<SeriesName>> {
        let mut query = Vec::new();
        query.push(query_pair("q", q));
        if let Some(v) = limit {
            query.push(query_pair("limit", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/series/search{}", query_str);
        self.base.get_json(&path)
    }

    /// Search series, with their latest values
    ///
    /// What is MVRV now, in one call: the series closest to a question or to a few plain words, best first, each with what it is, its latest value and its unit. `match` says whether a series is what was asked: `full` when its name, its id or one sentence about it says every word, `closest` when none does, or the question has a date or a "not", with `met` for how much of it the series says; `series` is empty when nothing is close. `searched_for` gives the words as they were read when one was a typing error or cut short. Every value is as of one block, whose `height` and `time` come once. A series that has no value per block is read at its current day, and `unfinished` says that this day isn't over. `value` is `null` where the series has none at that block, never 0. The decoded q parameter is limited to 1024 UTF-8 bytes.
    ///
    /// Endpoint: `GET /api/series/search/latest`
    pub fn search_series_latest(&self, q: &str, limit: Option<usize>) -> Result<SearchLatest> {
        let mut query = Vec::new();
        query.push(query_pair("q", q));
        if let Some(v) = limit {
            query.push(query_pair("limit", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/series/search/latest{}", query_str);
        self.base.get_json(&path)
    }

    /// Get series info
    ///
    /// What a series measures and how it can be read: its description, unit and value type, how its values combine over time (the accumulation), the indexes it is served at, and those where values can be null. The description and the unit are left out when a series has none. The decoded series name is limited to 1024 UTF-8 bytes.
    ///
    /// Endpoint: `GET /api/series/{series}`
    pub fn get_series_info(&self, series: SeriesName) -> Result<SeriesInfo> {
        self.base
            .get_json(&format!("/api/series/{}", path_segment(series)))
    }

    /// Get series data
    ///
    /// The values of an on-chain metric (a series), all of them or a range, as JSON or CSV. The range is given as row numbers, dates (`2026-12-20`) or UTC times (`2026-12-20T00:00:00Z`), never as Unix seconds; `GET /api/series/search` finds the series' id. The values come with no dates beside them: `GET /api/series/{series}/{index}/table` answers the same rows, each with its date, and what the values measure. By a period of time (`day1`, `week1`, `month1`), the last value is the current period's: it stands at the latest block and changes until the period is over. `end=-1` leaves it out.
    ///
    /// Endpoint: `GET /api/series/{series}/{index}`
    pub fn get_series(
        &self,
        series: SeriesName,
        index: Index,
        start: Option<RangeIndex>,
        end: Option<RangeIndex>,
        limit: Option<Limit>,
        format: Option<Format>,
    ) -> Result<FormatResponse<SeriesData>> {
        let mut query = Vec::new();
        if let Some(v) = start {
            query.push(query_pair("start", v));
        }
        if let Some(v) = end {
            query.push(query_pair("end", v));
        }
        if let Some(v) = limit {
            query.push(query_pair("limit", v));
        }
        if let Some(v) = format {
            query.push(query_pair("format", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/api/series/{}/{}{}",
            path_segment(series),
            index.name(),
            query_str
        );
        if format == Some(Format::CSV) {
            self.base.get_text(&path).map(FormatResponse::Csv)
        } else {
            self.base.get_json(&path).map(FormatResponse::Json)
        }
    }

    /// Get series as a table
    ///
    /// One or more series (comma-separated) as rows that can be read alone, each with its date: `/api/series/price,mvrv/day1/table?start=-7` is the last seven days of both. Beside the rows, JSON says what each column holds, which row isn't over yet (a week's total on its third day is not a fall), and, for values made with Bitview's own price, how far off that can be. CSV is the columns and rows alone. The range is given as row numbers, dates (`2026-12-20`) or UTC times (`2026-12-20T00:00:00Z`), `end` not included; `GET /api/series/search` finds a series' id. `date` and `timestamp` needn't be asked for: every row says its own.
    ///
    /// Endpoint: `GET /api/series/{series}/{index}/table`
    pub fn get_series_table(
        &self,
        series: SeriesList,
        index: Index,
        start: Option<RangeIndex>,
        end: Option<RangeIndex>,
        limit: Option<Limit>,
        format: Option<Format>,
    ) -> Result<FormatResponse<SeriesTable>> {
        let mut query = Vec::new();
        if let Some(v) = start {
            query.push(query_pair("start", v));
        }
        if let Some(v) = end {
            query.push(query_pair("end", v));
        }
        if let Some(v) = limit {
            query.push(query_pair("limit", v));
        }
        if let Some(v) = format {
            query.push(query_pair("format", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/api/series/{}/{}/table{}",
            path_segment(series),
            index.name(),
            query_str
        );
        if format == Some(Format::CSV) {
            self.base.get_text(&path).map(FormatResponse::Csv)
        } else {
            self.base.get_json(&path).map(FormatResponse::Json)
        }
    }

    /// Get raw series data
    ///
    /// The values of a series with no object around them, as a plain JSON array or as CSV. `GET /api/series/{series}/{index}` answers the same values inside an object that names their index, type and range, and takes the same parameters. By a period of time (`day1`, `week1`, `month1`), the last value is the current period's and changes until the period is over; `end=-1` leaves it out.
    ///
    /// Endpoint: `GET /api/series/{series}/{index}/data`
    pub fn get_series_data(
        &self,
        series: SeriesName,
        index: Index,
        start: Option<RangeIndex>,
        end: Option<RangeIndex>,
        limit: Option<Limit>,
        format: Option<Format>,
    ) -> Result<FormatResponse<Vec<serde_json::Value>>> {
        let mut query = Vec::new();
        if let Some(v) = start {
            query.push(query_pair("start", v));
        }
        if let Some(v) = end {
            query.push(query_pair("end", v));
        }
        if let Some(v) = limit {
            query.push(query_pair("limit", v));
        }
        if let Some(v) = format {
            query.push(query_pair("format", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/api/series/{}/{}/data{}",
            path_segment(series),
            index.name(),
            query_str
        );
        if format == Some(Format::CSV) {
            self.base.get_text(&path).map(FormatResponse::Csv)
        } else {
            self.base.get_json(&path).map(FormatResponse::Json)
        }
    }

    /// Get latest series value
    ///
    /// The latest value of an on-chain metric (a series), alone rather than inside an object: a bare number has no unit, time or block beside it. By a period of time (`day1`, `week1`, `month1`), it is the current period's and changes until the period is over. The `unit` of `GET /api/series/{series}` says what it counts. `GET /api/series/search` finds the series' id.
    ///
    /// Endpoint: `GET /api/series/{series}/{index}/latest`
    pub fn get_series_latest(&self, series: SeriesName, index: Index) -> Result<serde_json::Value> {
        self.base.get_json(&format!(
            "/api/series/{}/{}/latest",
            path_segment(series),
            index.name()
        ))
    }

    /// Get series data length
    ///
    /// How many rows a series has at an index, the null ones included.
    ///
    /// Endpoint: `GET /api/series/{series}/{index}/len`
    pub fn get_series_len(&self, series: SeriesName, index: Index) -> Result<usize> {
        self.base.get_json(&format!(
            "/api/series/{}/{}/len",
            path_segment(series),
            index.name()
        ))
    }

    /// Get series version
    ///
    /// A number that changes when the way a series is computed or stored changes, not when it gets new values. New blocks and reorganizations don't by themselves change it.
    ///
    /// Endpoint: `GET /api/series/{series}/{index}/version`
    pub fn get_series_version(&self, series: SeriesName, index: Index) -> Result<u32> {
        self.base.get_json(&format!(
            "/api/series/{}/{}/version",
            path_segment(series),
            index.name()
        ))
    }

    /// Bulk series data
    ///
    /// The values of several series at once, read at one index and over one range. JSON answers an array with one `SeriesData` object per series, in the order asked, CSV one table. In JSON, a name no series has gets `{"series", "error"}` in its place, and the others keep their values; CSV with such a name, or a request with no other, is refused with a 404. For a single series, use `GET /api/series/{series}/{index}`. For rows with their dates, use `GET /api/series/{series}/{index}/table`, which takes several series too. By a period of time (`day1`, `week1`, `month1`), each series' last value is the current period's and changes until the period is over; `end=-1` leaves it out.
    ///
    /// Endpoint: `GET /api/series/bulk`
    pub fn get_series_bulk(
        &self,
        series: SeriesList,
        index: Index,
        start: Option<RangeIndex>,
        end: Option<RangeIndex>,
        limit: Option<Limit>,
        format: Option<Format>,
    ) -> Result<FormatResponse<Vec<SeriesDataItem>>> {
        let mut query = Vec::new();
        query.push(query_pair("series", series));
        query.push(query_pair("index", index.name()));
        if let Some(v) = start {
            query.push(query_pair("start", v));
        }
        if let Some(v) = end {
            query.push(query_pair("end", v));
        }
        if let Some(v) = limit {
            query.push(query_pair("limit", v));
        }
        if let Some(v) = format {
            query.push(query_pair("format", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/series/bulk{}", query_str);
        if format == Some(Format::CSV) {
            self.base.get_text(&path).map(FormatResponse::Csv)
        } else {
            self.base.get_json(&path).map(FormatResponse::Json)
        }
    }

    /// Compute a formula over series
    ///
    /// The result of a formula over series, such as `market_cap / realized_cap`, computed by the server: one value, or one per row. It reads the series, by their ids from `GET /api/series/search`, at one index and over one range (rows selected as `GET /api/series/{series}/{index}` selects them). Row by row: numbers, `+ - * / ^`, comparisons `< > <= >= == !=` (true or false; arithmetic reads true as 1) joined by `and` and `or`, `abs`, `log`, `log10`, `sqrt`, `exp`, `min(a, b)`, `max(a, b)`, `mod(a, b)` (what is left of `a` divided by `b`), `sma(x, n)`, `lag(x, n)`, `change(x, n)` (`n` rows back; earlier rows are read for them), `cumsum(x)` (from the range's start), `cummax(x)` and `cummin(x)` (the highest or lowest since the series began). Or one value over the range: `sum`, `mean`, `median`, `min`, `max`, `first`, `last`, `count` (rows present and not false, so `count(x > 3)` counts the rows where it holds), `argmax` or `argmin` (the highest or lowest value, its row, and on a calendar index its date, or its time where a row is shorter than a day). Only the rows where a condition holds: `mean(x / (y > 3))`, as a division by false is null. The last row where a condition held: `argmax(cumsum(x > 3))`; its value is how many rows did, 0 for none. Nulls stay null and are left out of reductions. Answers `{"value": …}`, or row by row `{"index", "start", "end", "data"}`; with a `note` when the range starts after the latest block, so holds no row. Examples: `count(price_close < realized_price)` on `day1` over 2024; `argmax(fees)` over a year of `height`; `market_cap / realized_cap` at a date; `mean(tx_count / (mod(timestamp - 172800, 604800) < 172800))` on `day1`, Saturdays and Sundays alone; `(5896.5 - 7037.9) / 7037.9 * 100` (numbers alone need no index). The highest or lowest rows of one series, over every block too: `GET /api/series/{series}/{index}/ranking`. Bounds: 1000 bytes, 64 terms, 10 levels of nesting, 8 series, and 3000000 units of work: rows read (earlier rows windows need included) × the formula's cost per row, where each number, series and operation costs 1 except ^ 16, mod 5, exp 8, log 6, log10 6, sma 4, median 4, and each distinct series read adds 6 (40 for a series read through its decimals: 32-bit floats, and exact BTC sums).
    ///
    /// Endpoint: `GET /api/series/compute`
    pub fn compute_series(
        &self,
        formula: &str,
        index: Option<Index>,
        start: Option<RangeIndex>,
        end: Option<RangeIndex>,
        limit: Option<Limit>,
    ) -> Result<serde_json::Value> {
        let mut query = Vec::new();
        query.push(query_pair("formula", formula));
        if let Some(v) = index {
            query.push(query_pair("index", v.name()));
        }
        if let Some(v) = start {
            query.push(query_pair("start", v));
        }
        if let Some(v) = end {
            query.push(query_pair("end", v));
        }
        if let Some(v) = limit {
            query.push(query_pair("limit", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/series/compute{}", query_str);
        self.base.get_json(&path)
    }

    /// Available URPD cohorts
    ///
    /// The groups of coins (cohorts) whose price distribution can be read: the URPD, how much bitcoin last moved at each price. The age aggregates come first (`all`, `sth`, `lth`, `age_under_4m`, ...), then the age bands from the youngest (`age_under_1h`, `age_1h_to_1d`, ...). The list is empty until a UTXO set is published, and on a chain without prices, as off mainnet, where every cohort answers no data.
    ///
    /// Endpoint: `GET /api/urpd`
    pub fn list_urpd_cohorts(&self) -> Result<Vec<UrpdCohort>> {
        self.base.get_json("/api/urpd")
    }

    /// Latest URPD
    ///
    /// How much bitcoin last moved at each price, for one group of coins (a cohort), as of the latest block: the URPD, or UTXO realized price distribution. `date` is the date served. Fields, units, price-grid rounding and weighting as in `GET /api/urpd/{cohort}/{point}`.
    ///
    /// Endpoint: `GET /api/urpd/{cohort}`
    pub fn get_urpd_latest(
        &self,
        cohort: UrpdCohort,
        agg: Option<UrpdAggregation>,
        weight: Option<UrpdWeight>,
    ) -> Result<Urpd> {
        let mut query = Vec::new();
        if let Some(v) = agg {
            query.push(query_pair("agg", v));
        }
        if let Some(v) = weight {
            query.push(query_pair("weight", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/urpd/{}{}", path_segment(cohort), query_str);
        self.base.get_json(&path)
    }

    /// URPD at block height or date
    ///
    /// How much bitcoin last moved at each price, for one group of coins (a cohort), at a block height or at the last block of a UTC day: the URPD, or UTXO realized price distribution. Returns `{ height, hash, date, cohort, weight, aggregation, close, supply, in_profit, in_loss, buckets }`. `buckets` is columns, `{ price, supply, realized_cap, unrealized_pnl }`, one entry per bucket in ascending price: the same block header and columnar layout as `GET /api/utxo-set/{point}`. `in_profit` and `in_loss`, each `{ supply, realized_cap, unrealized_pnl }`, are the coins created at or below `close` and those created above it: `agg` doesn't change these two, `weight` does. `close`, `price`, `realized_cap`, and `unrealized_pnl` are USD; `supply` is BTC. `unrealized_pnl` can be negative. Bucket `realized_cap` and `unrealized_pnl` value each coin at its creation price on the price grid (four significant digits of the price in cents, within 0.05% of the exact price), rounded to the cent per bucket, so the buckets need not sum to the realized cap series. With a `wakefulness` or `mobility` `weight`, `supply` is the weighted supply (whole satoshis) and the bucket values follow it.
    ///
    /// Endpoint: `GET /api/urpd/{cohort}/{point}`
    pub fn get_urpd(
        &self,
        cohort: UrpdCohort,
        point: HeightOrDate,
        agg: Option<UrpdAggregation>,
        weight: Option<UrpdWeight>,
    ) -> Result<Urpd> {
        let mut query = Vec::new();
        if let Some(v) = agg {
            query.push(query_pair("agg", v));
        }
        if let Some(v) = weight {
            query.push(query_pair("weight", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/api/urpd/{}/{}{}",
            path_segment(cohort),
            path_segment(point),
            query_str
        );
        self.base.get_json(&path)
    }

    /// Get the last time a series was like this
    ///
    /// Whether a value is unusual: the last day a series was as high and the last day it was as low, or never, and what the 90 days before were like, with a sentence that says it. For one series or several (comma-separated): `series=price,tx_count`. For the latest day (today so far, where a value is read at a block); for another, `at=2026-12-18`; for a figure of your own, `value=100000`: when was the price last at $100,000? The answer is a list, an item per series in the order asked. A series that can't be answered (no value that day, not served by day, unknown) has an `error` in its item and the others their answers; when none can, the request fails with the first one's error. Days are compared: a series read at a day's last block is compared there; where its days' highs and lows are series too, as the price's are, a figure is looked for in those.
    ///
    /// Endpoint: `GET /api/series/last-time`
    pub fn get_series_last_time(
        &self,
        series: SeriesList,
        at: Option<Date>,
        value: Option<f64>,
    ) -> Result<Vec<LastTimeItem>> {
        let mut query = Vec::new();
        query.push(query_pair("series", series));
        if let Some(v) = at {
            query.push(query_pair("at", v));
        }
        if let Some(v) = value {
            query.push(query_pair("value", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/series/last-time{}", query_str);
        self.base.get_json(&path)
    }

    /// Get a series' highest or lowest rows
    ///
    /// The most ever, and the least: a series' highest rows, or with `order=lowest` its lowest, each with its rank and when it was. The largest fee ever paid is the first of `tx_fee_max` by `height`, with its transaction; the longest wait for a block, of `block_interval` by `height` with `start=2011-01-01`, as block times before 2011 are too rough to rank waits by; the day with the most transactions, of `tx_count` by `day1`. With `at`, also where one row stands among all: `start=2011-01-01&end=977699&at=977698` says that the wait for block 977,698 was the 68th longest from 2011 up to that block. Of equal values the earlier comes first, and they share a rank. By day or longer, a row is what `unit` says. A block with only its coinbase has 0 as its highest and its lowest fee, though nobody paid one. Three kinds of row are left out: rows without a value; without a `start`, the zeros at the beginning, before what is counted existed; and a last period that isn't over, when its value depends on all its blocks. A running total, a series whose `accumulation` is `cumulative`, has no ranking: most only grow, so their highest rows are their latest. Up to 1.5 million rows a call.
    ///
    /// Endpoint: `GET /api/series/{series}/{index}/ranking`
    pub fn get_series_ranking(
        &self,
        series: SeriesName,
        index: Index,
        options: GetSeriesRankingOptions,
    ) -> Result<SeriesRanking> {
        let GetSeriesRankingOptions {
            order,
            limit,
            start,
            end,
            at,
        } = options;
        let mut query = Vec::new();
        if let Some(v) = order {
            query.push(query_pair("order", v));
        }
        if let Some(v) = limit {
            query.push(query_pair("limit", v));
        }
        if let Some(v) = start {
            query.push(query_pair("start", v));
        }
        if let Some(v) = end {
            query.push(query_pair("end", v));
        }
        if let Some(v) = at {
            query.push(query_pair("at", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/api/series/{}/{}/ranking{}",
            path_segment(series),
            index.name(),
            query_str
        );
        self.base.get_json(&path)
    }

    /// Difficulty adjustment
    ///
    /// Progress toward the next mining difficulty adjustment, with its estimated size and date. Every field is computed from the chain alone, so the answer changes only with a new block: elapsed time is measured to the tip block, and `estimatedRetargetDate` is the tip block's time plus `remainingTime`, where mempool.space counts both from its clock. That date is early by the tip's age and, with a block or two left in the epoch, can be before now; add `remainingTime` to your own clock for a date counted from now.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-difficulty-adjustment)*
    ///
    /// Endpoint: `GET /api/v1/difficulty-adjustment`
    pub fn get_difficulty_adjustment(&self) -> Result<DifficultyAdjustment> {
        self.base.get_json("/api/v1/difficulty-adjustment")
    }

    /// Current BTC price
    ///
    /// The current price of one bitcoin in US dollars, derived from the chain itself. It rests on the payments of the last 12 blocks, the newest counting most (the mempool's waiting ones take the oldest block's place), so after a sudden jump it can trail the exchanges by a few percent for 20 minutes or more. `time` is when the mempool was last read (without one, the tip block's time), not the age of those payments. No other currency is served; `USD` is null on a chain without prices, as off mainnet.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-price)*
    ///
    /// Endpoint: `GET /api/v1/prices`
    pub fn get_prices(&self) -> Result<PricePoint> {
        self.base.get_json("/api/v1/prices")
    }

    /// Historical price
    ///
    /// The price of one bitcoin in US dollars every four hours since 16 August 2010, newest first. Each is the last price of a completed four-hour interval, stamped with the interval's end; intervals without a price are left out, the current one too. With a UNIX timestamp, the answer is the one price at or before it, or an empty list before the first. USD only (`currency` accepts `USD`); `exchangeRates` is empty.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-historical-price)*
    ///
    /// Endpoint: `GET /api/v1/historical-price`
    pub fn get_historical_price(
        &self,
        timestamp: Option<Timestamp>,
        currency: Option<Currency>,
    ) -> Result<HistoricalPrice> {
        let mut query = Vec::new();
        if let Some(v) = timestamp {
            query.push(query_pair("timestamp", v));
        }
        if let Some(v) = currency {
            query.push(query_pair("currency", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/v1/historical-price{}", query_str);
        self.base.get_json(&path)
    }

    /// Latest addresses by balance
    ///
    /// How many addresses hold 1 BTC or more, or 0.1, 10, 100 or any power of ten, how much bitcoin that is and what share of the supply, as of the latest block. The layout is that of `GET /api/address/balances/{point}`.
    ///
    /// Endpoint: `GET /api/address/balances`
    pub fn get_address_balances_latest(&self) -> Result<AddressBalances> {
        self.base.get_json("/api/address/balances")
    }

    /// Addresses by balance at block height or date
    ///
    /// How many addresses held 1 BTC or more, or any other power of ten, how much bitcoin that was and what share of the supply, after a block (`840000`) or the last block of a UTC day (`YYYY-MM-DD`). Returns `{ height, hash, date, count, supply, bands }`: `count` funded addresses hold `supply`, and `bands` has a row per band of balances, `{ min, max, within, at_least }`, from the lowest. `within` is the addresses holding `min` up to, not including, `max`; `at_least` those holding `min` or more, so the row whose `min` is 1 answers for 1 BTC or more. Each is `{ count, count_share, supply, supply_share }`, the shares in percent of all funded addresses and of what they hold. That is a little less than the circulating supply (99.99% of it at block 981,000): coins in outputs without an address, and pay-to-anchor ones, are left out. Pay-to-key outputs are counted, each public key as an address. The first row, `min` 0, is the addresses holding only zero-value outputs. Amounts are BTC. An address isn't a person: an exchange keeps many people's coins at one address, and one person can use many. Each band's history is in the series `balance_1_to_10_btc_address_count`, `balance_1_to_10_btc_supply` and so on.
    ///
    /// Endpoint: `GET /api/address/balances/{point}`
    pub fn get_address_balances(&self, point: HeightOrDate) -> Result<AddressBalances> {
        self.base
            .get_json(&format!("/api/address/balances/{}", path_segment(point)))
    }

    /// Funded addresses by type, exposure, last signed year and balance
    ///
    /// How many addresses hold bitcoin and how much they hold, split by address type, by whether their public key is exposed, by the year they last signed and by balance. It covers every address of the types below holding unspent outputs after the latest published block (pay-to-anchor ones are left out); each cell has its address count, the BTC and the unspent outputs these addresses hold. Summed, the cells give the funded address count, the bitcoin and the outputs addresses hold, overall or along any of these. Returns `{ height, hash, date, count, supply, outputs, edges, groups }`. `edges` are the balance bins' edges: bin `i` holds balances from `edges[i]` up to, not including, `edges[i + 1]`; bin 0 is a zero balance (only zero-value outputs held), the others cover 1 satoshi to the 21M BTC cap, 16 a decade: edges at 10^(k/16) satoshis rounded, each listed once, so every power of ten is one and the lowest bins are a satoshi or two wide. `groups` has one entry per type, exposure and year holding any address, `{ type, exposed, last_signed_year, count, supply, outputs, bins }`, its `bins` columns `{ bin, count, supply, outputs }` from the lowest balances. Types are p2pk (33- and 65-byte keys together), p2pkh, p2sh, p2wpkh, p2wsh and p2tr. An address is exposed once the chain shows its public key: a pay-to-key or Taproot address from its funding, any other once it spent. Counted per address, not per key: an address whose key was made public by another address counts as hidden until it shows the key itself. That left at least 2,832 BTC out of the whole exposed supply (0.04%) at block 979,786, in a search that didn't cover P2WSH addresses. The last-signed year is the UTC calendar year of the address's last spend, or of its first funding if it never spent: funding it more keeps the year, and an address emptied and funded again counts from that funding. Amounts are BTC.
    ///
    /// Endpoint: `GET /api/address/breakdown`
    pub fn get_address_breakdown(&self) -> Result<AddressBreakdown> {
        self.base.get_json("/api/address/breakdown")
    }

    /// Exposed addresses by balance
    ///
    /// How many addresses with a public key visible on the chain hold bitcoin, and how much, by balance. These are the pay-to-key and Taproot addresses, and any address once it spent, that hold more than zero after the latest published block. Returns `{ height, hash, date, count, supply, bins }` where `bins` is columns, `{ min, max, count, supply }`, one entry per balance bin holding any, from the lowest balances: each bin holds balances from `min` up to, not including, `max`, 1/64 of a decade (3.7%) wide, its edges 10^(i/64) satoshis rounded, from 1 satoshi to the 21M BTC cap. Amounts are BTC. Counted per address, not per key: an address whose key was made public by another address counts as hidden until it shows the key itself. That left at least 2,832 BTC out of the whole exposed supply (0.04%) at block 979,786, in a search that didn't cover P2WSH addresses.
    ///
    /// Endpoint: `GET /api/address/exposed-balances`
    pub fn get_exposed_balances(&self) -> Result<ExposedBalances> {
        self.base.get_json("/api/address/exposed-balances")
    }

    /// Address hash-prefix matches
    ///
    /// The addresses whose hash starts with the given characters, so a wallet can look up its own without revealing them. The hash is RapidHash v3 over the raw address payload bytes, the prefix its first 1 to 16 hex characters, among addresses of one type: no raw address or xpub is sent. At most 100 are listed, and `truncated` says whether more match. Each match's balance is at `GET /api/address/{address}`.
    ///
    /// Endpoint: `GET /api/address/hash-prefix/{address_type}/{prefix}`
    pub fn get_address_hash_prefix_matches(
        &self,
        address_type: AddressOutputType,
        prefix: &str,
    ) -> Result<AddressHashPrefixMatches> {
        self.base.get_json(&format!(
            "/api/address/hash-prefix/{}/{}",
            path_segment(address_type),
            path_segment(prefix)
        ))
    }

    /// Address information
    ///
    /// An address's balance and transaction counts, confirmed and pending. Supports P2PKH, P2SH, P2WPKH, P2WSH, P2TR and P2A addresses, and P2PK public keys in hex (33 or 65 bytes). An output paid straight to a public key, as most block rewards of 2009 were, is listed under that key and not under the address made from it: the first block's 50 BTC are under its miner's key, not under `1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa`. Whether the address's public key is on show: `GET /api/address/{address}/exposed`.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address)*
    ///
    /// Endpoint: `GET /api/address/{address}`
    pub fn get_address(&self, address: Address) -> Result<AddressStats> {
        self.base
            .get_json(&format!("/api/address/{}", path_segment(address)))
    }

    /// Address exposure
    ///
    /// Whether an address's public key has been shown, on the chain or in the mempool, and why. The answer is `{"exposed": true, "by": "type", "unchecked": []}`, or `{"exposed": false, "by": null, "unchecked": ["addresses", ...]}`. `by` is the first reason that applies, in this order: `type`, the address holds the key (`p2pk33`, `p2pk65` and `p2tr`); `spent`, a confirmed transaction spent from it (`p2pkh`, `p2sh`, `p2wpkh` and `p2wsh` show their key, or script, when they spend); `pending`, a transaction in the mempool spends from it; `sibling`, another address of the same key or script shows it. Siblings are every address that can be worked out from this one. For `p2pkh` and `p2wpkh`, which share their 20 bytes: each other, the `p2sh` address around the `p2wpkh` one (a "nested SegWit" address, starting with 3), the `p2sh` and `p2wsh` addresses of the `p2pkh` script, and a confirmed `p2pk33` or `p2pk65` output of the key, compressed or uncompressed. For `p2wsh`: the two `p2sh` addresses of its script. A `p2sh` address gives no other. A sibling's spend counts confirmed or pending.
    ///
    /// `exposed: false` is never a promise that the key is secret: it says Bitview found it in none of the places it looks. `unchecked` names the places it doesn't look, where the key may be on show all the same: `addresses`, spends from an address of the key that can't be worked out from this one (its other encoding's or, for `p2sh` and `p2wsh`, any other address of the key); `outputs`, bare multisig outputs listing the key and, for `p2sh` and `p2wsh`, pay-to-key ones; `scripts`, a multisig, Lightning or other script holding the key, shown by another address's spend; `taproot`, a Taproot address or spend using the key; `mempool`, transactions replaced or dropped before they confirmed, and keys in the outputs and scripts of waiting ones; `offchain`, an extended public key given to an app, a signed message, another chain, Lightning announcements. The list is empty when `exposed` is `true`, and for a `p2a` address, which has no key. An address that isn't valid answers as it does for `GET /api/address/{address}`.
    ///
    /// Endpoint: `GET /api/address/{address}/exposed`
    pub fn get_address_exposed(&self, address: Address) -> Result<AddressExposed> {
        self.base
            .get_json(&format!("/api/address/{}/exposed", path_segment(address)))
    }

    /// Address history
    ///
    /// Every payment to and from an address, newest first, a row each: when, by which transaction, how much its balance changed, the balance after it, and what that change was worth in dollars by Bitview's own estimate of the price. For a year: `?start=2025-01-01&end=2026-01-01`; for a spreadsheet: `format=csv`, the columns and rows alone. `opening_sat` plus every `change_sat` is `closing_sat`. An answer holds at most 100 rows in blocks; more are read page by page with `limit=100`, then `after_txid`, the last row's `txid`, while `more` is `true`. When was an address first paid? The first row of `order=oldest&limit=1`: the oldest come first, and `after_txid` goes on to the newer ones. Newest first, the balance after a row is the balance after the row above it, less the change of that row above: further than about 200 payments from both ends of a long history, `balance_sat`, `opening_sat` and `closing_sat` are `null`, which is not zero, and whoever reads from the newest page goes on from the last balance they had by that sum; oldest first, by adding each row's own change. Payments not in a block yet come first, all on the first page, without a time, a height or dollars, and `unfinished` says how many; oldest first they come last, on the page whose `more` is `false`, and only that one counts those left out; while what one of them spends is still being looked up, its change and the balances from it on are `null`. Asking with an `end` leaves them out, and more than 100 of them are left out too: `waiting_left_out` says how many, and beside a CSV the header `Bitview-Waiting-Left-Out`. Dates pick blocks as they do in a series, so a block's own time can lie a little outside them. An address never used answers no rows and a balance of 0. Blockchain data only: which payments belong to one person, or what tax is due, it can't say.
    ///
    /// Endpoint: `GET /api/address/{address}/history`
    pub fn get_address_history(
        &self,
        address: Address,
        options: GetAddressHistoryOptions,
    ) -> Result<FormatResponse<AddressHistory>> {
        let GetAddressHistoryOptions {
            start,
            end,
            order,
            after_txid,
            limit,
            format,
        } = options;
        let mut query = Vec::new();
        if let Some(v) = start {
            query.push(query_pair("start", v));
        }
        if let Some(v) = end {
            query.push(query_pair("end", v));
        }
        if let Some(v) = order {
            query.push(query_pair("order", v));
        }
        if let Some(v) = after_txid {
            query.push(query_pair("after_txid", v));
        }
        if let Some(v) = limit {
            query.push(query_pair("limit", v));
        }
        if let Some(v) = format {
            query.push(query_pair("format", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/api/address/{}/history{}",
            path_segment(address),
            query_str
        );
        if format == Some(Format::CSV) {
            self.base.get_text(&path).map(FormatResponse::Csv)
        } else {
            self.base.get_json(&path).map(FormatResponse::Json)
        }
    }

    /// Address transactions
    ///
    /// An address's transactions, newest first: those waiting in the mempool, then the confirmed ones. Up to `max_txs` are answered (50 by default and at most). To continue, pass the last returned txid as `after_txid`, or request `GET /api/address/{address}/txs/chain/{after_txid}` for confirmed history. It gives no dollars: `GET /api/address/{address}/history` says what each payment was worth, and `GET /api/series/price_close/day1?start=2025-03-15&limit=1` a day's closing price. Two lists are far smaller, about 140 bytes a transaction, because they leave out inputs, outputs and fees. `GET /api/address/{address}/txs/brief` gives only the latest 50, those waiting in the mempool included: each one's ID, `value` (the satoshis the address received less those it spent), any look-alike addresses and, once it is in a block, the block's height and time. `GET /api/address/{address}/txs/summary` gives the whole confirmed history, up to 5,000 a page, without those waiting: each one's ID, `value`, block height and time, and place in the block.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions)*
    ///
    /// Endpoint: `GET /api/address/{address}/txs`
    pub fn get_address_txs(
        &self,
        address: Address,
        after_txid: Option<Txid>,
        max_txs: Option<usize>,
    ) -> Result<Vec<Transaction>> {
        let mut query = Vec::new();
        if let Some(v) = after_txid {
            query.push(query_pair("after_txid", v));
        }
        if let Some(v) = max_txs {
            query.push(query_pair("max_txs", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/address/{}/txs{}", path_segment(address), query_str);
        self.base.get_json(&path)
    }

    /// Address confirmed transactions
    ///
    /// An address's newest confirmed transactions, up to `max_txs` (25 by default and at most). For the next page, request `GET /api/address/{address}/txs/chain/{after_txid}` with the last returned txid. Two lists are far smaller, about 140 bytes a transaction, because they leave out inputs, outputs and fees. `GET /api/address/{address}/txs/brief` gives only the latest 50, those waiting in the mempool included: each one's ID, `value` (the satoshis the address received less those it spent), any look-alike addresses and, once it is in a block, the block's height and time. `GET /api/address/{address}/txs/summary` gives the whole confirmed history, up to 5,000 a page, without those waiting: each one's ID, `value`, block height and time, and place in the block.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-chain)*
    ///
    /// Endpoint: `GET /api/address/{address}/txs/chain`
    pub fn get_address_confirmed_txs(
        &self,
        address: Address,
        max_txs: Option<usize>,
    ) -> Result<Vec<Transaction>> {
        let mut query = Vec::new();
        if let Some(v) = max_txs {
            query.push(query_pair("max_txs", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/api/address/{}/txs/chain{}",
            path_segment(address),
            query_str
        );
        self.base.get_json(&path)
    }

    /// Address confirmed transactions (paginated)
    ///
    /// An address's confirmed transactions older than `after_txid`, newest first: the next page of `GET /api/address/{address}/txs/chain`. Up to `max_txs` are answered (25 by default and at most); a txid outside the address's history answers `[]`. Esplora and mempool.space page the same way. Two lists are far smaller, about 140 bytes a transaction, because they leave out inputs, outputs and fees. `GET /api/address/{address}/txs/brief` gives only the latest 50, those waiting in the mempool included: each one's ID, `value` (the satoshis the address received less those it spent), any look-alike addresses and, once it is in a block, the block's height and time. `GET /api/address/{address}/txs/summary` gives the whole confirmed history, up to 5,000 a page, without those waiting: each one's ID, `value`, block height and time, and place in the block.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-chain)*
    ///
    /// Endpoint: `GET /api/address/{address}/txs/chain/{after_txid}`
    pub fn get_address_confirmed_txs_after(
        &self,
        address: Address,
        after_txid: Txid,
        max_txs: Option<usize>,
    ) -> Result<Vec<Transaction>> {
        let mut query = Vec::new();
        if let Some(v) = max_txs {
            query.push(query_pair("max_txs", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/api/address/{}/txs/chain/{}{}",
            path_segment(address),
            path_segment(after_txid),
            query_str
        );
        self.base.get_json(&path)
    }

    /// Address transaction summary
    ///
    /// What each of an address's confirmed transactions did to its balance, newest first: the transaction's ID, its block's height and time, its place in the block, and `value`, the satoshis the address received less those it spent. Up to `max_txs` are answered (5,000 by default and at most). For the next page, request `GET /api/address/{address}/txs/summary/{last_seen_txid}` with the last returned txid. It gives no dollars: `GET /api/address/{address}/history` says what each payment was worth, and `GET /api/series/price_close/day1?start=2025-03-15&limit=1` a day's closing price.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-summary)*
    ///
    /// Endpoint: `GET /api/address/{address}/txs/summary`
    pub fn get_address_txs_summary(
        &self,
        address: Address,
        max_txs: Option<&str>,
    ) -> Result<Vec<AddressTxSummary>> {
        let mut query = Vec::new();
        if let Some(v) = max_txs {
            query.push(query_pair("max_txs", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/api/address/{}/txs/summary{}",
            path_segment(address),
            query_str
        );
        self.base.get_json(&path)
    }

    /// Address transaction summary (paginated)
    ///
    /// What each of an address's confirmed transactions older than `last_seen_txid` did to its balance: the next page of `GET /api/address/{address}/txs/summary`. Up to `max_txs` are answered (5,000 by default and at most). A txid outside the address's history, or one waiting in the mempool, answers `[]`; one the server doesn't know answers 422.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-summary)*
    ///
    /// Endpoint: `GET /api/address/{address}/txs/summary/{last_seen_txid}`
    pub fn get_address_txs_summary_after(
        &self,
        address: Address,
        last_seen_txid: &str,
        max_txs: Option<&str>,
    ) -> Result<Vec<AddressTxSummary>> {
        let mut query = Vec::new();
        if let Some(v) = max_txs {
            query.push(query_pair("max_txs", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/api/address/{}/txs/summary/{}{}",
            path_segment(address),
            path_segment(last_seen_txid),
            query_str
        );
        self.base.get_json(&path)
    }

    /// Address transactions in brief
    ///
    /// An address's latest 50 transactions, usually in a few KB: those `GET /api/address/{address}/txs` answers whole, the ones waiting in the mempool first, then the confirmed ones, newest first. Each has its ID, its block's height and time, and `value`: the satoshis the address received less those it spent. A waiting one has no height or time, and no `value` while what it spends is still being looked up. `paid_itself` is `true` where the address only paid itself: all the transaction spends and pays is its own, so the fee is `-value`. For the whole confirmed history: `GET /api/address/{address}/txs/summary`.
    ///
    /// `look_alikes` helps against address poisoning: a small payment sent so that an address made to resemble a familiar one is copied by mistake. It lists the addresses in the transaction that look like the one asked for, or like an address in another of these transactions, and is mostly `[]`. Of two such others each is listed as like the other: which one is genuine can't be told from here, and a likeness can be chance. Two addresses look alike when their last 4 characters agree and so do the first ones, past what every address of their type begins with (`1`, `3`, `bc1q`, `bc1p`): 2 of them against the address asked for, 3 between two others. Upper and lower case count as the same. One further back in the history isn't looked for, nor are two others compared that first appear in the same transaction: whoever made it chose both.
    ///
    /// Endpoint: `GET /api/address/{address}/txs/brief`
    pub fn get_address_txs_brief(&self, address: Address) -> Result<Vec<AddressTxBrief>> {
        self.base
            .get_json(&format!("/api/address/{}/txs/brief", path_segment(address)))
    }

    /// Address mempool transactions
    ///
    /// An address's transactions still waiting in the mempool, newest first, up to `max_txs` (50 by default and at most).
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-mempool)*
    ///
    /// Endpoint: `GET /api/address/{address}/txs/mempool`
    pub fn get_address_mempool_txs(
        &self,
        address: Address,
        max_txs: Option<usize>,
    ) -> Result<Vec<Transaction>> {
        let mut query = Vec::new();
        if let Some(v) = max_txs {
            query.push(query_pair("max_txs", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/api/address/{}/txs/mempool{}",
            path_segment(address),
            query_str
        );
        self.base.get_json(&path)
    }

    /// Address UTXOs
    ///
    /// The outputs an address can still spend (UTXOs, unspent transaction outputs), unconfirmed ones included. Outputs that mempool transactions spend are left out. An address with more of them than `address_unspent_outputs` of `x-limits` (in `/openapi.json`; 500 by default) answers 400.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-utxo)*
    ///
    /// Endpoint: `GET /api/address/{address}/utxo`
    pub fn get_address_utxos(&self, address: Address) -> Result<Vec<Utxo>> {
        self.base
            .get_json(&format!("/api/address/{}/utxo", path_segment(address)))
    }

    /// Validate address
    ///
    /// Whether a string is a valid Bitcoin address and, if so, its type and scriptPubKey. An invalid address answers `isvalid: false` with an error message; a string that isn't 2 to 130 letters and digits answers 400.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-validate)*
    ///
    /// Endpoint: `GET /api/v1/validate-address/{address}`
    pub fn validate_address(&self, address: &str) -> Result<AddressValidation> {
        self.base.get_json(&format!(
            "/api/v1/validate-address/{}",
            path_segment(address)
        ))
    }

    /// Block information
    ///
    /// Details of a block by hash: height, time, transaction count, size, weight, and difficulty.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block)*
    ///
    /// Endpoint: `GET /api/block/{hash}`
    pub fn get_block(&self, hash: BlockHash) -> Result<BlockInfo> {
        self.base
            .get_json(&format!("/api/block/{}", path_segment(hash)))
    }

    /// Block with extras
    ///
    /// A block's details with its fees, its reward and the mining pool that found it. It answers every field of `GET /api/block/{hash}`, plus `extras` and `stale`. `extras` holds the fees (total, median, percentiles), the reward, the pool, the coinbase, the input and output totals, the UTXO set's size, the bitcoin price in USD, the stale blocks at its height (`orphans`), and how the block matched the one this server expected from the mempool (`matchRate`, `expectedFees`; null without an audit). `stale` is always false: a block outside the best chain is not found.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-v1)*
    ///
    /// Endpoint: `GET /api/v1/block/{hash}`
    pub fn get_block_v1(&self, hash: BlockHash) -> Result<BlockInfoV1> {
        self.base
            .get_json(&format!("/api/v1/block/{}", path_segment(hash)))
    }

    /// Block summary
    ///
    /// Every transaction of a block, in block order, as mempool.space summarises them.
    ///
    /// `vsize` is the weight / 4, unrounded, and `value` the sum of the outputs. `rate` is the effective feerate, unrounded: the fee over the virtual size Bitcoin Core's policy uses (larger for a transaction with many signature operations), as `GET /api/v1/cpfp/{txid}` measures it, or that of its chunk, the group of related transactions it was worth mining with. mempool.space's rates can differ: in many blocks it divides by the weight / 4 rounded up, which makes most of them slightly lower, and it groups transactions by a quicker approximation.
    ///
    /// `flags` takes mempool.space's bits. Some follow Bitview's own definition:
    /// - `nonstandard`: Bitcoin Core's default policy at the block's height, as far as one transaction shows.
    /// - `p2pk`: only when the key's first byte fits its length; mempool.space goes by the script's shape.
    /// - `cpfp_parent`, `cpfp_child`: only where a transaction paid less, or more, than its share of its group's fee, by weight, by at least one satoshi and the price of one vbyte at the group's rate; mempool.space marks any relative in the block.
    /// - `op_return`: only when nothing but data follows `OP_RETURN`.
    /// - `inscription`: Ordinals envelopes only, not other protocols'.
    /// - `fake_scripthash`: data that fills its scripts exactly counts only over two outputs or more, the last of at most 10,000 sats.
    /// - `coinjoin`: no address may repeat, even among the inputs alone, and a bare public key counts as an address; mempool.space allows both. There is no `OP_RETURN` output and no inscription, and neither the inputs nor the outputs are five times as many as the other, or more. An amount found on both sides counts once, where mempool.space counts it on each.
    /// - `batch_payout`: never the coinbase.
    /// - `sighash_*`: from signatures read as a node reads them, where mempool.space goes by their sizes.
    /// - `replacement`: never set, as the chain doesn't tell.
    ///
    /// Endpoint: `GET /api/v1/block/{hash}/summary`
    pub fn get_block_summary(&self, hash: BlockHash) -> Result<Vec<BlockTxSummary>> {
        self.base
            .get_json(&format!("/api/v1/block/{}/summary", path_segment(hash)))
    }

    /// Block summary of one transaction
    ///
    /// One transaction of a block, as `GET /api/v1/block/{hash}/summary` shows it. 404 when the block doesn't hold it.
    ///
    /// Endpoint: `GET /api/v1/block/{hash}/tx/{txid}/summary`
    pub fn get_block_tx_summary(&self, hash: BlockHash, txid: Txid) -> Result<BlockTxSummary> {
        self.base.get_json(&format!(
            "/api/v1/block/{}/tx/{}/summary",
            path_segment(hash),
            path_segment(txid)
        ))
    }

    /// What a block's transactions sent
    ///
    /// Every transaction of a block but the coinbase in one answer, a list for each fact about them: how much it sent, who got it (others, only itself, or nobody), its fee, its size, how many outputs it spent, whether it has an `OP_RETURN` output (one that only holds data), and which of them have the same address on their first input. No address is named.
    ///
    /// What is sent is an upper limit, as in `GET /api/txs/day/{date}`: all that didn't go back to an address the transaction spent from, `OP_RETURN` outputs left out. Change to a new address counts too, as the chain doesn't tell it from a payment.
    ///
    /// Endpoint: `GET /api/block/{hash}/sent`
    pub fn get_block_sent(&self, hash: BlockHash) -> Result<BlockSent> {
        self.base
            .get_json(&format!("/api/block/{}/sent", path_segment(hash)))
    }

    /// A block's notes by kind
    ///
    /// How many of a block's transactions carry a note, what an `OP_RETURN` output holds (an output that only carries data), and how many of each kind: minting a token (Runes, a way of putting tokens on Bitcoin), other Runes notes, words, other text, and the rest. Counts only: what a note says isn't given, nor which transaction carries it. The coinbase is left out.
    ///
    /// Each kind is told by a rule on the bytes, not by a guess of what they are for: an order to an exchange, or a note of another token protocol, is among the words, the text or the rest. The formats of single protocols are counted by block in the `op_return_*` series.
    ///
    /// Endpoint: `GET /api/block/{hash}/notes`
    pub fn get_block_notes(&self, hash: BlockHash) -> Result<BlockNotes> {
        self.base
            .get_json(&format!("/api/block/{}/notes", path_segment(hash)))
    }

    /// Block header
    ///
    /// The block's 80-byte header, in hex.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-header)*
    ///
    /// Endpoint: `GET /api/block/{hash}/header`
    pub fn get_block_header(&self, hash: BlockHash) -> Result<Hex> {
        self.base
            .get_text(&format!("/api/block/{}/header", path_segment(hash)))
            .and_then(parse_text)
    }

    /// Block hash by height
    ///
    /// The hash of the block at a height, as plain text.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-height)*
    ///
    /// Endpoint: `GET /api/block-height/{height}`
    pub fn get_block_hash_by_height(&self, height: Height) -> Result<BlockHash> {
        self.base
            .get_text(&format!("/api/block-height/{}", path_segment(height)))
            .and_then(parse_text)
    }

    /// Block by timestamp
    ///
    /// The block whose timestamp is the closest at or before the given UNIX time. Of several with that timestamp, the lowest. For a time to come, that is the latest block.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-timestamp)*
    ///
    /// Endpoint: `GET /api/v1/mining/blocks/timestamp/{timestamp}`
    pub fn get_block_by_timestamp(&self, timestamp: Timestamp) -> Result<BlockTimestamp> {
        self.base.get_json(&format!(
            "/api/v1/mining/blocks/timestamp/{}",
            path_segment(timestamp)
        ))
    }

    /// Raw block
    ///
    /// The whole block, in its raw binary form.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-raw)*
    ///
    /// Endpoint: `GET /api/block/{hash}/raw`
    pub fn get_block_raw(&self, hash: BlockHash) -> Result<Vec<u8>> {
        self.base
            .get_bytes(&format!("/api/block/{}/raw", path_segment(hash)))
    }

    /// Block status
    ///
    /// Whether the block is in the best chain and, if so, its height and the hash of the next block. A block outside the best chain (orphaned or unknown) reports `in_best_chain: false`.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-status)*
    ///
    /// Endpoint: `GET /api/block/{hash}/status`
    pub fn get_block_status(&self, hash: BlockHash) -> Result<BlockStatus> {
        self.base
            .get_json(&format!("/api/block/{}/status", path_segment(hash)))
    }

    /// Block tip height
    ///
    /// Height of the latest block.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-tip-height)*
    ///
    /// Endpoint: `GET /api/blocks/tip/height`
    pub fn get_block_tip_height(&self) -> Result<Height> {
        self.base.get_json("/api/blocks/tip/height")
    }

    /// Block tip hash
    ///
    /// Hash of the latest block.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-tip-hash)*
    ///
    /// Endpoint: `GET /api/blocks/tip/hash`
    pub fn get_block_tip_hash(&self) -> Result<BlockHash> {
        self.base
            .get_text("/api/blocks/tip/hash")
            .and_then(parse_text)
    }

    /// Transaction ID at index
    ///
    /// The ID of the transaction at a position in the block (0 is the first), as plain text.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transaction-id)*
    ///
    /// Endpoint: `GET /api/block/{hash}/txid/{index}`
    pub fn get_block_txid(&self, hash: BlockHash, index: BlockTxIndex) -> Result<Txid> {
        self.base
            .get_text(&format!(
                "/api/block/{}/txid/{}",
                path_segment(hash),
                path_segment(index)
            ))
            .and_then(parse_text)
    }

    /// Block transaction IDs
    ///
    /// The IDs of the block's transactions, in block order.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transaction-ids)*
    ///
    /// Endpoint: `GET /api/block/{hash}/txids`
    pub fn get_block_txids(&self, hash: BlockHash) -> Result<Vec<Txid>> {
        self.base
            .get_json(&format!("/api/block/{}/txids", path_segment(hash)))
    }

    /// Block transactions
    ///
    /// The block's first transactions, up to 25. The next ones are at `GET /api/block/{hash}/txs/{start_index}`.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transactions)*
    ///
    /// Endpoint: `GET /api/block/{hash}/txs`
    pub fn get_block_txs(&self, hash: BlockHash) -> Result<Vec<Transaction>> {
        self.base
            .get_json(&format!("/api/block/{}/txs", path_segment(hash)))
    }

    /// Block transactions (paginated)
    ///
    /// Up to 25 of the block's transactions, from position `start_index` on, a multiple of 25.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transactions)*
    ///
    /// Endpoint: `GET /api/block/{hash}/txs/{start_index}`
    pub fn get_block_txs_from_index(
        &self,
        hash: BlockHash,
        start_index: BlockTxIndex,
    ) -> Result<Vec<Transaction>> {
        self.base.get_json(&format!(
            "/api/block/{}/txs/{}",
            path_segment(hash),
            path_segment(start_index)
        ))
    }

    /// Recent blocks
    ///
    /// The last 10 blocks.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks)*
    ///
    /// Endpoint: `GET /api/blocks`
    pub fn get_blocks(&self) -> Result<Vec<BlockInfo>> {
        self.base.get_json("/api/blocks")
    }

    /// Blocks from height
    ///
    /// Up to 10 blocks, from the given height down. For example, height=100 returns blocks 100, 99, 98, ..., 91. Height=0 returns only block 0. A height past the tip is not found.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks)*
    ///
    /// Endpoint: `GET /api/blocks/{height}`
    pub fn get_blocks_from_height(&self, height: Height) -> Result<Vec<BlockInfo>> {
        self.base
            .get_json(&format!("/api/blocks/{}", path_segment(height)))
    }

    /// Recent blocks with extras
    ///
    /// The last 15 blocks, each with its fees, its reward and the mining pool that found it. Each row is as `GET /api/v1/block/{hash}` answers it.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks-v1)*
    ///
    /// Endpoint: `GET /api/v1/blocks`
    pub fn get_blocks_v1(&self) -> Result<Vec<BlockInfoV1>> {
        self.base.get_json("/api/v1/blocks")
    }

    /// Blocks from height with extras
    ///
    /// Up to 15 blocks, from the given height down, each with its fees, its reward and the mining pool that found it. Each row is as `GET /api/v1/block/{hash}` answers it. They are the published blocks among the 15 heights ending at the given one, so fewer (or none) past the tip.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks-v1)*
    ///
    /// Endpoint: `GET /api/v1/blocks/{height}`
    pub fn get_blocks_v1_from_height(&self, height: Height) -> Result<Vec<BlockInfoV1>> {
        self.base
            .get_json(&format!("/api/v1/blocks/{}", path_segment(height)))
    }

    /// Chain tips
    ///
    /// The last block of every chain the server's node knows: the best chain and each fork off it. They are listed as the node lists them (bitcoind's `getchaintips`, read at each new block). Only what this node saw: a resynced one knows few forks. 503 until the node's first answer is read.
    ///
    /// Endpoint: `GET /api/v1/chain-tips`
    pub fn get_chain_tips(&self) -> Result<Vec<ChainTip>> {
        self.base.get_json("/api/v1/chain-tips")
    }

    /// Stale tips
    ///
    /// The latest stale blocks, mined but left out of the best chain, highest first: the last block of each of the 25 highest forks. This is no record of all there have been: a node only learns of a fork while it runs, so there are none here from before this server's node was set up, and earlier ones have been longer. They are the forks the server's node holds as valid (`valid-fork` or `valid-headers` in `getchaintips`); every fork at the last height listed comes along, so a page ends between heights. Each fork's other blocks are listed in `extras.orphans` of the block rows at their heights. mempool.space's `stale`, `canonical`, `resolvedBy` and `txOverlap` are left out: the stale block's own details aren't indexed, and the canonical blocks at the tip's height and the next are rows of `/api/v1/blocks/{height}`. 503 until the node's first answer is read.
    ///
    /// Endpoint: `GET /api/v1/stale-tips`
    pub fn get_stale_tips(&self) -> Result<Vec<ChainTip>> {
        self.base.get_json("/api/v1/stale-tips")
    }

    /// Stale tips below a height
    ///
    /// Stale blocks below a height, highest first: the next page of `GET /api/v1/stale-tips`. It lists the last blocks of 25 forks and of every other at the last height listed; empty past the last, about where this server's node was set up, not where forks began.
    ///
    /// Endpoint: `GET /api/v1/stale-tips/{height}`
    pub fn get_stale_tips_below(&self, height: Height) -> Result<Vec<ChainTip>> {
        self.base
            .get_json(&format!("/api/v1/stale-tips/{}", path_segment(height)))
    }

    /// Blocks likely mined by Satoshi
    ///
    /// The blocks `is_patoshi` marks, about 21,000 from 2009 and 2010, by UTC day, with which of their coins have moved, when, and how much never has. It is an estimate: they share one early miner's pattern (Sergio Lerner's 'Patoshi'), often taken to be Satoshi Nakamoto's; the chain shows a way of mining, not who mined. The series `is_patoshi` says how it is read and how far to trust it.
    ///
    /// Amounts are in sats. Each block mined `value`, except those in `other_values`; block 0 is there at 0, as its 50 BTC can never be spent. The blocks' amounts less those in `moved` add up to `unmoved`, which is `patoshi_supply` at the latest block.
    ///
    /// Beside them, `unmarked_blocks` counts the other blocks up to the last marked one, and `unmarked_unmoved_blocks` those of them whose coins have never moved. Nearly all of the first are other miners'. Of the second, about 1,100 are likely the pattern's own, which the method leaves out (their nonces say how many, not which), so other miners' are nearer 3,800.
    ///
    /// The answer changes only when coins of the chain's first 70,000 blocks move: some months never, some days many times. A client that has it gets 304 until then. The `Bitview-Height` header, sent with the 304 too, is the latest block it was checked against. About 136 KB. 404 off mainnet, and until the chain holds block 70,000.
    ///
    /// Endpoint: `GET /api/blocks/patoshi`
    pub fn get_patoshi_blocks(&self) -> Result<PatoshiBlocks> {
        self.base.get_json("/api/blocks/patoshi")
    }

    /// Block audits as a text file
    ///
    /// How 100 blocks compared with the ones this server expected from the mempool (their audits), from `start`, a multiple of 100. Each block is one line of tab-separated text, with its `observer`: this server's `--publicurl`, or `local` without one. A transaction the block left out is named by the later block that mined it (`+2:7,12-15` is positions 7 and 12 to 15 of the block two heights up), or by its txid when none of the next 36 blocks did. So a block's line appears about seven hours after it, and never changes. Only the audits this server recorded itself are here. Another server takes the file, as it is, in its `<bitviewdir>/mempool/audit-imports/` folder, for the blocks it has no audit of.
    ///
    /// Endpoint: `GET /api/server/audits/{start}`
    pub fn get_block_audit_file(&self, start: Height) -> Result<String> {
        self.base
            .get_text(&format!("/api/server/audits/{}", path_segment(start)))
    }

    /// Audited heights
    ///
    /// Which blocks this server compared with the ones it expected from the mempool (their audits), as runs of heights, both ends included. The runs are `[first, last]` in ascending order, such as `[[976752, 978502], [978716, 979120]]`. They count the audits taken from other servers' files too; `GET /api/server/audits/{start}` gives only this server's own.
    ///
    /// Endpoint: `GET /api/server/audits`
    pub fn get_audited_heights(&self) -> Result<Vec<(Height, Height)>> {
        self.base.get_json("/api/server/audits")
    }

    /// Block health of a block
    ///
    /// How closely a block matched the one a server expected from its mempool (the transactions waiting to be mined), with the fees and weight expected. `matchRate` is the percent of the expected block's counted transactions the block included, as mempool.space computes block health (extra transactions don't lower it; ones too fresh, conflicting, under 1 sat/vB or displaced by better-paying extras aren't counted). With it come the expected fees and weight, the block's height and time, and `observer`, the server that expected it: this one, or another whose audits it took. A block with no audit answers 404.
    ///
    /// Endpoint: `GET /api/v1/block/{hash}/audit-summary`
    pub fn get_block_audit_summary(&self, hash: BlockHash) -> Result<AuditSummary> {
        self.base.get_json(&format!(
            "/api/v1/block/{}/audit-summary",
            path_segment(hash)
        ))
    }

    /// Transactions a block left out of or added to its expected template
    ///
    /// Which transactions a block left out of, or added to, the one a server expected from its mempool, with how closely the two matched (`matchRate`). The lists are `missingTxs` (expected at 1 sat/vB or more, not mined, and not displaced by better-paying extras), `freshTxs` (expected, their package first seen within 3 minutes of the block, so not counted), `fullrbfTxs` (expected ones the block double-spent, with their descendants, and the mined ones that did it), `addedTxs` (mined, known but not expected) and `unseenTxs` (mined, not in the mempool before); `prioritizedTxs`, `sigopTxs` and `acceleratedTxs` are always empty here. `observer` is the server that expected it: this one, or another whose audits it took. A block with no audit answers 204 with no body, as mempool.space does, which the MCP tool reads as `null`.
    ///
    /// A 204 (no content) fails; the same name ending in "or none" reads it as null.
    ///
    /// Endpoint: `GET /api/v1/mining/blocks/audit/{hash}`
    pub fn get_block_audit(&self, hash: BlockHash) -> Result<AuditDetail> {
        self.base.get_json(&format!(
            "/api/v1/mining/blocks/audit/{}",
            path_segment(hash)
        ))
    }

    /// Transactions a block left out of or added to its expected template
    ///
    /// Which transactions a block left out of, or added to, the one a server expected from its mempool, with how closely the two matched (`matchRate`). The lists are `missingTxs` (expected at 1 sat/vB or more, not mined, and not displaced by better-paying extras), `freshTxs` (expected, their package first seen within 3 minutes of the block, so not counted), `fullrbfTxs` (expected ones the block double-spent, with their descendants, and the mined ones that did it), `addedTxs` (mined, known but not expected) and `unseenTxs` (mined, not in the mempool before); `prioritizedTxs`, `sigopTxs` and `acceleratedTxs` are always empty here. `observer` is the server that expected it: this one, or another whose audits it took. A block with no audit answers 204 with no body, as mempool.space does, which the MCP tool reads as `null`.
    ///
    /// A 204 (no content) reads as null.
    ///
    /// Endpoint: `GET /api/v1/mining/blocks/audit/{hash}`
    pub fn get_block_audit_or_none(&self, hash: BlockHash) -> Result<Option<AuditDetail>> {
        self.base.get_json_or_none(&format!(
            "/api/v1/mining/blocks/audit/{}",
            path_segment(hash)
        ))
    }

    /// Block health score of a block
    ///
    /// The same block health as `GET /api/v1/block/{hash}/audit-summary`, in the shape mempool.space gives a block's score. It says how closely the block matched the one this server expected from the mempool, with the expected fees and weight. `matchRate` is in percent. A block with no audit returns the JSON string "null".
    ///
    /// Endpoint: `GET /api/v1/mining/blocks/audit/score/{hash}`
    pub fn get_block_audit_score(&self, hash: BlockHash) -> Result<AuditScoreResponse> {
        self.base.get_json(&format!(
            "/api/v1/mining/blocks/audit/score/{}",
            path_segment(hash)
        ))
    }

    /// Block health of the latest 16 blocks
    ///
    /// How closely each of the latest 16 blocks matched the one this server expected from the mempool, in percent. `matchRate` is mempool.space's block health, as `GET /api/v1/block/{hash}/audit-summary` defines it; each row names its block by hash, and blocks with no audit are left out.
    ///
    /// Endpoint: `GET /api/v1/mining/blocks/audit/scores`
    pub fn get_recent_audit_scores(&self) -> Result<Vec<AuditScore>> {
        self.base.get_json("/api/v1/mining/blocks/audit/scores")
    }

    /// Block health of the 16 blocks through a height
    ///
    /// How closely each of the 16 blocks ending at `height` matched the one this server expected from the mempool, in percent. `matchRate` is mempool.space's block health, as `GET /api/v1/block/{hash}/audit-summary` defines it; each row names its block by hash, and blocks with no audit are left out.
    ///
    /// Endpoint: `GET /api/v1/mining/blocks/audit/scores/{height}`
    pub fn get_audit_scores(&self, height: Height) -> Result<Vec<AuditScore>> {
        self.base.get_json(&format!(
            "/api/v1/mining/blocks/audit/scores/{}",
            path_segment(height)
        ))
    }

    /// Block health over time
    ///
    /// How closely blocks matched the ones this server expected from the mempool, one block for each stretch of a period. The rows are `[timestamp, height, matchRate]` (in percent, as `GET /api/v1/block/{hash}/audit-summary` defines it): one per time bucket, its first audited block. Over HTTP, the `x-total-count` header counts the period's audited blocks.
    ///
    /// Endpoint: `GET /api/v1/mining/blocks/predictions/{time_period}`
    pub fn get_audit_predictions(
        &self,
        time_period: TimePeriod,
    ) -> Result<Vec<(u32, Height, f64)>> {
        self.base.get_json(&format!(
            "/api/v1/mining/blocks/predictions/{}",
            path_segment(time_period)
        ))
    }

    /// Whether a mined transaction was expected
    ///
    /// Whether one of a block's transactions was in the block this server expected from the mempool. `expected` says it was, `seen` that it was in the mempool before the block, and `conflict` that it double-spent an expected transaction; `added`, `prioritized` and `accelerated` are always false here.
    ///
    /// Endpoint: `GET /api/v1/block/{hash}/tx/{txid}/audit`
    pub fn get_transaction_audit(&self, hash: BlockHash, txid: Txid) -> Result<TxAudit> {
        self.base.get_json(&format!(
            "/api/v1/block/{}/tx/{}/audit",
            path_segment(hash),
            path_segment(txid)
        ))
    }

    /// Soft-fork deployments
    ///
    /// Every soft fork (a tightening of Bitcoin's rules) that mainnet's miners signalled for in the blocks they mined, oldest first. Each has its signal (a block version number, or one of version bits 0 to 12), counting window, threshold, start and timeout, activation height and the source of each value. Empty on other chains, whose heights and thresholds differ. The series `version_bit_{bit}_block_count_*` and `version_{number}_or_higher_block_count_*` count the blocks signalling each.
    ///
    /// Endpoint: `GET /api/deployments`
    pub fn get_deployments(&self) -> Result<Vec<Deployment>> {
        self.base.get_json("/api/deployments")
    }

    /// List all mining pools
    ///
    /// Every known mining pool, by today's name, with the names it had before.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pools)*
    ///
    /// Endpoint: `GET /api/v1/mining/pools`
    pub fn get_pools(&self) -> Result<Vec<PoolInfo>> {
        self.base.get_json("/api/v1/mining/pools")
    }

    /// Mining pool statistics
    ///
    /// Mining pools ranked by the blocks they mined over a period, with each one's share of all blocks. Each also has its count of empty blocks and how its blocks matched the ones expected from the mempool; the answer adds the network's estimated hashrate over the last 24 hours, 3 days and 7 days.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pools)*
    ///
    /// Endpoint: `GET /api/v1/mining/pools/{time_period}`
    pub fn get_pool_ranking(&self, time_period: TimePeriod) -> Result<PoolsSummary> {
        self.base.get_json(&format!(
            "/api/v1/mining/pools/{}",
            path_segment(time_period)
        ))
    }

    /// Mining pool details
    ///
    /// Block counts and mining shares by time period for one pool.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool)*
    ///
    /// Endpoint: `GET /api/v1/mining/pool/{slug}`
    pub fn get_pool(&self, slug: PoolSlug) -> Result<PoolDetail> {
        self.base
            .get_json(&format!("/api/v1/mining/pool/{}", path_segment(slug)))
    }

    /// All pools hashrate (all time)
    ///
    /// Each mining pool's estimated hashrate (the computing power it mines with), week by week over the whole chain. Only the pools that mined in the last week are listed, by time and then by their rank over that last week. `share` is the pool's part of a week's blocks, `avgHashrate` that part of the network's hashrate over the week. Weeks end on Mondays at 00:00 UTC.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-hashrates)*
    ///
    /// Endpoint: `GET /api/v1/mining/hashrate/pools`
    pub fn get_pools_hashrate(&self) -> Result<Vec<PoolHashrateEntry>> {
        self.base.get_json("/api/v1/mining/hashrate/pools")
    }

    /// All pools hashrate
    ///
    /// Each mining pool's estimated hashrate (the computing power it mines with), week by week over a period. The rows are as in `GET /api/v1/mining/hashrate/pools`. Only completed weeks that end in the period are listed, so `24h` and `3d` are often empty.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-hashrates)*
    ///
    /// Endpoint: `GET /api/v1/mining/hashrate/pools/{time_period}`
    pub fn get_pools_hashrate_by_period(
        &self,
        time_period: TimePeriod,
    ) -> Result<Vec<PoolHashrateEntry>> {
        self.base.get_json(&format!(
            "/api/v1/mining/hashrate/pools/{}",
            path_segment(time_period)
        ))
    }

    /// Mining pool hashrate
    ///
    /// One mining pool's estimated hashrate (the computing power it mines with), week by week over the whole chain. Weeks in which it found no block are left out.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-hashrate)*
    ///
    /// Endpoint: `GET /api/v1/mining/pool/{slug}/hashrate`
    pub fn get_pool_hashrate(&self, slug: PoolSlug) -> Result<Vec<PoolHashrateEntry>> {
        self.base.get_json(&format!(
            "/api/v1/mining/pool/{}/hashrate",
            path_segment(slug)
        ))
    }

    /// Mining pool blocks
    ///
    /// The latest blocks a mining pool found, up to 100, newest first.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-blocks)*
    ///
    /// Endpoint: `GET /api/v1/mining/pool/{slug}/blocks`
    pub fn get_pool_blocks(&self, slug: PoolSlug) -> Result<Vec<BlockInfoV1>> {
        self.base.get_json(&format!(
            "/api/v1/mining/pool/{}/blocks",
            path_segment(slug)
        ))
    }

    /// Mining pool blocks before height
    ///
    /// Up to 100 blocks a mining pool found below the given height, newest first. Pass the last height of a page to get the next one.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-blocks)*
    ///
    /// Endpoint: `GET /api/v1/mining/pool/{slug}/blocks/{height}`
    pub fn get_pool_blocks_from_height(
        &self,
        slug: PoolSlug,
        height: Height,
    ) -> Result<Vec<BlockInfoV1>> {
        self.base.get_json(&format!(
            "/api/v1/mining/pool/{}/blocks/{}",
            path_segment(slug),
            path_segment(height)
        ))
    }

    /// Network hashrate (all time)
    ///
    /// The network's estimated hashrate (all miners' computing power) day by day, and every difficulty adjustment, since the first block. The answer also has the current hashrate, over the last 7 days, and the current difficulty.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-hashrate)*
    ///
    /// Endpoint: `GET /api/v1/mining/hashrate`
    pub fn get_hashrate(&self) -> Result<HashrateSummary> {
        self.base.get_json("/api/v1/mining/hashrate")
    }

    /// Network hashrate
    ///
    /// The network's estimated hashrate (all miners' computing power) day by day over a period, with its difficulty adjustments. The answer also has the current hashrate, over the last 7 days, and the current difficulty.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-hashrate)*
    ///
    /// Endpoint: `GET /api/v1/mining/hashrate/{time_period}`
    pub fn get_hashrate_by_period(&self, time_period: TimePeriod) -> Result<HashrateSummary> {
        self.base.get_json(&format!(
            "/api/v1/mining/hashrate/{}",
            path_segment(time_period)
        ))
    }

    /// Difficulty adjustments (all time)
    ///
    /// Every difficulty adjustment in the chain's history.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-difficulty-adjustments)*
    ///
    /// Endpoint: `GET /api/v1/mining/difficulty-adjustments`
    pub fn get_difficulty_adjustments(&self) -> Result<Vec<DifficultyAdjustmentEntry>> {
        self.base.get_json("/api/v1/mining/difficulty-adjustments")
    }

    /// Difficulty adjustments
    ///
    /// The difficulty adjustments of a period, newest first. Each is `[timestamp, height, difficulty, adjustment]`, `adjustment` being the new difficulty divided by the one before.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-difficulty-adjustments)*
    ///
    /// Endpoint: `GET /api/v1/mining/difficulty-adjustments/{time_period}`
    pub fn get_difficulty_adjustments_by_period(
        &self,
        time_period: TimePeriod,
    ) -> Result<Vec<DifficultyAdjustmentEntry>> {
        self.base.get_json(&format!(
            "/api/v1/mining/difficulty-adjustments/{}",
            path_segment(time_period)
        ))
    }

    /// Mining reward statistics
    ///
    /// What miners earned over the last `block_count` blocks: the total reward and the fees in it, with the number of transactions. Amounts are in sats.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-reward-stats)*
    ///
    /// Endpoint: `GET /api/v1/mining/reward-stats/{block_count}`
    pub fn get_reward_stats(&self, block_count: usize) -> Result<RewardStats> {
        self.base.get_json(&format!(
            "/api/v1/mining/reward-stats/{}",
            path_segment(block_count)
        ))
    }

    /// Block fees
    ///
    /// The average total of the fees in a block, point by point over a period. A point averages the blocks of a stretch of time that grows with the period: one block a point for `24h` and `3d`, 5 minutes for `1w`, up to a day for `all`. Fees are in sats, with the stretch's average bitcoin price in USD.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-fees)*
    ///
    /// Endpoint: `GET /api/v1/mining/blocks/fees/{time_period}`
    pub fn get_block_fees(&self, time_period: TimePeriod) -> Result<Vec<BlockFeesEntry>> {
        self.base.get_json(&format!(
            "/api/v1/mining/blocks/fees/{}",
            path_segment(time_period)
        ))
    }

    /// Block rewards
    ///
    /// The average reward a block paid its miner (new bitcoin plus fees), point by point over a period. The points are spaced as in `GET /api/v1/mining/blocks/fees/{time_period}`. Rewards are in sats, with the stretch's average bitcoin price in USD.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-rewards)*
    ///
    /// Endpoint: `GET /api/v1/mining/blocks/rewards/{time_period}`
    pub fn get_block_rewards(&self, time_period: TimePeriod) -> Result<Vec<BlockRewardsEntry>> {
        self.base.get_json(&format!(
            "/api/v1/mining/blocks/rewards/{}",
            path_segment(time_period)
        ))
    }

    /// Block fee rates
    ///
    /// The spread of the fee rates paid in blocks, from the lowest to the highest, point by point over a period. Each point has the minimum, the 10th, 25th, 50th (median), 75th and 90th percentiles and the maximum, in whole sat/vB (satoshis per virtual byte); `GET /api/v1/mining/blocks/fee-rates/{time_period}/precise` has 3 decimals.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-feerates)*
    ///
    /// Endpoint: `GET /api/v1/mining/blocks/fee-rates/{time_period}`
    pub fn get_block_fee_rates(&self, time_period: TimePeriod) -> Result<Vec<BlockFeeRatesEntry>> {
        self.base.get_json(&format!(
            "/api/v1/mining/blocks/fee-rates/{}",
            path_segment(time_period)
        ))
    }

    /// Block fee rates (precise)
    ///
    /// The spread of the fee rates paid in blocks, from the lowest to the highest, point by point over a period, to 3 decimals. Each point has the minimum, the 10th, 25th, 50th (median), 75th and 90th percentiles and the maximum, in sat/vB (satoshis per virtual byte).
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-feerates)*
    ///
    /// Endpoint: `GET /api/v1/mining/blocks/fee-rates/{time_period}/precise`
    pub fn get_block_fee_rates_precise(
        &self,
        time_period: TimePeriod,
    ) -> Result<Vec<BlockFeeRatesPreciseEntry>> {
        self.base.get_json(&format!(
            "/api/v1/mining/blocks/fee-rates/{}/precise",
            path_segment(time_period)
        ))
    }

    /// Block sizes and weights
    ///
    /// The average size (in bytes) and weight (in weight units) of blocks, point by point over a period. The points are spaced as in `GET /api/v1/mining/blocks/fees/{time_period}`.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-sizes-weights)*
    ///
    /// Endpoint: `GET /api/v1/mining/blocks/sizes-weights/{time_period}`
    pub fn get_block_sizes_weights(&self, time_period: TimePeriod) -> Result<BlockSizesWeights> {
        self.base.get_json(&format!(
            "/api/v1/mining/blocks/sizes-weights/{}",
            path_segment(time_period)
        ))
    }

    /// Projected mempool blocks
    ///
    /// The next blocks as they'd be mined from the transactions waiting now, each with its size, transaction count and fees. Up to eight are projected, as mempool.space does. Every block, block 0 the next, is packed much as Bitcoin Core packs a block (whole CPFP chunks by feerate, in dependency order, within Core's default weight and sigop budgets), ranked by the node's signed modified fees (including `prioritisetransaction`), with paid fees in the statistics. One thing differs from Core: a large transaction, or group of linked ones, that just misses takes the place of the last smaller ones when it pays more than they do together. The last block holds whatever is left: more than a block when the mempool is busy. `GET /api/mempool-blocks/{index}` serves each with its transactions, except such a last one.
    ///
    /// Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-blocks-fees)*
    ///
    /// Endpoint: `GET /api/v1/fees/mempool-blocks`
    pub fn get_mempool_blocks(&self) -> Result<Vec<MempoolBlock>> {
        self.base.get_json("/api/v1/fees/mempool-blocks")
    }

    /// Recommended fees
    ///
    /// The fee rate to pay for a transaction to confirm in the next block, within half an hour or within an hour, in whole sat/vB (satoshis per virtual byte). `economyFee` is for one that can wait, and `minimumFee` is the lowest rate the mempool takes, rounded up to a whole sat/vB, so at least 1. `hourFee` is no promise of an hour: it is worked out from the middle rates of the next three projected blocks, and is lower when they aren't full. When the third block's middle rate is under `minimumFee`, it is `minimumFee`, so it can be 1 here and 1.6 in `GET /api/v1/fees/precise`, whose `minimumFee` can be far under 1. From 19 November to 17 December 2026 it was enough for a block within the hour 82.8% of the time.
    ///
    /// Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-recommended-fees)*
    ///
    /// Endpoint: `GET /api/v1/fees/recommended`
    pub fn get_recommended_fees(&self) -> Result<RecommendedFees> {
        self.base.get_json("/api/v1/fees/recommended")
    }

    /// Recommended fee rates (precise)
    ///
    /// The fee rate to pay for a transaction to confirm in the next block, within half an hour or within an hour, in sat/vB (satoshis per virtual byte) to three decimals. The fields are those of `GET /api/v1/fees/recommended`, but, as mempool.space does it, `fastestFee` has 0.5 sat/vB added and is at least 1, and `halfHourFee` has 0.25 added and is at least 0.5; the others can be under 1 sat/vB. `hourFee` is no promise of an hour: it is worked out from the middle rates of the next three projected blocks, and is lower when they aren't full. From 19 November to 17 December 2026 it was enough for a block within the hour 70.6% of the time; the one of `GET /api/v1/fees/recommended`, never under 1 and most often the higher of the two, 82.8%.
    ///
    /// Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-recommended-fees-precise)*
    ///
    /// Endpoint: `GET /api/v1/fees/precise`
    pub fn get_precise_fees(&self) -> Result<PreciseRecommendedFees> {
        self.base.get_json("/api/v1/fees/precise")
    }

    /// Fee estimates by blocks to wait
    ///
    /// The fee rate to pay, in sat/vB (satoshis per virtual byte), by how many blocks a payment can wait: 1 to 25, 144 (about a day), 504 (about three and a half days) and 1008 (about a week). None of them is a promise. The form is Esplora's, for wallets and libraries written for it. The rates are those of `GET /api/v1/fees/precise`, shared out over the blocks: 1 and 2 are its `fastestFee`, 3 to 5 its `halfHourFee`, 6 to 25 its `hourFee`, 144 and 504 its `economyFee`, 1008 its `minimumFee`. A far target is no forecast: it says what is low now, down to the least the mempool takes, and can be too little if fees rise while the payment waits. `GET /api/fees/now` has prices of its own, and says how often those were enough.
    ///
    /// Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.
    ///
    /// *[Esplora docs](https://github.com/Blockstream/esplora/blob/master/API.md#get-fee-estimates)*
    ///
    /// Endpoint: `GET /api/fee-estimates`
    pub fn get_fee_estimates(&self) -> Result<FeeEstimates> {
        self.base.get_json("/api/fee-estimates")
    }

    /// What to pay now, and how soon each fee rate would get into a block
    ///
    /// What to pay for a place in a block now: `within_hour` for the next hour, `within_day` when a day is soon enough, each in sat/vB with how often it was enough lately. `rates` then says what any other fee rate gets.
    ///
    /// `within_hour` is just over the rate in the middle of the next block's room, and never under what half of the last 48 blocks took; while less than half a block waits, those 48 alone say it. `within_day` is just over what one in four of those blocks took, so never more. What a block took is the rate its cheapest tenth paid at most. The `Bitview-Height` header is the last of those blocks. Neither is a promise: `in_time` is the share of past minutes, over the last four weeks, at which a block took as little as the price said then, in time, and `minutes_counted` is how many minutes that rests on. Minutes close together share the same blocks: over a single day the share swings by some ten points. When fees climb fast, both miss more often than `in_time` says. `in_time` is null until 1,440 minutes are counted. For the hour these are minutes the server followed the mempool in, so a new server says null for its first day.
    ///
    /// `rates` is what a payment of 140 vbytes made now would get, at each of up to a few dozen fee rates, the dearest first: the projected block it would stand in, what is ahead of it, and in how many minutes it should be in a block. A larger payment waits a little longer. `GET /api/tx/{txid}/progress` says the same of a payment that already waits; one made now stands behind all who pay the same, one that waits behind half of them.
    ///
    /// The rates are chosen from the mempool. They lie closest together near the front of the queue, where little is ahead, and where the payments at one rate by themselves fill a large stretch of the queue, that rate and the one 0.001 sat/vB above it each have a row. For a rate between two, take the cheaper one's row: it gets that or better. The last is the least the server's node takes.
    ///
    /// `minutes` is a range, `early` to `late`, then the `likely` time. It is given for the next three blocks only (`block` 0 to 2), and null there too when the range would be over 6 hours wide. If it is null on the first row, no time can be told for now: the server hasn't followed the mempool for the whole of the last hour, because it has just started or its node stopped answering for a while. `late` is a stricter mark than `within_hour`: a row at that price can say over 60 minutes. `GET /api/tx/{txid}/progress` says how often such times were right and where they are weakest.
    ///
    /// For the moment between a new block and the mempool following it, the answer is a 503 with the code `state_updating`: ask again a second later. It is the same until a server just started has its first mempool.
    ///
    /// Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.
    ///
    /// Endpoint: `GET /api/fees/now`
    pub fn get_fees_now(&self) -> Result<FeesNow> {
        self.base.get_json("/api/fees/now")
    }

    /// Usual fees by hour and day
    ///
    /// When it has usually been cheaper to pay for a place in a block, by hour of the day and for Sunday against the other days, in UTC. Each figure is the median, over the blocks found then in the last 8 weeks of whole days, of the low end of what a block took (`tx_effective_fee_rate_low_estimate`, in sat/vB); it changes once a day. The figures rank the hours and aren't rates to pay: of the payments waiting at a block's low end or up to 10% over it, only about 60% were in that block. `GET /api/fees/now` says what to pay now. Usually cheaper, never a promise: on the blocks since 2017, waiting from the afternoon (15:00 to 19:00) for the usually cheapest hour cost 37% less in all, though about one in four who waited paid more, and waiting from the night saved little. The other days are one figure because no order among them has held.
    ///
    /// Endpoint: `GET /api/fees/usual`
    pub fn get_usual_fees(&self) -> Result<UsualFees> {
        self.base.get_json("/api/fees/usual")
    }

    /// Mempool statistics
    ///
    /// Current mempool backlog: transaction count, total virtual size, total fees, and fee histogram.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool)*
    ///
    /// Endpoint: `GET /api/mempool`
    pub fn get_mempool(&self) -> Result<MempoolInfo> {
        self.base.get_json("/api/mempool")
    }

    /// Mempool transaction IDs
    ///
    /// The IDs of all the transactions in the mempool, waiting to be mined.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-transaction-ids)*
    ///
    /// Endpoint: `GET /api/mempool/txids`
    pub fn get_mempool_txids(&self) -> Result<Vec<Txid>> {
        self.base.get_json("/api/mempool/txids")
    }

    /// Recent mempool transactions
    ///
    /// The last 10 transactions to enter the mempool. Each `value` is the sum of the inputs (outputs plus `fee`).
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-recent)*
    ///
    /// Endpoint: `GET /api/mempool/recent`
    pub fn get_mempool_recent(&self) -> Result<Vec<MempoolTxSummary>> {
        self.base.get_json("/api/mempool/recent")
    }

    /// Recent RBF replacements
    ///
    /// The latest transactions replaced, while waiting to be mined, by a version paying more (RBF, replace-by-fee), up to 25. Each comes as the tree of its versions, in the shape of `replacements` in `GET /api/v1/tx/{txid}/rbf`.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-replacements)*
    ///
    /// Endpoint: `GET /api/v1/replacements`
    pub fn get_replacements(&self) -> Result<Vec<ReplacementNode>> {
        self.base.get_json("/api/v1/replacements")
    }

    /// Recent full-RBF replacements
    ///
    /// The latest replacements (RBF, replace-by-fee) of a transaction that hadn't signalled it could be replaced, up to 25. They are the trees of `GET /api/v1/replacements` where at least one replaced version hadn't (full RBF), in the same shape.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-fullrbf-replacements)*
    ///
    /// Endpoint: `GET /api/v1/fullrbf/replacements`
    pub fn get_fullrbf_replacements(&self) -> Result<Vec<ReplacementNode>> {
        self.base.get_json("/api/v1/fullrbf/replacements")
    }

    /// Projected mempool block
    ///
    /// One of the next blocks as projected from the mempool, with its statistics and its transactions in block order. Each transaction is in esplora's light shape as `GET /api/mempool/recent` lists them (`txid`, `fee`, `vsize`, `value`, here the sum of the outputs: the whole body is at `GET /api/tx/{txid}`), with `value_returned` beside: the part of `value` that goes back to an address the transaction was spent from, so most likely change, or somebody paying themselves. Change sent to a fresh address can't be told apart and counts as sent. `value_returned` is left out while an output the transaction spends isn't known yet. `index` is the block's position in `GET /api/v1/fees/mempool-blocks`: 0 is the next block, packed by Bitview as the rest are. The last one answers 404 while it holds more than a block (what's left of a busy mempool: only its stats are served), as does a block past the projection. The returned `hash` is an opaque content token: poll `GET /api/mempool-blocks/{index}/diff/{since}` with it as `since` to follow changes instead of refetching the block.
    ///
    /// Endpoint: `GET /api/mempool-blocks/{index}`
    pub fn get_mempool_block(&self, index: MempoolBlockIndex) -> Result<MempoolBlockContent> {
        self.base
            .get_json(&format!("/api/mempool-blocks/{}", path_segment(index)))
    }

    /// Projected mempool block changes
    ///
    /// What changed in one of the next blocks projected from the mempool since the copy you hold, whose `hash` you pass as `since`. `order` is the new block in order: each entry is either `[start, count]`, the client's transactions `start..start + count` kept in order, or a transaction in the same light shape as the block's, to place there, replacing what was known of its txid. Walk `order` once to rebuild, replace the cached `stats` with the response's, and evict what was cached for the txids in `removed`. Use the response `hash` as the next `since`; with `If-None-Match` an unchanged block answers 304. A `since` this server doesn't hold (aged out, another server's, or from before a restart) is answered from no copy, with `since` `"0"`: every entry is new and `removed` is empty, so replace the copy and drop what was cached for txids not in `order`. If the block's answer had a `bitview-origin` header, several servers share this address: ask for the changes at the URL it names, the server that holds your copy.
    ///
    /// Endpoint: `GET /api/mempool-blocks/{index}/diff/{since}`
    pub fn get_mempool_block_diff(
        &self,
        index: MempoolBlockIndex,
        since: MempoolBlockHash,
    ) -> Result<MempoolBlockDiff> {
        self.base.get_json(&format!(
            "/api/mempool-blocks/{}/diff/{}",
            path_segment(index),
            path_segment(since)
        ))
    }

    /// Payments in the next seven blocks and who signed them
    ///
    /// Every payment waiting in the next seven blocks, block by block, and everybody who signed one, as a list of one step from nothing: `GET /api/mempool/queue/diff/{since}` then gives the steps after it, a new one every 5 seconds, so ask for this once and follow. A payment is known by its number, not its ID: `GET /api/mempool/queue/{version}/{payment}` turns one into the other. A person is a key that signed: one in the script, or handed in beside it, for which a signature in the payment holds. Of a 2-of-3 those are the two who signed. The first who signs for a script's address (`3…` or a long `bc1q…`) is that address instead: so two keys can be one person, and one key several. No key or address is told, only what a picture of somebody needs: the last two bytes of what the key's own address carries, or that script's, how old the address is that they signed for, and how many coins it still holds. A payment is told once that was looked up for everybody who signed it: at once nearly always, and some steps later after a start with a very full mempool. The same two bytes are the same key or address, or chance, never proof of the same person. One to two megabytes, a tenth of it or less where a proxy compresses it.
    ///
    /// Endpoint: `GET /api/mempool/queue`
    pub fn get_mempool_queue(&self) -> Result<Vec<MempoolQueueStep>> {
        self.base.get_json("/api/mempool/queue")
    }

    /// Changes to the payments in the next seven blocks
    ///
    /// Every step after the one you hold, oldest first; pass its `to` as `since`. An empty list if there is none yet, with `304` for `If-None-Match`. There is a new one every 5 seconds, if anything changed. On mainnet something always does: no step for more than 30 seconds means that this server has lost its node or is behind the chain, and what you hold grows old. The last 60 are kept: for an older `since`, another server's or one from before a restart, the answer is the one step of `GET /api/mempool/queue`, which has no `from` and replaces all you hold. After each step compare its `sum` with yours: if they differ, ask for the whole again. `behind` as `since` gives all who wait behind the seventh block, those that look alike in one pile, as one step from nothing whose `to` begins with `behind`: go on with that. What follows `behind-` is the `to` of the queue at the same moment. Some of the queue's steps have none there, more of them the more wait. If the answer had a `bitview-origin` header, several servers share this address: go on at the URL it names, as numbers and versions are one server's own.
    ///
    /// Endpoint: `GET /api/mempool/queue/diff/{since}`
    pub fn get_mempool_queue_diff(&self, since: &str) -> Result<Vec<MempoolQueueStep>> {
        self.base
            .get_json(&format!("/api/mempool/queue/diff/{}", path_segment(since)))
    }

    /// Payment by its number in the queue, or its ID
    ///
    /// A payment of the queue by its `number` in the version you hold (the `to` of your last step), or by its transaction ID: both, to turn one into the other. Of a pile behind the seventh block only the one that came first is known. `404` if that version has no such payment, and once three newer ones are out: take the steps since, then ask with the number it has now. The version just before a step with `found` is answered until two more such steps are out after that one, as a payment that left with a block has no newer number.
    ///
    /// Endpoint: `GET /api/mempool/queue/{version}/{payment}`
    pub fn get_mempool_queue_payment(
        &self,
        version: &str,
        payment: NumberOrTxid,
    ) -> Result<MempoolQueuePayment> {
        self.base.get_json(&format!(
            "/api/mempool/queue/{}/{}",
            path_segment(version),
            path_segment(payment)
        ))
    }

    /// Next block template
    ///
    /// A template for the next block, ready for a miner to complete (BIP 22), built by Bitview from the mempool. Its transactions are projected block 0's in its order, as `GET /api/mempool-blocks/0` serves them, every parent before its children. It holds `version`, `previousblockhash`, `transactions` (each with `data`, `txid`, `hash`, `depends`, `fee`, `sigops`, `weight`), `coinbasevalue` (the subsidy plus the transactions' fees), `target`, `bits`, `curtime`, `mintime` (the tip's median time past plus one, raised by BIP 94 and BIP 54 at a retarget's edges, as Bitcoin Core computes it), `height`, `default_witness_commitment` and the rest, the format pools and mining software read. A complete block once a miner adds a coinbase paying `coinbasevalue` and carrying `default_witness_commitment`. Built once per projection of block 0 and dated as the request arrives (`curtime`), always on the current tip: `503` for the moment after a new block, until block 0 is projected on it. Bitcoin Core doesn't validate it first: check it as any template from a third party. Only on mainnet and regtest: 404 elsewhere.
    ///
    /// *[BIP 22](https://github.com/bitcoin/bips/blob/master/bip-0022.mediawiki)*
    ///
    /// Endpoint: `GET /api/block-template`
    pub fn get_block_template(&self) -> Result<BlockTemplate> {
        self.base.get_json("/api/block-template")
    }

    /// Txid by index
    ///
    /// The ID of the transaction at a position in the whole chain's order (0 is the first ever), as plain text.
    ///
    /// Endpoint: `GET /api/tx-index/{index}`
    pub fn get_txid_by_index(&self, index: TxIndex) -> Result<Txid> {
        self.base
            .get_text(&format!("/api/tx-index/{}", path_segment(index)))
            .and_then(parse_text)
    }

    /// Transactions of a kind
    ///
    /// The confirmed transactions of one kind, such as `coinjoin` or `inscription`, in full, up to 25 at a time. They are numbered from the oldest: `start` to `end` as in a series, the latest 25 without them. A kind is any the series both flag on each transaction (`has_{kind}` or `is_{kind}`, by `tx_index`) and count (`{kind}_tx_count_cumulative`, by `height`), such as `post_quantum_script`, `p2pk`, `inscription` or `coinjoin`; an unknown one answers 404, with a message that lists every kind. That count is also each block's place in the list: a block's transactions are numbered from the count through the block before it to its own.
    ///
    /// Endpoint: `GET /api/txs/kind/{kind}`
    pub fn get_kind_txs(
        &self,
        kind: &str,
        start: Option<i64>,
        end: Option<i64>,
    ) -> Result<KindTxs> {
        let mut query = Vec::new();
        if let Some(v) = start {
            query.push(query_pair("start", v));
        }
        if let Some(v) = end {
            query.push(query_pair("end", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/txs/kind/{}{}", path_segment(kind), query_str);
        self.base.get_json(&path)
    }

    /// CPFP info
    ///
    /// A transaction's ancestors and descendants, waiting with it or mined in its block, and the effective fee rate they give it (CPFP, child pays for parent: a child paying more lifts its parent). A mempool transaction answers its live package; a confirmed one its package among its block's transactions; an unknown transaction, or a confirmed one without relatives in its block, `{"ancestors":[]}`.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-children-pay-for-parent)*
    ///
    /// Endpoint: `GET /api/v1/cpfp/{txid}`
    pub fn get_cpfp(&self, txid: Txid) -> Result<Cpfp> {
        self.base
            .get_json(&format!("/api/v1/cpfp/{}", path_segment(txid)))
    }

    /// RBF replacement history
    ///
    /// The versions of a transaction that replaced one another before confirming (RBF, replace-by-fee), as a tree. Both `replacements` and `replaces` are null when the server knows of no replacement within the time it keeps them. A history past 63 versions or 4,096 transactions comes cut to its newest part, its root marked `"truncated": true`.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-rbf-history)*
    ///
    /// Endpoint: `GET /api/v1/tx/{txid}/rbf`
    pub fn get_tx_rbf(&self, txid: Txid) -> Result<RbfResponse> {
        self.base
            .get_json(&format!("/api/v1/tx/{}/rbf", path_segment(txid)))
    }

    /// Transaction information
    ///
    /// Full details of a transaction by txid: inputs, outputs, fee, size, and confirmation status.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction)*
    ///
    /// Endpoint: `GET /api/tx/{txid}`
    pub fn get_tx(&self, txid: Txid) -> Result<Transaction> {
        self.base
            .get_json(&format!("/api/tx/{}", path_segment(txid)))
    }

    /// Transaction hex
    ///
    /// The raw transaction, as hex text.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-hex)*
    ///
    /// Endpoint: `GET /api/tx/{txid}/hex`
    pub fn get_tx_hex(&self, txid: Txid) -> Result<Hex> {
        self.base
            .get_text(&format!("/api/tx/{}/hex", path_segment(txid)))
            .and_then(parse_text)
    }

    /// Transaction merkleblock proof
    ///
    /// Proof that a transaction is in its block, as a `merkleblock` message in hex (BIP 37).
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-merkleblock-proof)*
    ///
    /// Endpoint: `GET /api/tx/{txid}/merkleblock-proof`
    pub fn get_tx_merkleblock_proof(&self, txid: Txid) -> Result<Hex> {
        self.base
            .get_text(&format!("/api/tx/{}/merkleblock-proof", path_segment(txid)))
            .and_then(parse_text)
    }

    /// Transaction merkle proof
    ///
    /// Proof that a confirmed transaction is in its block: the hashes that link it to the block's merkle root. With them come the block's height and the transaction's position in it.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-merkle-proof)*
    ///
    /// Endpoint: `GET /api/tx/{txid}/merkle-proof`
    pub fn get_tx_merkle_proof(&self, txid: Txid) -> Result<MerkleProof> {
        self.base
            .get_json(&format!("/api/tx/{}/merkle-proof", path_segment(txid)))
    }

    /// Output spend status
    ///
    /// Whether one output of a transaction has been spent and, if so, by which transaction. An output no known transaction holds is unspent.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-outspend)*
    ///
    /// Endpoint: `GET /api/tx/{txid}/outspend/{vout}`
    pub fn get_tx_outspend(&self, txid: Txid, vout: Vout) -> Result<TxOutspend> {
        self.base.get_json(&format!(
            "/api/tx/{}/outspend/{}",
            path_segment(txid),
            path_segment(vout)
        ))
    }

    /// All output spend statuses
    ///
    /// Whether each of a transaction's outputs has been spent and, if so, by which transaction, in output order.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-outspends)*
    ///
    /// Endpoint: `GET /api/tx/{txid}/outspends`
    pub fn get_tx_outspends(&self, txid: Txid) -> Result<Vec<TxOutspend>> {
        self.base
            .get_json(&format!("/api/tx/{}/outspends", path_segment(txid)))
    }

    /// Where a payment stands
    ///
    /// Whether a payment waits, is in a block, was replaced or was dropped, and what that means for it: its place in the line, when it should be in a block, what a new version of it would have to pay, the block it is in, or what replaced it.
    ///
    /// `minutes` is a range first, `early` to `late`, then the `likely` time. It is given for the next three blocks only (`position.block` 0 to 2): further back there is just the place. Of 21,000 payments first seen from 4 to 17 December 2026, 78% were given a time, and 88% of those were in a block within it; most of the rest came later or never. The other 22% stood further back, or their range was over 6 hours wide. Asked while they wait, the times hold less often: of all that waited in the next three blocks at any hour from 4 to 16 December 2026, however long already, 61% were given a time, and 79% of those were in a block within it. A payment that ten blocks have passed over, taking others as cheap or cheaper, is given none: a time told then was wrong more often than right. It can still be mined. The times are weakest for payments under 0.21 sat/vB that stand in the second or third block: 76% of those were in a block within theirs. Those days held no jam. None is given either until the server has followed the mempool for an hour.
    ///
    /// `fee` and the amounts in `bump` are whole fees in sats, not rates: over `vsize` they are sat/vB. Only whoever sent the payment can make a new version.
    ///
    /// The chain comes first: a payment replaced in the mempool but mined after all is `mined`. One this server hasn't seen yet, or no longer remembers, is `unknown`: it remembers a payment for an hour after it left the mempool, and a replaced one for a day after its last version did.
    ///
    /// Endpoint: `GET /api/tx/{txid}/progress`
    pub fn get_transaction_progress(&self, txid: Txid) -> Result<TxProgress> {
        self.base
            .get_json(&format!("/api/tx/{}/progress", path_segment(txid)))
    }

    /// Output spend statuses of several transactions
    ///
    /// Whether each output of up to 50 transactions has been spent and, if so, by which transaction: one array per transaction, in the order asked, each as `GET /api/tx/{txid}/outspends` answers it. A transaction not found, or a value that isn't a transaction ID, gets an empty array. Together they may have 50000 outputs.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-outspends)*
    ///
    /// Endpoint: `GET /api/txs/outspends`
    pub fn get_txs_outspends(&self, txids: &str) -> Result<Vec<Vec<TxOutspend>>> {
        let mut query = Vec::new();
        query.push(query_pair("txids", txids));
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/txs/outspends{}", query_str);
        self.base.get_json(&path)
    }

    /// Transaction raw
    ///
    /// The raw transaction, as binary data.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-raw)*
    ///
    /// Endpoint: `GET /api/tx/{txid}/raw`
    pub fn get_tx_raw(&self, txid: Txid) -> Result<Vec<u8>> {
        self.base
            .get_bytes(&format!("/api/tx/{}/raw", path_segment(txid)))
    }

    /// Transaction status
    ///
    /// Whether a transaction is confirmed and, if so, its block's height, hash and time. A transaction not in the chain, pending or unknown, is `{"confirmed":false}`.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-status)*
    ///
    /// Endpoint: `GET /api/tx/{txid}/status`
    pub fn get_tx_status(&self, txid: Txid) -> Result<TxStatus> {
        self.base
            .get_json(&format!("/api/tx/{}/status", path_segment(txid)))
    }

    /// Transaction first-seen times
    ///
    /// When each of the given transactions was first seen in the mempool, as UNIX times in seconds, in the order asked. Known for those in the mempool and those that recently left it other than by replacement (mined ones included); 0 otherwise.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-times)*
    ///
    /// Endpoint: `GET /api/v1/transaction-times`
    pub fn get_transaction_times(&self, txids: &[Txid]) -> Result<Vec<Timestamp>> {
        let mut query = Vec::new();
        for v in txids {
            query.push(query_pair("txId[]", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/v1/transaction-times{}", query_str);
        self.base.get_json(&path)
    }

    /// Broadcast transaction
    ///
    /// Sends a signed transaction to the Bitcoin network, through the server's node, and answers its ID as plain text. The body is the raw transaction as hexadecimal text (at most 800000 request bytes, including whitespace: a standard transaction's largest size). No responses are cached. Cancellation or a transport error after dispatch may leave the submission outcome unknown; do not automatically retry.
    ///
    /// *[Mempool.space docs](https://mempool.space/docs/api/rest#post-transaction)*
    ///
    /// Endpoint: `POST /api/tx`
    pub fn post_tx(&self, body: &str) -> Result<Txid> {
        self.base
            .post_text("/api/tx", body, "text/plain; charset=utf-8")
            .and_then(parse_text)
    }

    /// The oldest coin that moved each day
    ///
    /// For every UTC day since 1 January 2009, the oldest coin that moved: the block it moved in, the block it had last moved in and when, how much it held, and how much of that had never moved since it was mined (all or nothing). A coin is a transaction output, and the oldest is the one created first. Entries line up with the series at `day1`; the last is today's so far, and the `Bitview-Height` header is the last block read. The largest gap between the two blocks is, to within a day, the longest any coin was ever still. How much moved each day by age is in the `age_*_transfer_volume` series.
    ///
    /// Endpoint: `GET /api/old-coins/days`
    pub fn get_oldest_coins(&self) -> Result<OldestCoins> {
        self.base.get_json("/api/old-coins/days")
    }

    /// Old coins that moved lately
    ///
    /// The coins that moved in the past 24 hours (the blocks the `_24h` series cover) after staying still for at least an age. The layout is that of `GET /api/old-coins/{age}/{date}`.
    ///
    /// Endpoint: `GET /api/old-coins/{age}`
    pub fn get_old_coins_latest(&self, age: &str) -> Result<OldCoins> {
        self.base
            .get_json(&format!("/api/old-coins/{}", path_segment(age)))
    }

    /// Old coins that moved on a day
    ///
    /// The coins that moved on a UTC day after staying still for at least an age, such as 10 years, by the block each had last moved in. An entry is the coins that had come in with one block and moved that day, in whichever payments; `origins` counts them. `longest` has the 100 oldest, oldest first; when `origins` is more, the rest are left out. `largest_by_month` has the largest of each month they had last moved in, oldest month first. `value` and `coins` are the totals of every entry, listed or not, and equal the sums of the day's `age_*` series from that age up.
    ///
    /// Each entry says how much of it had never moved since it was mined (the block's coinbase), and what it was worth in US dollars then and on moving (null before the first price). A coin is a transaction output. One made and spent on the same day counts if it was still for the age asked, at `0` even within one block; bitcoin that moves twice counts each time.
    ///
    /// The ages are `0`, `1h`, `1d`, `1w`, `1m`, `2m`, `3m`, `4m`, `5m`, `6m`, `9m`, `1y`, `18m`, `2y`, `3y`, `4y`, `5y`, `6y`, `7y`, `8y`, `10y`, `12y`, `15y`, in years of 365 days. Days and ages are on the running maximum of block times, as in the series, since a block can be dated before the one it follows; `last_moved_time` is the block's own date. For a day not over, `last` is the latest block. The chain shows that coins moved, not who moved them or why, nor that they were sold. 404 for a day without a block yet.
    ///
    /// Endpoint: `GET /api/old-coins/{age}/{date}`
    pub fn get_old_coins(&self, age: &str, date: Date) -> Result<OldCoins> {
        self.base.get_json(&format!(
            "/api/old-coins/{}/{}",
            path_segment(age),
            path_segment(date)
        ))
    }

    /// A day's transactions
    ///
    /// What a UTC day's transactions were for and what they sent at most: totals of four kinds (tokens, inscriptions, other `OP_RETURN` data, plain ones), an even sample of up to 4,000, and the 150 whose `sent_least` is largest, each with the others of them it spends from. `sent` is an upper limit: all that didn't go back to an address the transaction spent from, so change to a new address counts too, as the chain doesn't tell it from a payment. It can be most of the figure. Only where several people spend in one transaction can it be too low: what comes back to any address spent from is left out, also when another of them paid it. `sent_least` is a careful low figure: if at most a hundredth of what addresses received came back and two or more others got something, the largest share is left out too, as it may be the sender's change. It isn't a guarantee, as the chain doesn't say who owns an address. `all_to_one_address` marks those that sent everything to one address: the sender may be moving their own.
    ///
    /// Days are on the running maximum of block times, as in the series by day, so a block's own `time` can fall in the day before, or be earlier than the block before it. A closed day always gives the same rows; while a day isn't over, `last` is the latest block and the sample changes with each one. Coinbases are left out. Each kind is counted after the ones before it, so `inscription` and `op_return` can be below `inscription_tx_count` and `op_return_tx_count`, which counts coinbases too, while `plain` equals `plain_tx_count` over the day. Planned for January 2027: the kind `inscription` splits into `inscription_token` (an inscription that is text with the keys `p` and `tick`, as BRC-20's are) and `inscription_other`, and `inscription` goes away. 404 for a day without a block yet.
    ///
    /// Endpoint: `GET /api/txs/day/{date}`
    pub fn get_day_txs(&self, date: Date) -> Result<DayTxs> {
        self.base
            .get_json(&format!("/api/txs/day/{}", path_segment(date)))
    }

    /// Latest UTXO set
    ///
    /// What is still unspent of each block's outputs (the UTXO set), how many and how much bitcoin, as of the latest block. The layout is that of `GET /api/utxo-set/{point}`. `?index=day1` gives it by the UTC day the coins last moved, each day named in `origins.date`, about 200 KB instead of 12.6 MB.
    ///
    /// Endpoint: `GET /api/utxo-set`
    pub fn get_utxo_set_latest(&self, index: Option<Index>) -> Result<UtxoSet> {
        let mut query = Vec::new();
        if let Some(v) = index {
            query.push(query_pair("index", v.name()));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/utxo-set{}", query_str);
        self.base.get_json(&path)
    }

    /// UTXO set at block height or date
    ///
    /// What was still unspent of each block's outputs (the UTXO set), how many and how much bitcoin, after a given block or day. The point is a block (`840000`) or a UTC day (`YYYY-MM-DD`), read after its last published block. Returns `{ height, hash, date, count, supply, origins }`; entry `i` of `origins.count` and `origins.supply` (BTC) is what remains unspent of block `i`'s outputs: about 12.6 MB. With `index`, entry `i` is what remains of the outputs created in period `i` instead, 0 for a period without any, and entry `i` of `origins.date` is that period's first day (UTC): at `day1` (about 200 KB), 1 January 2009 first, two days before the first block, and last the point's own day so far. Epochs are numbered from 0 and have no `date`, nor do periods shorter than a day, counted from 1 January 2009, 00:00 UTC. Two dates at the same `index` show what a rise or fall is made of: between 22 December 2024 and 23 December 2026 the set fell from 188.0 to 161.0 million outputs. At `year1`, those made in 2023 and 2024 fell by 63.2 million, those of earlier years by 8.1 million, and 44.3 million made in 2025 and 2026 are still there.
    ///
    /// Endpoint: `GET /api/utxo-set/{point}`
    pub fn get_utxo_set(&self, point: HeightOrDate, index: Option<Index>) -> Result<UtxoSet> {
        let mut query = Vec::new();
        if let Some(v) = index {
            query.push(query_pair("index", v.name()));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/utxo-set/{}{}", path_segment(point), query_str);
        self.base.get_json(&path)
    }

    /// UTXO set changes of a block or date
    ///
    /// The outputs a block or a UTC day created and spent: what it changed in the UTXO set, the outputs still unspent. The point is a block (`840000`) or a day's published blocks (`YYYY-MM-DD`). Returns `{ first, last, hash, date, created, spent }`: `created` has one row per block, `spent` one row per creation height, each as columnar `height`, `count` and `supply` (BTC). The set after block `first - 1` plus `created` minus `spent` is the set after block `last`.
    ///
    /// Endpoint: `GET /api/utxo-set/{point}/diff`
    pub fn get_utxo_set_diff(&self, point: HeightOrDate) -> Result<UtxoSetDiff> {
        self.base
            .get_json(&format!("/api/utxo-set/{}/diff", path_segment(point)))
    }

    /// Where the coins of a block or date went, by type
    ///
    /// Which types of output (such as Taproot) the spent coins came from and which they went to, the same type included, for a block (`840000`) or a UTC day (`YYYY-MM-DD`), in BTC. Do coins leave Taproot, and for what? What went back to an address it was spent from is apart, in `returned`, and is often most of the money. Change sent to a new address can't be told from a payment, so it counts in `to`. Fees have a line of their own, and `coinbase` is what miners were paid.
    ///
    /// A payment of several types of input doesn't say which of them paid which output: what each gives is shared among all it pays, in proportion. A type's `spent` is its `*_transfer_volume`. Its `*_output_value` is its own `returned`, plus every type's `to` for it, plus `coinbase` for it (`op_return_value` for `op_return`). A closed day always gives the same answer; the last day is its blocks so far.
    ///
    /// Endpoint: `GET /api/utxo-set/{point}/flows`
    pub fn get_utxo_set_flows(&self, point: HeightOrDate) -> Result<UtxoSetFlows> {
        self.base
            .get_json(&format!("/api/utxo-set/{}/flows", path_segment(point)))
    }

    /// Coins that match a rule
    ///
    /// How much bitcoin matches a rule of your own, by when it last moved and the price then, at any block or day. A rule compares, for each coin still unspent, `age` (days since the coin last moved), `paid` (the dollar price of a bitcoin when it last moved), `price` (the dollar price at the block asked about), `block` (the height it last moved at). `age >= 210 and paid > 2 * price` is the coins that haven't moved for 210 days and are worth less than half of what was paid. In profit is `paid < price`, in loss `paid > price`, every coin `age >= 0`. `paid` is 0 for coins that last moved before the first price, 16 August 2010. It is a formula as `GET /api/series/compute` takes: numbers, `+ - * / ^`, comparisons `< > <= >= == !=`, `and`, `or`, parentheses, `abs`, `log`, `log10`, `sqrt`, `exp`, `min(a, b)`, `max(a, b)` and `mod(a, b)`. Returns the rule and the block with the matching BTC, its share of all bitcoin, the average price paid, its cost, worth and profit in dollars, the number of outputs, and `undecided_btc`: the BTC the rule has no answer for, such as where it divides by a price of 0, in none of the sums. For a share of a group, ask twice and divide. To see how much of an old group has moved since, ask for the same blocks at two dates: `block <= 209581` is the bitcoin that had lain still for five years on 25 November 2017, 2,807,015 BTC `at=2017-11-25` and 2,373,382 `at=2026-12-23`, so 433,634 (15.4%) moved in between. Moving proves a coin wasn't lost; lying still proves nothing. A rule takes 1000 bytes, 10 levels of nesting and a cost of 32 a coin, where each number, field and operation costs 1 except ^ 16, mod 5, exp 8, log 6, log10 6, sma 4, median 4.
    ///
    /// Endpoint: `GET /api/coins`
    pub fn get_coins(&self, where_: &str, at: Option<HeightOrDate>) -> Result<Coins> {
        let mut query = Vec::new();
        query.push(query_pair("where", where_));
        if let Some(v) = at {
            query.push(query_pair("at", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!("/api/coins{}", query_str);
        self.base.get_json(&path)
    }

    /// Server info
    ///
    /// What this silent payments server covers: its network, its last indexed block and the kinds of tweaks it serves. The kinds are the full index and cut-through (without fully spent transactions), both taking a dust limit.
    ///
    /// Endpoint: `GET /blindbit/mainnet/info`
    pub fn get_blindbit_info(&self) -> Result<BlindbitInfo> {
        self.base.get_json("/blindbit/mainnet/info")
    }

    /// Last indexed block
    ///
    /// The height of the last indexed block.
    ///
    /// Endpoint: `GET /blindbit/mainnet/block-height`
    pub fn get_blindbit_block_height(&self) -> Result<BlindbitBlockHeight> {
        self.base.get_json("/blindbit/mainnet/block-height")
    }

    /// Block hash
    ///
    /// The hash of the block at a height.
    ///
    /// Endpoint: `GET /blindbit/mainnet/block-hash/{height}`
    pub fn get_blindbit_block_hash(&self, height: Height) -> Result<BlindbitBlockHash> {
        self.base.get_json(&format!(
            "/blindbit/mainnet/block-hash/{}",
            path_segment(height)
        ))
    }

    /// Tweak index
    ///
    /// What a light wallet needs to find silent payments in a block: one public value (a tweak) for each transaction that could hold one. Those are the block's eligible transactions with a Taproot output of at least `dustLimit` sats; tweaks are compressed points in hex, in block order. A light wallet multiplies each by its scan key and tests the resulting output keys against the block's new outputs (`GET /blindbit/mainnet/filter/{kind}/{height}`, kind `new-utxos`). `dustLimit` is optional and takes any value, as BlindBit takes it (0 when left out), but transactions whose Taproot outputs all hold less than 600 sats aren't held, so any limit below 600 answers as 600.
    ///
    /// Endpoint: `GET /blindbit/mainnet/tweak-index/{height}`
    pub fn get_blindbit_tweak_index(
        &self,
        height: Height,
        dustLimit: Option<u64>,
    ) -> Result<Vec<Tweak>> {
        let mut query = Vec::new();
        if let Some(v) = dustLimit {
            query.push(query_pair("dustLimit", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/blindbit/mainnet/tweak-index/{}{}",
            path_segment(height),
            query_str
        );
        self.base.get_json(&path)
    }

    /// Cut-through tweaks
    ///
    /// The tweaks of a block's transactions that may still hold an unspent silent payment, leaving out the fully spent ones. They are those of `GET /blindbit/mainnet/tweak-index/{height}` whose transaction still has an unspent Taproot output of at least `dustLimit` sats, as of the last indexed block: what a wallet restoring its balance alone scans. The wallet's limit applies to unspent outputs even below 600 sats.
    ///
    /// Endpoint: `GET /blindbit/mainnet/tweaks/{height}`
    pub fn get_blindbit_tweaks(
        &self,
        height: Height,
        dustLimit: Option<u64>,
    ) -> Result<Vec<Tweak>> {
        let mut query = Vec::new();
        if let Some(v) = dustLimit {
            query.push(query_pair("dustLimit", v));
        }
        let query_str = if query.is_empty() {
            String::new()
        } else {
            format!("?{}", query.join("&"))
        };
        let path = format!(
            "/blindbit/mainnet/tweaks/{}{}",
            path_segment(height),
            query_str
        );
        self.base.get_json(&path)
    }

    /// Block filter
    ///
    /// A compact filter that tells a wallet whether a block may pay to or spend one of the wallet's own Taproot outputs, without downloading the block. It is a BIP158 Golomb-coded set (P = 19, M = 784,931, keyed by the block hash) of the block's new Taproot output keys (`new-utxos`, the x-only keys) or of its spends of Taproot outputs (`spent`, hashed as in `GET /blindbit/mainnet/spent-index/{height}`). Repeated elements count once, as in BIP158 (BlindBit repeats them), which leaves every membership test's answer the same.
    ///
    /// Endpoint: `GET /blindbit/mainnet/filter/{kind}/{height}`
    pub fn get_blindbit_filter(
        &self,
        kind: BlindbitFilterKind,
        height: Height,
    ) -> Result<BlindbitFilter> {
        self.base.get_json(&format!(
            "/blindbit/mainnet/filter/{}/{}",
            path_segment(kind),
            path_segment(height)
        ))
    }

    /// Spent index
    ///
    /// Short hashes of the Taproot outputs a block spends, so a wallet can tell whether any was its own. Each is the first 8 bytes of `sha256(txid ‖ vout ‖ block hash)` in hex (the txid and this block's hash in internal byte order, the vout little-endian): a wallet hashes its own outpoints to find which this block spends. Always an object, even when empty (BlindBit then answers `[]`, which spdk can't read).
    ///
    /// Endpoint: `GET /blindbit/mainnet/spent-index/{height}`
    pub fn get_blindbit_spent_index(&self, height: Height) -> Result<BlindbitSpentIndex> {
        self.base.get_json(&format!(
            "/blindbit/mainnet/spent-index/{}",
            path_segment(height)
        ))
    }

    /// Taproot outputs
    ///
    /// The Taproot outputs of a block's transactions that could hold a silent payment, each marked spent or not. The transactions are those `GET /blindbit/mainnet/tweak-index/{height}` lists, in block order; spent is as of the last indexed block. `block_height` and `timestamp` are the block's (BlindBit sends 0 for the height, and for the time of spent outputs). An output whose key isn't a point on the curve is left out: it can't be a payment, and spdk refuses a whole block over one.
    ///
    /// Endpoint: `GET /blindbit/mainnet/utxos/{height}`
    pub fn get_blindbit_utxos(&self, height: Height) -> Result<Vec<BlindbitUtxo>> {
        self.base
            .get_json(&format!("/blindbit/mainnet/utxos/{}", path_segment(height)))
    }

    /// Broadcast transaction
    ///
    /// Sends a signed transaction to the Bitcoin network through the server's node, as `POST /api/tx` does. The body is `{"data": "<hex>"}`, the raw transaction in hex; the answer is its txid as a JSON string. No responses are cached.
    ///
    /// Endpoint: `POST /blindbit/mainnet/forward-tx`
    pub fn post_blindbit_forward_tx(&self, body: &str) -> Result<Txid> {
        self.base
            .post_json("/blindbit/mainnet/forward-tx", body, "application/json")
    }

    /// Live BTC/USD price
    ///
    /// The current price of one bitcoin in US dollars, as a number alone, derived from the chain's own payments with no exchange data. It comes from the round-dollar amounts among the outputs of the oracle's recent blocks, with the mempool's outputs blended in when available, to the cent: `price` of `GET /api/oracle/live`. Confirmed per-height history is available at `GET /api/series/price/height`. Not found before the oracle's first prices; null on a chain without prices, as off mainnet. It rests on the payments of the last 12 blocks, the newest counting most (the mempool's waiting ones take the oldest block's place), so after a sudden jump it can trail the exchanges by a few percent for 20 minutes or more.
    ///
    /// Endpoint: `GET /api/oracle/price`
    pub fn get_live_price(&self) -> Result<Option<Dollars>> {
        self.base.get_json("/api/oracle/price")
    }

    /// The oracle now
    ///
    /// How Bitview's price oracle reads the chain right now: the payments it counts, the prices it considers and the one it picks. It reads as `GET /api/oracle/blocks/{height}` reads a block: with the mempool's outputs blended in as the next block (`mempool` true, `height` the next block's, `outputs` the mempool's), its search from the tip's answer, `price` the live price; without a mempool at the tip, the tip block's own. One snapshot: its parts never from two moments, `hash` the confirmed tip it was read at. Its `price` rests on payments made over several blocks, so after a sudden jump it can trail the exchanges by a few percent for 20 minutes or more. Not found before the oracle's first prices, nor until the chain is past height 508,000.
    ///
    /// Endpoint: `GET /api/oracle/live`
    pub fn get_oracle_live(&self) -> Result<OracleBlock> {
        self.base.get_json("/api/oracle/live")
    }

    /// The oracle at a block
    ///
    /// How Bitview's price oracle found the price at a confirmed block: the payments it counted, the prices it considered and the one it picked. Blocks after height 508,000 are served. The answer holds what it counted (the smoothed histogram of the payments of the block and the 11 before it, by amount on its log scale; the block's outputs as its filter judged them, each skipped one under the first rule that skips it), where it looked (every candidate bin in its window, 12 below the block before's answer to 11 above, with its score), what it found (the bin it picked and its price) and how well its stencil fits around that answer (every bin within 120 of it, with its score), with the stencil's 19 round-dollar amounts. Bins: 200 a decade, a bin `round(log10(sats) * 200)`; as where $100 lands, a bin is the price `10^(10 - bin / 200)` dollars. A settled block's never changes.
    ///
    /// Endpoint: `GET /api/oracle/blocks/{height}`
    pub fn get_oracle_block(&self, height: Height) -> Result<OracleBlock> {
        self.base
            .get_json(&format!("/api/oracle/blocks/{}", path_segment(height)))
    }

    /// The oracle's payments, 144 blocks at a time
    ///
    /// The payments behind the oracle's prices, for 144 blocks from `start`, counted by the bitcoin price each would imply if it were a round dollar amount. `start` is a multiple of 144 (any other is a bad request) from 508,032 on (earlier ones are out of range). For each block, its payments as the oracle filters them, each read as each of its 19 round-dollar amounts ($1 to $10,000) at its exact amount in sats, counted by the price each reading implies, in buckets a tenth of a bin wide (0.115% of price) over the block's search window: finer than the oracle's bins, the evidence behind its prices. The chunk at the tip holds its blocks so far, `hash` its last block's; a whole, settled chunk never changes.
    ///
    /// Endpoint: `GET /api/oracle/payments/{start}`
    pub fn get_oracle_payments(&self, start: Height) -> Result<OraclePayments> {
        self.base
            .get_json(&format!("/api/oracle/payments/{}", path_segment(start)))
    }

    /// OpenAPI specification
    ///
    /// Full OpenAPI 3.1 specification for this API. Build tools from this document.
    ///
    /// Endpoint: `GET /openapi.json`
    pub fn get_openapi(&self) -> Result<serde_json::Value> {
        self.base.get_json("/openapi.json")
    }

    /// Compact API summary
    ///
    /// Compact custom summary of the OpenAPI specification for LLM reading: types instead of schemas, `returns` instead of responses, no examples; parameters keep their enum, default and bounds. Not valid OpenAPI: build tools from `GET /openapi.json`.
    ///
    /// Endpoint: `GET /api.json`
    pub fn get_api(&self) -> Result<serde_json::Value> {
        self.base.get_json("/api.json")
    }
}
