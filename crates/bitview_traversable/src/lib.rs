#![doc = include_str!("../README.md")]

use std::{
    any::TypeId,
    borrow::Cow,
    collections::{BTreeMap, BTreeSet, btree_map::Entry},
    fmt::Display,
    iter,
    sync::{Arc, Mutex},
};

use schemars::{JsonSchema, generate::SchemaSettings};
use serde_json::{Value, to_value};
use vecdb::{
    BytesVec, BytesVecValue, CachePolicy, CompressionStrategy, DeltaOp, Formattable, IndexVec,
    LazyDeltaVec, LazyVec, MutableVec, OverflowVec, OverflowVecValue, PrintableIndex, RawStrategy,
    ReadOnlyCompressedVec, ReadOnlyMutableVec, ReadOnlyOverflowVec, ReadOnlyRawVec, ReadableVec,
    TypedVec, VecIndex, VecValue,
};

#[cfg(feature = "lz4")]
use vecdb::LZ4Vec;
#[cfg(feature = "pco")]
use vecdb::PcoVec;
#[cfg(feature = "pco")]
use vecdb::PcoVecValue;
#[cfg(feature = "zerocopy")]
use vecdb::ZeroCopyVec;
#[cfg(feature = "zerocopy")]
use vecdb::ZeroCopyVecValue;
use vecdb::{PackedPageValue, PackedVec};
#[cfg(feature = "zstd")]
use vecdb::ZstdVec;

mod compact;
mod period;

pub use bitview_catalog::{Group, Retired, SeriesAlias, SeriesLeaf, SeriesLeafWithSchema, Sheet, TreeBranch, TreeNode};
pub use bitview_primitives::{Accumulation, Index};
pub use compact::Compact;
pub use indexmap::IndexMap;
pub use period::{
    AtLastBlock, Blocks, Highest, Lowest, PeriodRule, PeriodWord, RunningTotal, Start, State, Total, Whole,
};
pub use vecdb::{AnyExportableVec, AnyStoredVec, ReadOnlyClone, Ro, Rw, StorageMode};

#[cfg(feature = "derive")]
pub use bitview_traversable_derive::Traversable;

/// A piece of a series' description, from a field on its path: the field's lead, a few plain
/// words for anyone (`#[traversable(lead = "..")]`), or its doc comment, the detail.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fragment {
    Lead(&'static str),
    /// A lead that says which one of a family its series are of (the coins of an age, a band, a
    /// pool), with the few letters a button has for it (`word`, `#[traversable(choice = "..")]`) and
    /// what it is a choice of (`of`, the same on the family's struct). The plain one of a family can
    /// go without a lead of its own (`""`). One that is also a number of its own ("Realized price:
    /// ..") goes without a word (`#[traversable(choice)]`): it is how its lead opens. A figure with
    /// nothing for all of them together `opens` on one (`opens = field` on the struct).
    Choice { of: &'static str, word: &'static str, lead: &'static str, opens: bool },
    Detail(&'static str),
    /// What else people call it or ask of it, one series' own (`Plugin::also`, in `bitview_plugin`):
    /// among the details in its description, and by itself for the search.
    Also(&'static str),
}

impl Fragment {
    /// The words it leads the description with.
    pub fn lead(self) -> Option<&'static str> {
        match self {
            Self::Lead(lead) | Self::Choice { lead, .. } if !lead.is_empty() => Some(lead),
            _ => None,
        }
    }
}

/// A series' leads as sentences, from the widest on its path to its own: one that doesn't end its
/// sentence runs on into the next one down the path ("Coins last moved in" "2009.").
pub fn sentences(fragments: &[Fragment]) -> Vec<Vec<Fragment>> {
    let mut sentences: Vec<Vec<Fragment>> = Vec::new();
    let mut open = false;
    for &fragment in fragments {
        let Some(lead) = fragment.lead() else {
            continue;
        };
        match sentences.last_mut() {
            Some(sentence) if open => sentence.push(fragment),
            _ => sentences.push(vec![fragment]),
        }
        open = !lead.ends_with(['.', '!', '?']);
    }
    sentences
}

/// What each of a series' values is taken over, up to its row's last block: a sum, an average, a
/// change, a share or a high of that stretch of the chain. One that is of its period's blocks all
/// together ([`Blocks::All`]) is taken over the window by block, and by period until the period is
/// longer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    /// The trailing days.
    Days(u16),
    /// All blocks so far.
    Chain,
}

/// Which figure of its window's blocks each of a series' values is, where it is one block's, an
/// average or a change, not what they make together (a sum, a share, a ratio of sums).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Statistic {
    Lowest,
    Highest,
    Median,
    Percentile(u8),
    /// Each block counted once.
    Average,
    /// The last block's, less the one just before the window.
    Change,
    /// Another, in words that a unit can end with (`"The lowest"`); its description says it whole.
    Said(&'static str),
}

impl Statistic {
    /// What a description says after what each block has, which alone reads as a total; `None` where its lead says it.
    fn sentence(self) -> Option<Cow<'static, str>> {
        Some(match self {
            Self::Lowest => "The lowest of any block.".into(),
            Self::Highest => "The highest of any block.".into(),
            Self::Median => "The median: half the blocks were at or below it.".into(),
            Self::Percentile(percent) => {
                format!("The {percent}th percentile: {percent}% of the blocks were at or below it.").into()
            }
            // (Not "per block": the search would hold "per", and "fee per transaction in sats" find a block's fees.)
            Self::Average => "The average for a block.".into(),
            Self::Change | Self::Said(_) => return None,
        })
    }
}

