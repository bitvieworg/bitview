use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet, btree_map, hash_map},
    sync::Arc,
};

use bitview_catalog::{Retired, SeriesAlias, TreeNode};
use bitview_plugin::PluginSet;
use bitview_primitives::{Accumulation, Index, SeriesName};
#[cfg(feature = "full-api")]
use bitview_traversable::Blocks;
use bitview_traversable::{Fragment, MetadataFragment, Traversable};
use bitview_api::{Catalog, CatalogSheet, DetailedSeriesCount, PaginatedSeries, SeriesCount, SeriesInfo, SeriesListQuery};
use rustc_hash::{FxHashMap, FxHashSet};
use vecdb::{AnyExportableVec, vec_region_name};

pub mod resolved_series_info;
mod search;
mod series;
pub mod series_entry;
mod sheets;

use search::{Listed, Search};
use series::Series;

pub use resolved_series_info::ResolvedSeriesInfo;
pub use series_entry::SeriesEntry;
pub use series_entry::SeriesEntryLookup;
pub use search::{Answer, Found};

/// A series id two plugins publish at the same index. Compositions are open, so ids may collide: the
/// first plugin in the composition's declaration order keeps the colliding indexes, and a later
/// plugin adds its other indexes (and keeps its tree path) when its value type matches at every
/// colliding index, and loses the id otherwise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedSeries {
    pub name: String,
    pub served_by: String,
    /// Each later plugin publishing the id at an index already served, and whether its value types matched.
    pub also: Vec<(String, bool)>,
}

pub struct SeriesRegistry<'a> {
    by_series: FxHashMap<&'a str, Series<'a>>,
    shared: Vec<SharedSeries>,
    value_type_conflicts: Vec<&'a str>,
    /// Every series there is, for the list, the search and the counts: each id in the catalog once,
    /// aliases left out. Any other id only answers.
    /// Sorted by `(len, bytes)` at build time and immutable; `series_page`'s `partition_point` relies on it.
    series_names: Vec<&'a str>,
    indexes: Vec<Index>,
    counts: SeriesCount,
    counts_by_db: BTreeMap<String, SeriesCount>,
    catalog: TreeNode,
    /// The same series as the Catalog page shows them.
    front: Catalog,
    sheets: Vec<CatalogSheet>,
    catalog_faults: Vec<String>,
    search: Search<'a>,
    /// Each value type's unit description, by type name.
    units: BTreeMap<String, Arc<str>>,
    /// Each alias's id, with the id of the series it answers as: those plugins declare (see
    /// [`SeriesAlias`]) and the former ids given to [`Self::build`].
    aliases: FxHashMap<Box<str>, &'a str>,
    /// The former ids that don't answer: each with today's id and what sets the two apart.
    changed: FxHashMap<Box<str>, (&'a str, Arc<str>)>,
    /// Every alias, its path from the catalog's root.
    alias_places: Vec<SeriesAlias>,
    /// What each retired id or period answers, by the id asked for (see [`Retired`]).
    retired: FxHashMap<Box<str>, Box<str>>,
    /// See [`Self::range`].
    #[cfg(feature = "full-api")]
    ranges: FxHashMap<&'a str, [SeriesName; 2]>,
}

/// A series' id in an earlier release.
pub struct FormerSeries {
    pub was: Box<str>,
    pub is: FormerIs,
}

/// What became of it.
pub enum FormerIs {
    /// The same series under an id it has now, its own or an alias: the former one answers as an alias.
    Renamed(Box<str>),
    /// Another series now, by its id, and what sets it apart, written after "X is now Y, ".
    Changed(Box<str>, Arc<str>),
    /// None, and what to ask for instead, written after "X is gone: ".
    Gone(Box<str>),
}

