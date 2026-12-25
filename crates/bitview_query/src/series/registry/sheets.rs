use std::{borrow::Cow, collections::BTreeMap};

use bitview_api::{Catalog, CatalogChoice, CatalogCover, CatalogGroup, CatalogFigure, CatalogSheet};
use bitview_catalog::{Group, Sheet, TreeNode};
use bitview_primitives::{Accumulation, Index, Date, ONE_DAY_IN_SEC, Timestamp, choices::{FIGURE, SHOWN, TIME, UNIT, YEAR}};
use bitview_traversable::{Fragment, IndexMap, MetadataFragment, Statistic, Window, sentences, split_metadata};
use rustc_hash::{FxHashMap, FxHashSet};

use super::series::Series;

/// The sheets, in their order: name, and the series that stands for each on the front.
const SHEETS: [(&str, &str); 7] = [
    ("Price", "price"),
    ("Coins", "circulating_supply"),
    ("Fees", "fees_sum_24h_usd"),
    ("Transactions", "tx_count_sum_24h"),
    ("Addresses", "funded_address_count"),
    ("Mining", "coinbase_sum_24h_usd"),
    ("Holders", "age_over_6m_supply_share"),
];

/// What a figure's name ends with, and its sentence opens with, on these sheets where another has the same name, for the
/// part of it they show. The first gives way to every sheet but the second.
const PARTS: [(Sheet, &str); 2] = [(Sheet::Holders, "by holders"), (Sheet::Addresses, "by balance")];

/// The series asked for most, by the servers' totals, and the first of each figure that has none of them: a line is one
/// level, each asked about half as often as the one before. A figure stands in its group where its most asked series does,
/// one that isn't here after them, where the tree has it. Written by a script, by hand before a release.
pub(super) const ASKED: &str = include_str!("asked.txt");

/// How long before a year begins its coins are listed, empty until then: the list is made as the server starts, and one started
/// in December has the new year's at midnight.
const YEAR_AHEAD: u32 = 31 * ONE_DAY_IN_SEC;

/// The families that say what a number is of its figure, not whose or which part, after every other: what is shown, which
/// figure of its blocks, over what time and in what. A figure opens on its whole, which has no word of the others.
const OF_THE_WHOLE: [&str; 4] = [SHOWN, FIGURE, TIME, UNIT];

/// One word a series is told apart by.
#[derive(Clone)]
struct Word {
    /// What it's a choice of.
    of: &'static str,
    /// Its place among the words that have an order of their own; the others keep the tree's.
    rank: u32,
    text: Cow<'static, str>,
    /// Whether a figure opens on it as on the whole ([`Fragment::Choice`]).
    opens: bool,
}

impl Word {
    fn new(of: &'static str, rank: u32, text: impl Into<Cow<'static, str>>) -> Self {
        Self { of, rank, text: text.into(), opens: false }
    }
}

/// Where the Catalog shows a series and what it calls it, all from the marks and sentences on its path: series whose own
/// sentence opens the same are one figure, and the rest of what those say is what they are a choice of.
#[derive(Default)]
pub(super) struct Placed {
    sheet: Option<Sheet>,
    /// Whether a field says the sheet, not its plugin alone.
    marked: bool,
    group: Option<Group>,
    /// Whether another series has its numbers, and is shown for both.
    twin: bool,
    name: Option<String>,
    /// What the sentence that names it says after the name.
    says: String,
    choices: Vec<Word>,
}

impl Placed {
    pub(super) fn new(fragments: &[MetadataFragment]) -> Self {
        let metadata = split_metadata(fragments);
        let mut placed = Self {
            sheet: metadata.sheet,
            // (The plugin's own comes first.)
            marked: fragments.iter().filter(|fragment| matches!(fragment, MetadataFragment::Sheet(_))).count() > 1,
            group: metadata.group,
            twin: metadata.twin,
            ..Self::default()
        };
        // The sentence nearest it that says more than a choice's words.
        let named = sentences(&metadata.description).iter().rev().find_map(|sentence| {
            let said: Vec<_> = (sentence.iter())
                .filter(|part| !matches!(part, Fragment::Choice { word, .. } if !word.is_empty()))
                .filter_map(|part| part.lead())
                .collect();
            (!said.is_empty()).then(|| said.join(" "))
        });
        if let Some(said) = named {
            placed.named(&said);
        }
        for fragment in metadata.description.iter().rev() {
            if let &Fragment::Choice { of, word, lead, opens } = fragment {
                let text = if word.is_empty() { uncapitalized(opening(lead).0) } else { word.into() };
                // (A figure isn't a choice of itself.)
                if placed.name.as_deref().is_none_or(|name| !name.eq_ignore_ascii_case(&text)) {
                    placed.choices.push(Word { opens, ..Word::new(of, 0, text) });
                }
            }
        }
        // The chain's columns are one figure a sheet, each told by its name.
        if let (Some(Group::OneByOne), Some(sheet)) = (placed.group, placed.sheet)
            && let Some(column) = placed.name.take()
        {
            let on = SHEETS[sheet as usize].0.to_lowercase();
            placed.name = Some(format!("Raw data on {on}"));
            placed.says = format!("What the chain itself says about {on}, one column each.");
            placed.choices.push(Word { opens: true, ..Word::new("Column", 0, column) });
        }
        placed
    }