/// A piece of a series' metadata, from a field on its path: a piece of its description, how its
/// blocks make a period (`#[traversable(period = State)]`), a unit (`#[traversable(unit = "..")]`),
/// for a series without periods an accumulation (`#[traversable(accumulation = Flow)]`), a window
/// (`#[traversable(window = Days(365))]`, or `window = None` where a field under one with a window
/// is of its row's block alone), a statistic (`#[traversable(statistic = Median)]`, or `None` likewise), or `Priced`,
/// where its value type is wrong about it: whether its values rest on the BTC/USD price
/// (`#[traversable(priced)]`, `#[traversable(priced = false)]`). Of each but the description, the
/// nearest one on its path is the series' own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetadataFragment {
    Description(Fragment),
    Period(PeriodRule),
    Accumulation(Accumulation),
    /// What the series' values measure, in place of its value type's unit: a type can hold more
    /// than one kind of quantity (dollars are an amount, or a price per bitcoin).
    Unit(&'static str),
    Window(Option<Window>),
    Statistic(Option<Statistic>),
    /// No type and no build can tell that a new series forgot it: `priced-check` can (every series,
    /// synced with two made-up prices; one that differs rests on the price).
    Priced(bool),
    /// Where the Catalog shows the series (`#[traversable(sheet = Fees)]`): a sheet and, on it, no
    /// group until one nearer the series says which.
    Sheet(Sheet),
    /// The words above it on its sheet (`#[traversable(group = Supply)]`).
    Group(Group),
    /// The series has the numbers of another, by a second id (`#[traversable(twin)]`): the Catalog shows that one.
    Twin,
}

/// A series' metadata, from its path's fragments.
#[derive(Debug, PartialEq, Eq)]
pub struct Metadata {
    /// Its description's fragments, in path order.
    pub description: Vec<Fragment>,
    /// How its blocks make a period: a series published by period always says.
    pub period: Option<PeriodRule>,
    /// Its period rule's; for a series without periods the one declared nearest it
    /// ([`Accumulation::UNDECLARED`] if none is).
    pub accumulation: Accumulation,
    /// The one declared nearest it, if any: its value type's otherwise.
    pub unit: Option<&'static str>,
    /// The one declared nearest it, if any.
    pub window: Option<Window>,
    /// The one declared nearest it, if any.
    pub statistic: Option<Statistic>,
    /// The one declared nearest it, if any: its value type says it otherwise.
    pub priced: Option<bool>,
    /// Where the Catalog shows it, by the marks nearest it.
    pub sheet: Option<Sheet>,
    /// The words above it there; none for the numbers a sheet begins with.
    pub group: Option<Group>,
    /// Whether another series has its numbers, and its place there.
    pub twin: bool,
}