impl<'a> SeriesRegistry<'a> {
    /// `former_series` as [`AsyncQuery::build`](crate::AsyncQuery::build) takes them.
    pub fn build<P>(plugins: &'a P, former_series: Vec<FormerSeries>) -> Self
    where
        P: PluginSet + Traversable,
    {
        let catalog = plugins.to_tree_node();
        let mut listed = FxHashSet::default();
        catalog.for_each_leaf(&mut |leaf| {
            listed.insert(leaf.leaf.name.clone());
        });
        let mut builder = Builder {
            listed,
            ..Builder::default()
        };
        let mut metadata = Vec::new();
        let mut also = Vec::new();
        let mut aliases = Vec::new();
        let mut retired = Vec::new();
        plugins.for_each_plugin(&mut |plugin| {
            // Hidden vecs too: a series served through a view over one, a running total's say, is stored in its table.
            plugin.for_each_exportable(&mut |vec| builder.tables.extend(vec.region_names()));
            let db = plugin.id().as_str();
            let available = plugin.storage().available();
            plugin.for_each_visible(&mut |vec| builder.push(vec, db, available));
            let mut plugin_metadata = BTreeMap::new();
            plugin.collect_metadata(&mut plugin_metadata);
            let place = plugin.place();
            for fragments in plugin_metadata.values_mut() {
                fragments.splice(0..0, place.iter().copied());
            }
            for &(id, text) in plugin.also() {
                let known = also.len();
                also.extend(plugin_metadata.keys().filter(|series| is_named(id, series)).map(|&series| (series, text)));
                debug_assert!(also.len() > known, "plugin {db} has no series {id}, as its `also` says");
            }
            metadata.push((db, plugin_metadata));
            aliases.extend(plugin.aliases().into_iter().map(|mut alias| {
                if !alias.path.is_empty() {
                    alias.path.insert(0, db.to_owned());
                }
                alias
            }));
            retired.extend(plugin.retired());
        });

        let mut registry = Self::finish_build(builder, catalog, metadata, also, aliases, former_series);
        // (A plugin's own words stand over the record's.)
        let own = registry.retired_answers(&retired);
        registry.retired.extend(own);
        registry
    }

    fn finish_build(
        mut builder: Builder<'a>,
        mut catalog: TreeNode,
        metadata_by_plugin: Vec<(
            &'a str,
            BTreeMap<&'a str, Vec<MetadataFragment>>,
        )>,
        also: Vec<(&'a str, &'static str)>,
        alias_places: Vec<SeriesAlias>,
        former_series: Vec<FormerSeries>,
    ) -> Self {
        let Resolution {
            shared,
            collided,
            excluded,
            value_type_conflicts,
        } = builder.resolve();
        // An id two plugins publish at one index takes its metadata (description, accumulation
        // and unit) from the plugin serving it alone, its fields saying nothing included: a
        // copy elsewhere documents nothing, but how it makes the periods it alone serves. An id
        // spanning plugins through different indexes must carry the same.
        let mut series_metadata = BTreeMap::new();
        let mut copies_periods = BTreeMap::new();
        // Its place in the Catalog is the first plugin's that names it on a sheet, in the order they
        // are composed, unless a later claim is stronger ([`sheets::Placed::claim`]).
        let mut placed = BTreeMap::<_, sheets::Placed>::new();
        for (db, plugin_metadata) in metadata_by_plugin {
            for (series, fragments) in plugin_metadata {
                if !excluded.contains(&(series, db)) {
                    let place = sheets::Placed::new(&fragments);
                    if placed.get(series).is_none_or(|kept| place.claim() > kept.claim()) {
                        placed.insert(series, place);
                    }
                }
                if collided.get(series).is_some_and(|&served_by| served_by != db) {
                    if !excluded.contains(&(series, db))
                        && let Some(rule) = bitview_traversable::split_metadata(&fragments).period
                    {
                        copies_periods.insert(series, rule);
                    }
                    continue;
                }
                match series_metadata.entry(series) {
                    btree_map::Entry::Vacant(entry) => {
                        entry.insert(fragments);
                    }
                    btree_map::Entry::Occupied(mut entry) => {
                        let same = bitview_traversable::join_metadata(entry.get_mut(), &fragments);
                        debug_assert!(
                            same,
                            "Conflicting descriptions, accumulations or units for series {series}"
                        );
                    }
                }
            }
        }
        for (series, rule) in copies_periods {
            if let Some(fragments) = series_metadata.get_mut(series)
                && bitview_traversable::split_metadata(fragments).period.is_none()
            {
                fragments.push(MetadataFragment::Period(rule));
            }
        }
        // An id's sentences are its own, whichever of its paths it is served from.
        let mut called = FxHashMap::<&str, Vec<&'static str>>::default();
        for (series, text) in also {
            if let Some(fragments) = series_metadata.get_mut(series) {
                fragments.push(MetadataFragment::Description(Fragment::Also(text)));
                called.entry(series).or_default().push(text);
            }
        }
        let mut interned_descriptions = BTreeMap::<_, Arc<str>>::new();
        let mut interned_units = BTreeMap::<_, Arc<str>>::new();
        let mut descriptions = BTreeMap::new();
        // The series published by period, until each says how its blocks make one.
        let mut unsaid = (builder.by_series.iter())
            .filter(|(_, series)| series.indexes().any(|index| index.is_period()))
            .map(|(&name, _)| name)
            .collect::<BTreeSet<_>>();
        for (series, fragments) in series_metadata {
            let Some(entry) = builder.by_series.get_mut(series) else {
                debug_assert!(false, "Metadata references unknown series: {series}");
                continue;
            };
            let metadata = bitview_traversable::split_metadata(&fragments);
            let bitview_traversable::Metadata {
                description: mut fragments,
                period,
                accumulation,
                unit,
                window,
                statistic,
                priced,
                ..
            } = metadata;
            if let Some(rule) = period
                && unsaid.remove(series)
            {
                fragments.push(Fragment::Detail(rule.sentence));
            }
            entry.period = period;
            entry.accumulation = accumulation;
            // A percentage is one, whatever it's a share or a change of.
            let unit = unit.filter(|_| entry.first().is_none_or(|entry| entry.vec.value_type_name() != "Percent"));
            entry.unit = unit.map(|unit| {
                interned_units.entry(unit.to_owned()).or_insert_with(|| Arc::from(unit)).clone()
            });
            entry.window = window;
            entry.statistic = statistic;
            entry.priced = priced;
            if fragments.is_empty() {
                continue;
            }
            // Equal texts share one string.
            let description = interned_descriptions
                .entry((fragments, statistic))
                .or_insert_with_key(|(fragments, statistic)| {
                    Arc::from(bitview_traversable::describe(fragments, *statistic))
                })
                .clone();
            descriptions.insert(series, description);
        }
        debug_assert!(
            unsaid.is_empty(),
            "published by period without saying how blocks make one (give the field a `PeriodWord`, \
             as `#[traversable(period = State)]`): {unsaid:?}"
        );
        for series in builder.by_series.values_mut() {
            series.leave_unpriced_out();
        }
        catalog.set_descriptions(&descriptions);
        catalog.for_each_leaf_mut(&mut |leaf| {
            let name = leaf.leaf.name.as_str();
            let series = builder
                .by_series
                .get(name)
                .unwrap_or_else(|| panic!("Catalog leaf {name} has no series"));
            leaf.leaf.accumulation = series.accumulation;
            leaf.leaf.unit = series.unit.as_ref().map(|measure| {
                let unit = series.unit(measure);
                interned_units.entry(unit).or_insert_with_key(|unit| Arc::from(unit.as_str())).clone()
            });
            let missing = series.missing().filter(|index| leaf.leaf.indexes.contains(index)).collect::<Vec<_>>();
            leaf.leaf.nullable.extend(&missing);
            leaf.missing.extend(missing);
        });
        // A collision that lost the id keeps no leaf under its own plugin.
        if let TreeNode::Branch(root) = &mut catalog {
            for (name, db) in &excluded {
                match root.children.get_mut(*db) {
                    Some(TreeNode::Leaf(leaf)) if leaf.leaf.name == *name => {
                        root.children.shift_remove(*db);
                    }
                    Some(subtree) => subtree.remove_series(name),
                    None => {
                        debug_assert!(false, "plugin {db} has no root of its own in the catalog")
                    }
                }
            }
        }
        let Builder {
            mut by_series,
            listed,
            counts,
            counts_by_db,
            ..
        } = builder;

        let mut series_names = (by_series.keys().copied())
            .filter(|&name| listed.contains(name))
            .collect::<Vec<_>>();
        series_names.sort_unstable_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
        let catalog_descriptions = catalog.descriptions();
        for (series, description) in descriptions {
            debug_assert_eq!(
                catalog_descriptions.get(series).map(Arc::as_ref),
                Some(description.as_ref()),
                "Catalog description mismatch for series {series}"
            );
        }
        for series in catalog_descriptions.keys() {
            debug_assert!(
                by_series.contains_key(series),
                "Catalog description references unknown series: {series}"
            );
        }
        let mut aliases = Self::resolve_aliases(&by_series, &alias_places);
        // An id in use stays what it is, and a series this composition leaves out has no former ids. (What a gone one says to
        // ask is the record's, for every series: a composition without them all can be told to ask for one it leaves out.)
        let mut changed = FxHashMap::default();
        let mut retired = FxHashMap::<Box<str>, Box<str>>::default();
        for FormerSeries { was, is } in former_series {
            if by_series.contains_key(&*was) || aliases.contains_key(&was) {
                continue;
            }
            let target = |now: &str| (by_series.get_key_value(now).map(|(&id, _)| id)).or_else(|| aliases.get(now).copied());
            match is {
                FormerIs::Renamed(now) => drop(target(&now).map(|target| aliases.insert(was, target))),
                FormerIs::Changed(now, change) => drop(target(&now).map(|target| changed.insert(was, (target, change)))),
                FormerIs::Gone(instead) => drop(retired.insert(was, format!("is gone: {instead}.").into())),
            }
        }
        let mut by_target = (aliases.iter())
            .map(|(alias, &target)| (target, &**alias))
            .collect::<Vec<_>>();
        by_target.sort_unstable();
        for run in by_target.chunk_by(|a, b| a.0 == b.0) {
            let series = by_series.get_mut(run[0].0).expect("an alias's target is a series");
            series.aliases = run.iter().map(|&(_, alias)| alias.into()).collect();
        }
        for (name, series) in &mut by_series {
            series.description = catalog_descriptions.get(*name).cloned();
        }
        let units: BTreeMap<String, Arc<str>> = catalog
            .units()
            .into_iter()
            .map(|(kind, unit)| (kind.to_string(), unit))
            .collect();
        debug_assert!(
            by_series.values().all(|series| series
                .first()
                .is_none_or(|entry| units.contains_key(entry.vec.value_type_name()))),
            "every series value type has a unit"
        );

        let indexes = by_series
            .values()
            .flat_map(Series::indexes)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        let (front, sheets, catalog_faults) = sheets::sheets(&catalog, &by_series, placed);
        let search = Search::new(&sheets, sheets::ASKED, |id| {
            let (&id, series) = by_series.get_key_value(id).expect("a sheet's series exists");
            let listed = Listed {
                description: series.description.as_deref().unwrap_or_default(),
                also: called.get(id).map_or(&[], Vec::as_slice),
                value_type: series.first().expect("a series has an index").vec.value_type_name(),
                daily: series.get(Index::Day1).is_some(),
            };
            (id, listed)
        });
        #[cfg(feature = "full-api")]
        let ranges = {
            let mut ranges = FxHashMap::default();
            collect_ranges(&catalog, &by_series, &mut ranges);
            ranges
        };

        Self {
            by_series,
            shared,
            value_type_conflicts,
            series_names,
            indexes,
            counts,
            counts_by_db,
            catalog,
            front,
            sheets,
            catalog_faults,
            search,
            units,
            aliases,
            changed,
            alias_places: (alias_places.into_iter())
                .filter(|alias| !alias.path.is_empty())
                .collect(),
            retired,
            #[cfg(feature = "full-api")]
            ranges,
        }
    }

    /// Each retired id's answer, checked: what it says to ask for instead is served.
    fn retired_answers(&self, retired: &[Retired]) -> FxHashMap<Box<str>, Box<str>> {
        let mut answers = FxHashMap::default();
        for entry in retired {
            let name = entry.name.as_str();
            for (_, series, index) in &entry.instead {
                debug_assert!(
                    self.series(series).is_some_and(|series| series.indexes().any(|at| at == *index)),
                    "retired series {name} names {series} by {}, which isn't served",
                    index.name()
                );
            }
            let earlier = answers.insert(Box::from(name), entry.answer().into_boxed_str());
            debug_assert!(earlier.is_none(), "retired series {name} is declared twice");
        }
        answers
    }

    /// What became of a released id, or of a series' periods (asked by an alias too), the words
    /// after it: `None` for any other name.
    pub(crate) fn retired(&self, name: &str) -> Option<&str> {
        let name = self.canonical(name).unwrap_or(name);
        self.retired.get(name).map(AsRef::as_ref)
    }

    /// Each alias's id with its target's, checked: an alias is one step from a served series. Its
    /// target is one (an alias isn't, so a chain stops here), and its id is no series' and no
    /// other alias's, unless it is its target's (an id that only moved).
    fn resolve_aliases(
        by_series: &FxHashMap<&'a str, Series<'a>>,
        places: &[SeriesAlias],
    ) -> FxHashMap<Box<str>, &'a str> {
        let mut aliases = FxHashMap::default();
        for SeriesAlias { path, name, target } in places {
            let Some((&target, _)) = by_series.get_key_value(target.as_str()) else {
                panic!("series alias {name} at {}: no series {target}", path.join("."));
            };
            if name == target {
                continue;
            }
            assert!(!by_series.contains_key(name.as_str()), "series alias {name} is also a series' id");
            let earlier = aliases.insert(Box::from(name.as_str()), target);
            assert!(earlier.is_none(), "series alias {name} is declared twice");
        }
        aliases
    }