    fn named(&mut self, text: &str) {
        let (name, says) = opening(text);
        (self.name, self.says) = (Some(capitalized(name)), capitalized(says));
    }

    /// How strongly its plugin asks for a series others publish too: nothing without a sheet and a name there, or as a
    /// twin, then the chain's columns one by one, then the sheet of the whole plugin, then one said on a field for it.
    pub(super) fn claim(&self) -> u8 {
        match self.group {
            _ if self.twin || self.sheet.is_none() || self.name.is_none() => 0,
            Some(Group::OneByOne) => 1,
            _ => 2 + u8::from(self.marked),
        }
    }
}

/// (A sentence its choice opens, "At 5%, the rarity band as a price", names its figure from the middle.)
fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

/// A name or a sentence as one that something stands before: "realized price", "a day's peak regret", "CVDD".
fn uncapitalized(name: &str) -> Cow<'_, str> {
    let mut letters = name.chars();
    match (letters.next(), letters.as_str()) {
        (Some(first), rest) if rest.starts_with(|next: char| next.is_lowercase() || next == ' ') => {
            first.to_lowercase().chain(rest.chars()).collect::<String>().into()
        }
        _ => name.into(),
    }
}

/// The short name a sentence opens with, what stands before its first colon or full stop, and the sentence after it.
fn opening(text: &str) -> (&str, &str) {
    let end = [": ", ". "].iter().filter_map(|mark| text.find(mark)).min().unwrap_or(text.len());
    let says = text[end..].trim_start_matches([':', '.', ' ']);
    let says = says.find(". ").map_or(says, |end| &says[..=end]);
    (text[..end].trim_end_matches(['.', ':']), says)
}

/// The words a series' marks give it: which figure of its blocks each value is, over what time, and in what.
fn own_words(series: &Series) -> impl Iterator<Item = Word> {
    let shown = (value_type(series) == "Boolean").then(|| (u32::MAX, "yes or no".into()));
    let figure = series.statistic.and_then(|statistic| Some(match statistic {
        Statistic::Average => (0, Cow::from("average")),
        Statistic::Median => (1, "median".into()),
        Statistic::Lowest => (2, "lowest".into()),
        Statistic::Percentile(percent) => (2 + u32::from(percent), format!("{percent}% at or below").into()),
        Statistic::Highest => (u32::MAX, "highest".into()),
        // (Said by the field's own `choice`.)
        Statistic::Change | Statistic::Said(_) => return None,
    }));
    let time = match (series.window, series.accumulation) {
        _ if series.indexes().eq([Index::TxIndex]) => Some((u32::MAX, "one transaction".into())),
        (Some(Window::Days(days)), _) => Some((days.into(), length(days))),
        (Some(Window::Chain), _) | (None, Accumulation::Cumulative) => Some((u32::MAX - 2, "since 2009".into())),
        (None, Accumulation::Flow) => Some((u32::MAX - 1, "one block".into())),
        _ => None,
    };
    let unit = match value_type(series) {
        "Bitcoin" => Some((0, "bitcoin".into())),
        "Sats" => Some((1, "sats".into())),
        "Dollars" => Some((2, "dollars".into())),
        "Percent" => Some((3, "percent".into())),
        _ => None,
    };
    [(SHOWN, shown), (FIGURE, figure), (TIME, time), (UNIT, unit)]
        .into_iter()
        .filter_map(|(of, word)| word.map(|(rank, word)| Word::new(of, rank, word)))
}

/// A number of days as people say it: "a week", "2 years".
fn length(days: u16) -> Cow<'static, str> {
    match days {
        1 => "a day".into(),
        7 => "a week".into(),
        30 => "a month".into(),
        365 => "a year".into(),
        1400 => "200 weeks".into(),
        _ if days.is_multiple_of(365) => format!("{} years", days / 365).into(),
        _ if days.is_multiple_of(30) => format!("{} months", days / 30).into(),
        _ => format!("{days} days").into(),
    }
}

fn value_type(series: &Series) -> &'static str {
    series.first().map_or("", |entry| entry.vec.value_type_name())
}