pub fn split_metadata(fragments: &[MetadataFragment]) -> Metadata {
    let mut metadata = Metadata {
        description: Vec::with_capacity(fragments.len()),
        period: None,
        accumulation: Accumulation::UNDECLARED,
        unit: None,
        window: None,
        statistic: None,
        priced: None,
        sheet: None,
        group: None,
        twin: false,
    };
    for &fragment in fragments {
        match fragment {
            MetadataFragment::Description(fragment) => metadata.description.push(fragment),
            MetadataFragment::Period(rule) => metadata.period = Some(rule),
            MetadataFragment::Accumulation(declared) => metadata.accumulation = declared,
            MetadataFragment::Unit(declared) => metadata.unit = Some(declared),
            MetadataFragment::Window(declared) => metadata.window = declared,
            MetadataFragment::Statistic(declared) => metadata.statistic = declared,
            MetadataFragment::Priced(priced) => metadata.priced = Some(priced),
            MetadataFragment::Sheet(sheet) => (metadata.sheet, metadata.group) = (Some(sheet), None),
            MetadataFragment::Group(group) => metadata.group = Some(group),
            MetadataFragment::Twin => metadata.twin = true,
        }
    }
    if let Some(rule) = metadata.period {
        metadata.accumulation = rule.accumulation;
    }
    metadata
}

/// Whether `other`, from another path to the same series, says what `kept` does: the same
/// accumulation or unit may be declared at another depth, or the accumulation be the undeclared one
/// by name. A path to its blocks alone doesn't say how they make a period, so `kept` becomes the one
/// that does. Its place in the Catalog isn't compared: a plugin's own paths keep the first's, and the
/// registry chooses between plugins.
pub fn join_metadata(kept: &mut Vec<MetadataFragment>, other: &[MetadataFragment]) -> bool {
    let (mut a, mut b) = (split_metadata(kept), split_metadata(other));
    if a.period.is_none() && b.period.is_some() {
        *kept = other.to_vec();
    }
    let period = a.period.or(b.period);
    (a.period, b.period) = (a.period.or(period), b.period.or(period));
    (a.sheet, a.group, a.twin) = (b.sheet, b.group, b.twin);
    a == b
}

/// Whether Markdown text starts a block of its own (a list's item, a quote, a table's row, a
/// heading, a fence, indented code), as the derive's doc comments read it.
fn starts_block(text: &str) -> bool {
    let line = text.trim_start();
    let ordered = line
        .split_once(". ")
        .is_some_and(|(number, _)| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()));
    ordered || text.starts_with("    ") || ["- ", "* ", "+ ", "> ", "|", "#", "```"].iter().any(|start| line.starts_with(start))
}

/// A series' description, Markdown, from its path's fragments: the leads, one paragraph, from the
/// series' own to the widest (what its number is, which figure of its blocks, then whose: a measure's
/// words before its cohort's), then the details, in the path's order; see [`sentences`].
/// Fragments of one paragraph each run on in one; one of several, or one that's a block (a list,
/// a heading, a fenced block), stands apart, a blank line around it.
pub fn describe(fragments: &[Fragment], statistic: Option<Statistic>) -> String {
    let mut leads: Vec<String> = sentences(fragments)
        .iter()
        .map(|sentence| sentence.iter().filter_map(|part| part.lead()).collect::<Vec<_>>().join(" "))
        .collect();
    if let (Some(lead), Some(sentence)) = (leads.last_mut(), statistic.and_then(Statistic::sentence)) {
        lead.push(' ');
        lead.push_str(&sentence);
    }
    let details = fragments.iter().filter_map(|fragment| match fragment {
        Fragment::Detail(text) | Fragment::Also(text) => Some(*text),
        _ => None,
    });
    let paragraph = |texts: &mut dyn Iterator<Item = &str>| {
        let mut markdown = String::new();
        let mut apart = false;
        for text in texts {
            let own = text.contains('\n') || starts_block(text);
            if !markdown.is_empty() {
                markdown.push_str(if apart || own { "\n\n" } else { " " });
            }
            markdown.push_str(text);
            apart = own;
        }
        markdown
    };
    let (leads, details) = (
        paragraph(&mut leads.iter().rev().map(String::as_str)),
        paragraph(&mut details.into_iter()),
    );
    match (leads.is_empty(), details.is_empty()) {
        (false, false) => format!("{leads}\n\n{details}"),
        (true, _) => details,
        (_, true) => leads,
    }
}