    /// Ids two plugins publish at the same index.
    pub fn shared_series(&self) -> &[SharedSeries] {
        &self.shared
    }

    /// Ids whose published copies hold more than one value type (at different indexes):
    /// compositions are open, so this is reported rather than refused.
    pub fn value_type_conflicts(&self) -> &[&'a str] {
        &self.value_type_conflicts
    }

    /// Figures of the Catalog the marks on the fields leave without a series to open on: reported, as above.
    pub fn catalog_faults(&self) -> &[String] {
        &self.catalog_faults
    }

    pub fn series_names(&self) -> &[&'a str] {
        &self.series_names
    }

    /// The series an id or one of its aliases names.
    fn series(&self, name: &str) -> Option<&Series<'a>> {
        self.by_series
            .get(name)
            .or_else(|| self.by_series.get(self.aliases.get(name)?))
    }

    /// Where a series' newest value is read: at the last block, else its day, else the first index it is served at.
    pub(crate) fn latest_entry(&self, name: &str) -> Option<SeriesEntry<'a>> {
        let series = self.series(name)?;
        [Index::Height, Index::Day1]
            .into_iter()
            .find_map(|index| series.get(index))
            .or_else(|| series.first())
            .copied()
    }

    /// The id of the series an alias answers as; `None` for any other name.
    pub(crate) fn canonical(&self, alias: &str) -> Option<&'a str> {
        self.aliases.get(alias).copied()
    }

    /// The highest and the lowest of each period's blocks for a series read at a period's last block, as the price is:
    /// the two beside it in the tree that say so of themselves, in its value type.
    #[cfg(feature = "full-api")]
    pub(crate) fn range(&self, series: &str) -> Option<&[SeriesName; 2]> {
        self.ranges.get(self.canonical(series).unwrap_or(series))
    }

    /// Every alias with a released place, for the clients (see [`SeriesAlias`]).
    pub fn alias_places(&self) -> &[SeriesAlias] {
        &self.alias_places
    }

    /// A page of the names, or of those that contain `query.q` (one scan of names at least
    /// as long as `query.q`, keeping only the requested page).
    pub(crate) fn series_page(&'static self, query: &SeriesListQuery) -> PaginatedSeries {
        let per_page = query.per_page();
        let (len, series) = if query.q.is_empty() {
            let len = self.series_names.len();
            let start = query.start(len);
            let end = query.end(len);
            (
                len,
                self.series_names[start..end]
                    .iter()
                    .map(|&s| Cow::Borrowed(s))
                    .collect(),
            )
        } else {
            self.filter_series_page(query)
        };
        let max_page = len.div_ceil(per_page).saturating_sub(1);

        PaginatedSeries {
            current_page: query.page(),
            max_page,
            total_count: len,
            per_page,
            has_more: query.page() < max_page,
            series,
        }
    }

    fn filter_series_page(
        &'static self,
        query: &SeriesListQuery,
    ) -> (usize, Vec<Cow<'static, str>>) {
        let needle = query.q.as_bytes();
        let first = self
            .series_names
            .partition_point(|name| name.len() < needle.len());
        let per_page = query.per_page();
        let skip = query.page().saturating_mul(per_page);
        let finder = memchr::memmem::Finder::new(needle);
        let mut total = 0;
        let mut page = Vec::new();
        for &name in &self.series_names[first..] {
            if finder.find(name.as_bytes()).is_some() {
                if total >= skip && page.len() < per_page {
                    page.push(Cow::Borrowed(name));
                }
                total += 1;
            }
        }
        (total, page)
    }

    pub(crate) fn series_count(&self) -> DetailedSeriesCount {
        DetailedSeriesCount {
            total: self.counts.clone(),
            by_db: self.counts_by_db.clone(),
        }
    }

    pub(crate) fn indexes(&self) -> &[Index] {
        &self.indexes
    }

    pub(crate) fn series_info(&self, series: &SeriesName) -> Option<SeriesInfo> {
        self.resolve_series_info(series)
            .map(ResolvedSeriesInfo::into_info)
    }

    /// How a series' values combine over time, if it exists.
    pub fn accumulation(&self, series: &str) -> Option<Accumulation> {
        self.series(series).map(|series| series.accumulation)
    }

    pub fn catalog(&self) -> &TreeNode {
        &self.catalog
    }

    /// Today's id of a former one that doesn't answer, and what sets the two apart.
    pub(crate) fn changed(&self, former: &str) -> Option<&(&'a str, Arc<str>)> {
        self.changed.get(former)
    }

    /// The Catalog page's front.
    pub fn front(&self) -> &Catalog {
        &self.front
    }

    /// The Catalog page's sheets, in the front's order.
    pub fn sheets(&self) -> &[CatalogSheet] {
        &self.sheets
    }

    /// The series that answer `query` in words, best first. An id typed as it is, spaces or not, a former one too, is that
    /// series, one the Catalog leaves out as well.
    pub(crate) fn search(&self, query: &str, limit: usize) -> Found<'a> {
        self.ask(query, limit, false)
    }

    /// Those of them that are what was asked ([`Answer::full`]), or all of them when none is.
    pub(crate) fn search_fitting(&self, query: &str, limit: usize) -> Found<'a> {
        self.ask(query, limit, true)
    }

    fn ask(&self, query: &str, limit: usize, full: bool) -> Found<'a> {
        let id = query.trim().to_lowercase().replace([' ', '-'], "_");
        let itself = (self.by_series.get_key_value(&*id).map(|(&id, _)| id)).or_else(|| self.canonical(&id));
        self.search.ask(query, itself, limit, full)
    }

    pub(crate) fn lookup_entry(&self, series: &SeriesName, index: Index) -> SeriesEntryLookup<'a> {
        let Some(series) = self.series(series.as_str()) else {
            return SeriesEntryLookup::Missing;
        };

        match series.get(index).copied() {
            Some(entry) => SeriesEntryLookup::Found(entry),
            None => SeriesEntryLookup::Unsupported(series.indexes().collect()),
        }
    }
}

