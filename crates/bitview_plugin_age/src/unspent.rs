use bitview_cohort::AgeRange;
use bitview_plugin_mappings::Vecs as MappingsVecs;
use bitview_primitives::{Height, Percent, Sats, Version};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{LazyIndexedVec, LazyPerBlock};
use vecdb::{ReadableBoxedVec, ReadableCloneableVec, UnaryTransform};

use crate::RangeVecs;

/// What is left at an age: its share of all received, and the satoshis that ever got there.
type Left = (f64, f64);

pub type Unspent = TimeUnspent<LazyPerBlock<Percent, State, Left>>;

/// One value per age at which a range ends, the youngest first: its field, its words.
macro_rules! times {
    ($($field:ident: $lead:literal, $choice:literal;)+) => {
        #[derive(Clone, Traversable)]
        #[traversable(choice = "Time unspent", opens = _1y)]
        pub struct TimeUnspent<T> {
            $(#[traversable(lead = $lead, choice = $choice)] $field: T,)+
        }

        impl<T> TimeUnspent<T> {
            /// `f` of each time as ids spell it, and of its own of `values`.
            fn from_array<V>(values: [V; [$($choice),+].len()], f: impl Fn(&str, V) -> T) -> Self {
                let [$($field),+] = values;
                Self { $($field: f(&stringify!($field)[1..], $field),)+ }
            }
        }
    };
}

times! {
    _1h: "Here, after 1 hour.", "1 hour";
    _1d: "Here, after 1 day.", "1 day";
    _1w: "Here, after 1 week.", "1 week";
    _1m: "Here, after 1 month.", "1 month";
    _2m: "Here, after 2 months.", "2 months";
    _3m: "Here, after 3 months.", "3 months";
    _4m: "Here, after 4 months.", "4 months";
    _5m: "Here, after 5 months.", "5 months";
    _6m: "Here, after 6 months.", "6 months";
    _9m: "Here, after 9 months.", "9 months";
    _1y: "Here, after 1 year.", "1 year";
    _18m: "Here, after 18 months.", "18 months";
    _2y: "Here, after 2 years.", "2 years";
    _3y: "Here, after 3 years.", "3 years";
    _4y: "Here, after 4 years.", "4 years";
    _5y: "Here, after 5 years.", "5 years";
    _6y: "Here, after 6 years.", "6 years";
    _7y: "Here, after 7 years.", "7 years";
    _8y: "Here, after 8 years.", "8 years";
    _10y: "Here, after 10 years.", "10 years";
    _12y: "Here, after 12 years.", "12 years";
    _15y: "Here, after 15 years.", "15 years";
}

struct LeftToPercent;

impl UnaryTransform<Left, Percent> for LeftToPercent {
    #[inline(always)]
    fn apply((share, _): Left) -> Percent {
        Percent::from(share * 100.0)
    }
}

/// What is left after a range, of what entered it: what aged out of it, with half of what is still inside on both sides.
fn through(_: Height, (share, entered): Left, (aged_out, inside): (Sats, Sats)) -> Left {
    if aged_out.is_zero() {
        return (f64::NAN, 0.0);
    }
    let (aged_out, half) = (f64::from(aged_out), f64::from(inside) / 2.0);
    (share * (aged_out + half) / (entered - half), aged_out)
}

/// A life table over the age ranges, worked out when read.
pub(crate) fn new(version: Version, ranges: &AgeRange<RangeVecs>, mappings: &MappingsVecs) -> Unspent {
    const NAME: &str = "unspent_share_source";
    let moved = ranges.under_1h.activity.transfer_volume.sats.cumulative_source();
    // Nothing ages out of the last.
    let [ranges @ .., _over_15y] = ranges.as_array();
    let ranges = ranges.map(|range| {
        LazyIndexedVec::new(
            NAME,
            version,
            &range.aged_out_sources.sats.cumulative.height,
            &range.supply.total.stored,
            |_, aged_out: Sats, inside: Sats| (aged_out, inside),
        )
    });
    // Every satoshi received has moved from the youngest range, aged out of it, or is still inside.
    let received = LazyIndexedVec::new(
        NAME,
        version,
        &ranges[0],
        moved,
        |_, (aged_out, inside), moved: Sats| (1.0, f64::from(aged_out + inside + moved)),
    );
    // What enters a range is what aged out of the one before.
    let mut left: ReadableBoxedVec<Height, Left> = received.read_only_boxed_clone();
    let left = ranges.map(|range| {
        left = LazyIndexedVec::new(NAME, version, &left, &range, through).read_only_boxed_clone();
        left.clone()
    });
    TimeUnspent::from_array(left, |time, left| {
        LazyPerBlock::from_height_source::<LeftToPercent>(
            &format!("received_unspent_after_{time}_share"), version, &left, mappings,
        )
    })
}