pub trait Traversable {
    fn to_tree_node(&self) -> TreeNode;
    /// All vecs including hidden — used for disk writes, flushes, exports.
    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec>;
    /// Only non-hidden vecs — used for building the public series list.
    fn iter_any_visible(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.iter_any_exportable()
    }

    /// Every stored vec of derived and leaf impls, hidden ones included; lazy views yield nothing.
    /// Skipped and write-only fields are left out; manual impls must forward it.
    fn iter_any_stored(&self) -> impl Iterator<Item = &dyn AnyStoredVec> {
        iter::empty()
    }

    /// Every writable stored vec of derived and leaf impls, hidden ones included; lazy views yield
    /// nothing. Skipped and write-only fields are left out; manual impls must forward it.
    fn iter_any_stored_mut(&mut self) -> impl Iterator<Item = &mut dyn AnyStoredVec> {
        iter::empty()
    }

    /// Collects each public series' metadata fragments from its field path.
    fn collect_series_metadata<'a>(
        &'a self,
        path_fragments: &mut Vec<MetadataFragment>,
        metadata: &mut BTreeMap<&'a str, Vec<MetadataFragment>>,
    ) {
        collect_visible(self, path_fragments, metadata);
    }
}

/// Gives every public series of `node` its path's fragments.
pub fn collect_visible<'a>(
    node: &'a (impl Traversable + ?Sized),
    path_fragments: &[MetadataFragment],
    metadata: &mut BTreeMap<&'a str, Vec<MetadataFragment>>,
) {
    if path_fragments.is_empty() {
        return;
    }

    for vec in node.iter_any_visible() {
        match metadata.entry(vec.name()) {
            Entry::Vacant(entry) => {
                entry.insert(path_fragments.to_vec());
            }
            Entry::Occupied(mut entry) => {
                let same = join_metadata(entry.get_mut(), path_fragments);
                debug_assert!(same, "Conflicting metadata for series {}", entry.key());
            }
        }
    }
}

/// Creates a series leaf, including its value schema and nullability, from a vector.
pub fn make_leaf<V>(vec: &V) -> TreeNode
where
    V: TypedVec,
    V::T: JsonSchema + Formattable,
{
    let index_str = <V::I as PrintableIndex>::to_string();
    let index = Index::try_from(index_str).ok();
    let indexes: BTreeSet<Index> = index.into_iter().collect();

    let mut leaf = SeriesLeaf::new(
        vec.name().to_string(),
        vec.value_type_name().to_string(),
        indexes.clone(),
    );
    if vecdb::nullable::<V::T>() {
        leaf.nullable = indexes.clone();
    }

    let mut leaf = SeriesLeafWithSchema::new(leaf, value_schema::<V::T>());
    if V::T::MISSING {
        leaf.missing = indexes;
    }
    leaf.undefined = V::T::UNDEFINED;
    TreeNode::Leaf(leaf)
}

/// A value type's JSON Schema, generated once and shared by every vector of the type: a catalog has hundreds of
/// thousands of vectors over about ninety value types.
fn value_schema<T: JsonSchema + 'static>() -> Arc<Value> {
    static SCHEMAS: Mutex<BTreeMap<TypeId, Arc<Value>>> = Mutex::new(BTreeMap::new());
    SCHEMAS
        .lock()
        .expect("no schema panicked while generated")
        .entry(TypeId::of::<T>())
        .or_insert_with(|| {
            // The values as the API writes them (schemars' default describes what deserializes).
            // Serializing (not `Schema::to_value`) applies schemars' canonical keyword order.
            let schema = SchemaSettings::default()
                .for_serialize()
                .into_generator()
                .into_root_schema_for::<T>();
            Arc::new(to_value(schema).expect("a schema serializes to JSON"))
        })
        .clone()
}