/// What [`SeriesRegistry::range`] answers, for every series under `node`.
#[cfg(feature = "full-api")]
fn collect_ranges<'a>(
    node: &TreeNode,
    by_series: &FxHashMap<&'a str, Series<'a>>,
    ranges: &mut FxHashMap<&'a str, [SeriesName; 2]>,
) {
    let TreeNode::Branch(branch) = node else {
        return;
    };
    let read_at = |blocks| {
        branch.children.values().filter_map(move |child| {
            let TreeNode::Leaf(leaf) = child else {
                return None;
            };
            let (&id, series) = by_series.get_key_value(leaf.leaf.name.as_str())?;
            let is_read_at = series.window().is_none() && series.period.is_some_and(|rule| rule.blocks == blocks);
            is_read_at.then_some((id, leaf.leaf.kind.as_str()))
        })
    };
    for (highest, kind) in read_at(Blocks::Highest) {
        let Some((lowest, _)) = read_at(Blocks::Lowest).find(|&(_, of)| of == kind) else {
            continue;
        };
        for (last, _) in read_at(Blocks::Last).filter(|&(_, of)| of == kind) {
            ranges.entry(last).or_insert_with(|| [highest.into(), lowest.into()]);
        }
    }
    for child in branch.children.values() {
        collect_ranges(child, by_series, ranges);
    }
}