struct Number<'a> {
    id: &'a str,
    series: &'a Series<'a>,
    group: Option<Group>,
    says: String,
    words: Vec<Word>,
}

/// The Catalog's front and its sheets, every listed series once, where the tree has it first, but twins and the years to
/// come; and what the marks on the fields leave wrong with them.
pub(super) fn sheets(
    catalog: &TreeNode,
    by_series: &FxHashMap<&str, Series<'_>>,
    mut placed: BTreeMap<&str, Placed>,
) -> (Catalog, Vec<CatalogSheet>, Vec<String>) {
    // Ours in their order, then each plugin that names no sheet, under its own name. Figures are in the tree's order.
    let mut by_sheet: BTreeMap<(usize, &str), IndexMap<String, Vec<Number>>> = BTreeMap::new();
    let mut seen = FxHashSet::default();
    let newest_year = Date::from(Timestamp::new(*Timestamp::now() + YEAR_AHEAD)).year().to_string();
    let TreeNode::Branch(root) = catalog else {
        unreachable!("the catalog is a branch");
    };
    for (plugin, node) in &root.children {
        node.for_each_leaf(&mut |leaf| {
            let (&id, series) = by_series.get_key_value(leaf.leaf.name.as_str()).expect("a listed series is served");
            if !seen.insert(id) {
                return;
            }
            let Placed { sheet, group, twin, name, says, choices, .. } = placed.remove(id).unwrap_or_default();
            if twin || choices.iter().any(|word| word.of == YEAR && *word.text > *newest_year) {
                return;
            }
            let sheet = sheet.map_or((SHEETS.len(), plugin.as_str()), |sheet| (sheet as usize, SHEETS[sheet as usize].0));
            // (A word both say, a value "in dollars", is the series' once.)
            let mut words: Vec<Word> = own_words(series).collect();
            for word in choices {
                if !words.iter().any(|known| (known.of, &known.text) == (word.of, &word.text)) {
                    words.push(word);
                }
            }
            by_sheet
                .entry(sheet)
                .or_default()
                .entry(name.unwrap_or_else(|| id.to_owned()))
                .or_default()
                .push(Number { id, series, group, says, words });
        });
    }

    let mut on = FxHashMap::<String, Vec<usize>>::default();
    for (&(rank, _), figures) in &by_sheet {
        for name in figures.keys() {
            on.entry(name.clone()).or_default().push(rank);
        }
    }
    let part = |rank: usize, name: &str| {
        let own = PARTS.iter().position(|&(sheet, _)| sheet as usize == rank)?;
        let later = |other| PARTS[own + 1..].iter().any(|&(sheet, _)| sheet as usize == other);
        on[name].iter().any(|&other| other != rank && !later(other)).then_some(PARTS[own].1)
    };

    let asked = || (ASKED.lines().filter(|line| !line.starts_with('#'))).flat_map(str::split_whitespace);
    let unknown = asked().filter(|id| !by_series.contains_key(id));
    let mut faults = unknown.map(|id| format!("asked.txt: no series {id}")).collect::<Vec<_>>();
    let asked = asked().enumerate().map(|(place, id)| (id, place)).collect();
    let mut covers = Vec::new();
    let mut sheets = Vec::new();
    for (rank, (name, face)) in SHEETS.iter().enumerate() {
        if !by_sheet.contains_key(&(rank, *name)) {
            faults.push(format!("{name}: an empty sheet"));
        }
        if !by_series.contains_key(face) {
            faults.push(format!("{name}: no series {face} to stand for it"));
        }
    }
    for ((rank, name), figures) in by_sheet {
        if rank == SHEETS.len() {
            assert!(
                !SHEETS.iter().any(|(sheet, _)| sheet.eq_ignore_ascii_case(name)),
                "plugin {name} has series on no sheet, and its id is a sheet's name: `#[plugin(sheet = ..)]`, or another id"
            );
            faults.push(format!("{name}: a plugin on no sheet (`#[plugin(sheet = ..)]`)"));
        }
        let count = figures.values().map(Vec::len).sum();
        let face = (SHEETS.get(rank).map(|&(_, face)| face).filter(|face| by_series.contains_key(face)))
            .unwrap_or_else(|| figures.values().next().expect("a sheet has a figure")[0].id);
        covers.push(CatalogCover {
            name: name.to_owned().into(),
            count,
            face: face.to_owned().into(),
        });
        sheets.push(sheet(name, figures, |figure| part(rank, figure), &asked, &mut faults));
    }
    let front = Catalog {
        count: covers.iter().map(|cover| cover.count).sum(),
        sheets: covers,
    };
    (front, sheets, faults)
}