/// A vec published as one series leaf. `stored` vecs also yield themselves for writes; a vec by
/// `period` carries its [`PeriodWord`].
#[macro_export]
macro_rules! leaf {
    (@ {$($methods:tt)*} [$($g:tt)*] $ty:ty $(where $($bounds:tt)+)?) => {
        impl<$($g)*> $crate::Traversable for $ty
        $(where
            $($bounds)+)?
        {
            fn iter_any_exportable(
                &self,
            ) -> impl Iterator<Item = &dyn $crate::AnyExportableVec> {
                ::std::iter::once(self as &dyn $crate::AnyExportableVec)
            }

            $($methods)*

            fn to_tree_node(&self) -> $crate::TreeNode {
                $crate::make_leaf(self)
            }
        }
    };
    (stored period $word:ident $($rest:tt)+) => {
        $crate::leaf!(@stored {$crate::leaf!(@collect $word);} $($rest)+);
    };
    (period $word:ident $($rest:tt)+) => {
        $crate::leaf!(@ {$crate::leaf!(@collect $word);} $($rest)+);
    };
    (@collect $word:ident) => {
        fn collect_series_metadata<'a>(
            &'a self,
            path_fragments: &mut ::std::vec::Vec<$crate::MetadataFragment>,
            metadata: &mut ::std::collections::BTreeMap<&'a str, ::std::vec::Vec<$crate::MetadataFragment>>,
        ) {
            path_fragments.push($crate::MetadataFragment::Period(<$word as $crate::PeriodWord>::RULE));
            $crate::collect_visible(self, path_fragments, metadata);
            path_fragments.pop();
        }
    };
    (stored $($rest:tt)+) => {
        $crate::leaf!(@stored {} $($rest)+);
    };
    (@stored {$($methods:tt)*} $($rest:tt)+) => {
        $crate::leaf!(@ {
            fn iter_any_stored(&self) -> impl Iterator<Item = &dyn $crate::AnyStoredVec> {
                ::std::iter::once(self as &dyn $crate::AnyStoredVec)
            }

            $($methods)*

            fn iter_any_stored_mut(
                &mut self,
            ) -> impl Iterator<Item = &mut dyn $crate::AnyStoredVec> {
                ::std::iter::once(self as &mut dyn $crate::AnyStoredVec)
            }
        } $($rest)+);
    };
    ($($rest:tt)+) => {
        $crate::leaf!(@ {} $($rest)+);
    };
}

leaf!(stored [I, T, C] BytesVec<I, T, C> where
    I: VecIndex,
    T: BytesVecValue + Formattable + JsonSchema,
    C: CachePolicy,
);

#[cfg(feature = "zerocopy")]
leaf!(stored [I, T, C] ZeroCopyVec<I, T, C> where
    I: VecIndex,
    T: ZeroCopyVecValue + Formattable + JsonSchema,
    C: CachePolicy,
);

#[cfg(feature = "pco")]
leaf!(stored [I, T, C] PcoVec<I, T, C> where
    I: VecIndex,
    T: PcoVecValue + Formattable + JsonSchema,
    C: CachePolicy,
);

#[cfg(feature = "lz4")]
leaf!(stored [I, T, C] LZ4Vec<I, T, C> where
    I: VecIndex,
    T: BytesVecValue + Formattable + JsonSchema,
    C: CachePolicy,
);

#[cfg(feature = "zstd")]
leaf!(stored [I, T, C] ZstdVec<I, T, C> where
    I: VecIndex,
    T: BytesVecValue + Formattable + JsonSchema,
    C: CachePolicy,
);

leaf!(stored [I, T, C] PackedVec<I, T, C> where
    I: VecIndex,
    T: PackedPageValue + Formattable + JsonSchema,
    C: CachePolicy,
);

leaf!(stored [V] MutableVec<V> where
    V: TypedVec,
    MutableVec<V>: ReadableVec<V::I, V::T> + AnyStoredVec,
    V::T: Formattable + JsonSchema,
);

leaf!(stored [I, T] OverflowVec<I, T> where
    I: VecIndex,
    T: OverflowVecValue + Formattable + JsonSchema,
);

leaf!([V] ReadOnlyMutableVec<V> where
    V: TypedVec + ReadableVec<V::I, V::T> + Clone,
    V::T: Formattable + JsonSchema,
);

leaf!([I, T] ReadOnlyOverflowVec<I, T> where
    I: VecIndex,
    T: OverflowVecValue + Formattable + JsonSchema,
);

// PcoVec::ReadOnly, LZ4Vec::ReadOnly, ZstdVec::ReadOnly
leaf!([I, T, S, C] ReadOnlyCompressedVec<I, T, S, C> where
    I: VecIndex,
    T: VecValue + Formattable + JsonSchema,
    S: CompressionStrategy<T>,
    C: CachePolicy,
);