#[derive(Default)]
struct Builder<'a> {
    by_series: FxHashMap<&'a str, Series<'a>>,
    /// The ids in the catalog: a plugin off it serves its own unlisted and uncounted.
    listed: FxHashSet<String>,
    counts: SeriesCount,
    counts_by_db: BTreeMap<String, SeriesCount>,
    /// Every visible vec, in composition order.
    registrations: Vec<Registration<'a>>,
    /// Every table on disk, by its region's name, `{series}/{index}`.
    tables: FxHashSet<String>,
}

#[derive(Default)]
struct Resolution<'a> {
    shared: Vec<SharedSeries>,
    /// Ids two plugins publish at the same index, each with the plugin serving it.
    collided: FxHashMap<&'a str, &'a str>,
    /// Plugins that lost an id: (id, plugin).
    excluded: FxHashSet<(&'a str, &'a str)>,
    value_type_conflicts: Vec<&'a str>,
}

/// Whether `pattern`, an id where `*` stands for anything, is the id `series`.
fn is_named(pattern: &str, series: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == series,
        Some((start, rest)) => series
            .strip_prefix(start)
            .is_some_and(|series| (0..=series.len()).any(|at| is_named(rest, &series[at..]))),
    }
}

/// A vec's value type as collisions compare it: its short name and whether it serves `null`.
fn value_type(vec: &dyn AnyExportableVec) -> (&'static str, bool) {
    (vec.value_type_name(), vec.nullable())
}