fn sheet(
    name: &str,
    figures: IndexMap<String, Vec<Number>>,
    part: impl Fn(&str) -> Option<&'static str>,
    asked: &FxHashMap<&str, usize>,
    faults: &mut Vec<String>,
) -> CatalogSheet {
    // Whose first, then what of the whole: a figure's series follow the same order, so its whole is first.
    let mut families: IndexMap<&'static str, Vec<(u32, Cow<'static, str>)>> = IndexMap::new();
    for word in figures.values().flatten().flat_map(|number| &number.words) {
        let words = families.entry(word.of).or_default();
        if !words.iter().any(|(_, known)| *known == word.text) {
            words.push((word.rank, word.text.clone()));
        }
    }
    families.sort_by_key(|of, _| OF_THE_WHOLE.iter().position(|last| last == of).map_or(0, |place| place + 1));
    let mut places = FxHashMap::default();
    for (family, (&of, words)) in families.iter_mut().enumerate() {
        words.sort_by_key(|&(rank, _)| rank);
        for (_, word) in words.iter() {
            places.insert((of, word.clone()), (family, places.len() as u16));
        }
    }

    let mut groups: BTreeMap<Option<Group>, Vec<(usize, CatalogFigure)>> = BTreeMap::new();
    for (figure, numbers) in figures {
        let mut numbers: Vec<_> = numbers
            .into_iter()
            .map(|number| {
                let mut words: Vec<(usize, u16)> =
                    number.words.iter().map(|word| places[&(word.of, word.text.clone())]).collect();
                words.sort_unstable();
                (number, words)
            })
            .collect();
        // The thing itself before its share or change; then the whole and the part a figure opens on without one, before the
        // other parts; then in bitcoin before dollars, the whole before that part, and the order of the words.
        numbers.sort_by_cached_key(|(number, words)| {
            let place = |of| number.words.iter().find(|word| word.of == of && !word.opens).map_or(0, |word| places[&(of, word.text.clone())].1 + 1);
            let parts = number.words.iter().filter(|word| !OF_THE_WHOLE.contains(&word.of));
            let (opens, others): (Vec<_>, Vec<_>) = parts.partition(|word| word.opens);
            let mut key = vec![0; families.len()];
            for &(family, place) in words {
                key[family] = place + 1;
            }
            (place(SHOWN), others.len(), place(UNIT), opens.len(), key)
        });
        let first = &numbers[0].0;
        let shared: Vec<u16> = (numbers[0].1.iter())
            .filter(|word| numbers.iter().all(|(_, words)| words.contains(word)))
            .map(|&(_, place)| place)
            .collect();
        for word in first.words.iter().filter(|word| !word.opens && !OF_THE_WHOLE.contains(&word.of)) {
            if !shared.contains(&places[&(word.of, word.text.clone())].1) {
                faults.push(format!(
                    "{name}, {figure}: opens on \"{}\", with nothing for the whole (\"{}\": `opens = field` on its struct)",
                    word.text, word.of
                ));
            }
        }
        if first.group.is_none() {
            faults.push(format!("{name}, {figure}: in no group (`group = ..`, `First` for what a sheet begins with)"));
        }
        let mut name = figure;
        let mut says = numbers.iter().map(|(number, _)| &number.says).find(|says| !says.is_empty()).cloned().unwrap_or_default();
        if let Some(part) = part(&name) {
            says = format!("{}, {}", capitalized(part), uncapitalized(&says));
            name = format!("{name}, {part}");
        }
        let asked = numbers.iter().filter_map(|(number, _)| asked.get(number.id)).min().copied();
        let made = CatalogFigure {
            name,
            description: says,
            dated: first.series.indexes().any(|index| index.calendar().is_some()),
            series: (numbers.iter())
                .map(|(number, words)| {
                    let own = words.iter().map(|&(_, place)| place).filter(|place| !shared.contains(place));
                    (number.id.to_owned(), own.collect())
                })
                .collect(),
            shared,
        };
        groups.entry(first.group).or_default().push((asked.unwrap_or(usize::MAX), made));
    }

    CatalogSheet {
        name: name.to_owned().into(),
        choices: families
            .into_iter()
            .map(|(name, words)| CatalogChoice {
                name: name.into(),
                words: words.into_iter().map(|(_, word)| word).collect(),
            })
            .collect(),
        groups: groups
            .into_iter()
            .map(|(group, mut figures)| {
                figures.sort_by_key(|&(asked, _)| asked);
                CatalogGroup {
                    name: group.map_or("", Group::words).into(),
                    figures: figures.into_iter().map(|(_, figure)| figure).collect(),
                }
            })
            .collect(),
    }
}