// BytesVec::ReadOnly, ZeroCopyVec::ReadOnly
leaf!([I, T, S, C] ReadOnlyRawVec<I, T, S, C> where
    I: VecIndex,
    T: VecValue + Formattable + JsonSchema,
    S: RawStrategy<T>,
    C: CachePolicy,
);

leaf!([I, T, S] IndexVec<I, T, S> where
    I: VecIndex,
    T: VecValue + Formattable + JsonSchema,
    S: TypedVec<I = I>,
);

leaf!([I, T, S] LazyVec<I, T, S> where
    I: VecIndex,
    T: VecValue + Formattable + JsonSchema,
    S: VecValue,
);

leaf!([I, S, T, Op] LazyDeltaVec<I, S, T, Op> where
    I: VecIndex,
    S: VecValue + Default,
    T: VecValue + Formattable + JsonSchema,
    Op: DeltaOp<S, T>,
);

impl<T: Traversable + ?Sized> Traversable for Box<T> {
    fn to_tree_node(&self) -> TreeNode {
        (**self).to_tree_node()
    }

    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        (**self).iter_any_exportable()
    }

    fn iter_any_visible(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        (**self).iter_any_visible()
    }

    fn iter_any_stored(&self) -> impl Iterator<Item = &dyn AnyStoredVec> {
        (**self).iter_any_stored()
    }

    fn iter_any_stored_mut(&mut self) -> impl Iterator<Item = &mut dyn AnyStoredVec> {
        (**self).iter_any_stored_mut()
    }

    fn collect_series_metadata<'a>(
        &'a self,
        path_fragments: &mut Vec<MetadataFragment>,
        metadata: &mut BTreeMap<&'a str, Vec<MetadataFragment>>,
    ) {
        (**self).collect_series_metadata(path_fragments, metadata);
    }
}

/// A series that may be absent: nothing, or an empty branch a flattened field merges away.
impl<T: Traversable> Traversable for Option<T> {
    fn to_tree_node(&self) -> TreeNode {
        self.as_ref()
            .map_or_else(|| ().to_tree_node(), Traversable::to_tree_node)
    }

    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.iter().flat_map(|value| value.iter_any_exportable())
    }

    fn iter_any_visible(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.iter().flat_map(|value| value.iter_any_visible())
    }

    fn iter_any_stored(&self) -> impl Iterator<Item = &dyn AnyStoredVec> {
        self.iter().flat_map(|value| value.iter_any_stored())
    }

    fn iter_any_stored_mut(&mut self) -> impl Iterator<Item = &mut dyn AnyStoredVec> {
        self.iter_mut()
            .flat_map(|value| value.iter_any_stored_mut())
    }

    fn collect_series_metadata<'a>(
        &'a self,
        path_fragments: &mut Vec<MetadataFragment>,
        metadata: &mut BTreeMap<&'a str, Vec<MetadataFragment>>,
    ) {
        if let Some(value) = self {
            value.collect_series_metadata(path_fragments, metadata);
        }
    }
}

impl<K: Display, V: Traversable> Traversable for BTreeMap<K, V> {
    fn to_tree_node(&self) -> TreeNode {
        let mut branch = TreeBranch::default();
        for (key, value) in self {
            branch.merge_field(key.to_string(), value.to_tree_node());
        }
        TreeNode::Branch(branch)
    }

    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.values().flat_map(|value| value.iter_any_exportable())
    }

    fn iter_any_visible(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.values().flat_map(|value| value.iter_any_visible())
    }

    fn iter_any_stored(&self) -> impl Iterator<Item = &dyn AnyStoredVec> {
        self.values().flat_map(|value| value.iter_any_stored())
    }

    fn iter_any_stored_mut(&mut self) -> impl Iterator<Item = &mut dyn AnyStoredVec> {
        self.values_mut()
            .flat_map(|value| value.iter_any_stored_mut())
    }

    fn collect_series_metadata<'a>(
        &'a self,
        path_fragments: &mut Vec<MetadataFragment>,
        metadata: &mut BTreeMap<&'a str, Vec<MetadataFragment>>,
    ) {
        for value in self.values() {
            value.collect_series_metadata(path_fragments, metadata);
        }
    }
}

/// An empty branch, for generic fields instantiated as `()`.
impl Traversable for () {
    fn to_tree_node(&self) -> TreeNode {
        TreeNode::branch(IndexMap::new())
    }

    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        iter::empty()
    }
}