#[derive(Clone, Copy)]
struct Registration<'a> {
    available: bool,
    db: &'a str,
    vec: &'a dyn AnyExportableVec,
    index: Index,
}

impl<'a> Builder<'a> {
    fn push(&mut self, vec: &'a dyn AnyExportableVec, db: &'a str, available: bool) {
        let serialized_index = vec.index_type_name();
        let index = Index::try_from(serialized_index)
            .unwrap_or_else(|_| panic!("Unknown index type: {serialized_index}"));
        self.registrations.push(Registration {
            db,
            vec,
            index,
            available,
        });
    }

    /// One id may span plugins through different indexes (a height series and its date
    /// resolutions). Two plugins at the same index collide: a later plugin is judged against the
    /// plugins already accepted for that id, in composition order. With the same value type at
    /// every colliding index, its other indexes are added and the colliding ones stay with the
    /// earlier plugin; with another type, it loses the id entirely. Nullability is part of the
    /// type: short names erase `Option`, and a kept copy's catalog entry must say what is served.
    fn resolve(&mut self) -> Resolution<'a> {
        let mut seen = FxHashSet::default();
        let mut by_name: FxHashMap<&'a str, Vec<Registration<'a>>> = FxHashMap::default();
        for registration in std::mem::take(&mut self.registrations) {
            let name = registration.vec.name();
            debug_assert!(
                seen.insert((name, registration.index, registration.db)),
                "Duplicate series: {name} for index {:?}",
                registration.index
            );
            by_name.entry(name).or_default().push(registration);
        }
        let mut by_name = by_name.into_iter().collect::<Vec<_>>();
        by_name.sort_unstable_by_key(|&(name, _)| name);

        let mut resolution = Resolution::default();
        for (name, registrations) in by_name {
            let mut served: FxHashMap<Index, (&'static str, bool)> = FxHashMap::default();
            // The first plugin always serves: nothing collides with it.
            let served_by = registrations[0].db;
            let mut others = BTreeMap::new();
            // Each plugin's registrations are consecutive, in composition order.
            for own in registrations.chunk_by(|a, b| a.db == b.db) {
                let db = own[0].db;
                let mut collides = false;
                let mut matches = true;
                for registration in own {
                    if let Some(&served_type) = served.get(&registration.index) {
                        collides = true;
                        matches &= served_type == value_type(registration.vec);
                    }
                }
                if collides {
                    others.insert(db, matches);
                }
                if !matches {
                    resolution.excluded.insert((name, db));
                    continue;
                }
                for &registration in own {
                    if let hash_map::Entry::Vacant(entry) = served.entry(registration.index) {
                        entry.insert(value_type(registration.vec));
                        self.insert(registration);
                    }
                }
            }
            let mut value_types = served.values().map(|&(value_type, _)| value_type);
            if let Some(first) = value_types.next()
                && value_types.any(|value_type| value_type != first)
            {
                resolution.value_type_conflicts.push(name);
            }
            if !others.is_empty() {
                resolution.collided.insert(name, served_by);
                resolution.shared.push(SharedSeries {
                    name: name.to_string(),
                    served_by: served_by.to_string(),
                    also: others
                        .into_iter()
                        .map(|(db, matches)| (db.to_string(), matches))
                        .collect(),
                });
            }
        }
        resolution
    }

    fn insert(&mut self, registration: Registration<'a>) {
        let Registration { db, vec, index, available } = registration;
        let name = vec.name();
        let series = self.by_series.entry(name);
        // Counted once, in the first plugin publishing it.
        let first = matches!(series, hash_map::Entry::Vacant(_));
        series.or_default().insert(SeriesEntry {
            vec,
            index,
            available,
            null_rows: 0,
            is_mutable: vec.is_mutable(),
        });
        if !self.listed.contains(name) {
            return;
        }
        let is_lazy = !self.tables.contains(&vec_region_name(name, vec.index_type_name()));
        for counts in [&mut self.counts, self.counts_by_db.entry(db.to_string()).or_default()] {
            counts.distinct += usize::from(first);
            counts.total += 1;
            counts.lazy += usize::from(is_lazy);
            counts.stored += usize::from(!is_lazy);
        }
    }
}
