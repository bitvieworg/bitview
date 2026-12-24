//! Reading the registry for the search: who holds each word, who says each sentence, and what each word weighs.

use bitview_api::CatalogSheet;
use bitview_primitives::choices::{FIGURE, SHOWN, TIME, UNIT};
use rustc_hash::{FxHashMap, FxHashSet};

use super::{
    ASIDE, Entry, Figure, HAS, Held, Holding, LEAD, Listed, Mark, NAME, REST, SAYS, Search, Sentence,
    question::Written,
    words::{Period, abbreviated, asking, chosen_period, spelled, stem, window, words},
};

/// A word of the rest of a description, in how many figures say a word.
const RARE_IN_REST: f32 = 0.3;
/// A word that names or opens more than one figure in this many says nothing of whose a series is: "bitcoin".
const COMMON: usize = 10;

/// Where the series of one figure have each word, or each sentence.
type Marks = FxHashMap<u32, Vec<(u32, Mark)>>;

/// What is kept only while the registry is read.
struct Reader<'a> {
    search: Search<'a>,
    /// Each sentence read, by its text.
    sentences: FxHashMap<Box<str>, u32>,
    also: FxHashSet<&'static str>,
    /// How much we use each word, as it is written.
    uses: FxHashMap<String, u32>,
    ids: Vec<FxHashMap<u32, Mark>>,
    /// The words that name each series that is somebody's, with whether its id does.
    names: Vec<(u32, Vec<(u32, bool)>)>,
}

impl<'a> Search<'a> {
    /// Numbers the series as the Catalog has them. `asked` lists those asked for, a line a level, the most asked first.
    pub(in super::super) fn new<'t>(
        sheets: &[CatalogSheet],
        asked: &str,
        listed: impl Fn(&str) -> (&'a str, Listed<'t>),
    ) -> Self {
        let mut reader = Reader {
            search: Self {
                series: Vec::new(),
                numbers: FxHashMap::default(),
                figures: Vec::new(),
                places: FxHashMap::default(),
                held: Vec::new(),
                sentences: Vec::new(),
                marks: Vec::new(),
                written: Vec::new(),
                small: asking().map(stem).collect(),
                to: 0,
            },
            sentences: FxHashMap::default(),
            also: FxHashSet::default(),
            uses: FxHashMap::default(),
            ids: Vec::new(),
            names: Vec::new(),
        };
        let asked = shares(asked);
        for sheet in sheets {
            let whose = reader.whose(sheet);
            let choices = sheet.choices.iter().flat_map(|choice| choice.words.iter().map(move |word| (&*choice.name, word)));
            let periods: Vec<_> = choices.map(|(family, word)| chosen_period(word).filter(|_| family == TIME)).collect();
            for figure in sheet.groups.iter().flat_map(|group| &group.figures) {
                let series = figure.series.iter().map(|(id, own)| {
                    let whose = own.iter().flat_map(|&word| whose[usize::from(word)].iter().copied()).collect();
                    let period = own.iter().find_map(|&word| periods[usize::from(word)]);
                    let choices = own.iter().copied().filter(|&word| periods[usize::from(word)].is_none()).collect();
                    let (id, listed) = listed(id);
                    (id, listed, whose, period, choices)
                });
                reader.figure(&figure.name, series, &asked);
            }
        }
        reader.finish()
    }

    /// What needs every figure read first: how rare each word is, and what follows from it.
    fn weigh(&mut self, ids: &[FxHashMap<u32, Mark>]) {
        let count = self.figures.len() as f32;
        for held in &mut self.held {
            held.rarity = rarity(
                count,
                held.figures.iter().map(|holding| if holding.best.field > REST { 1.0 } else { RARE_IN_REST }).sum(),
            );
            if held.cost == 0.0 {
                held.cost = held.rarity;
            }
        }
        for (entry, id) in self.series.iter_mut().zip(ids) {
            entry.cost = id.iter().filter(|(_, mark)| mark.id == HAS).map(|(&word, _)| self.held[word as usize].cost).sum();
        }
        self.ask_for_the_plain();
        for figure in &mut self.figures {
            let entry = |series: u32| &self.series[series as usize];
            let series = figure.first..figure.first + figure.len;
            figure.name_cost = figure.name.iter().map(|&word| self.held[word as usize].cost).sum();
            figure.least_cost = series.clone().map(|series| entry(series).cost).fold(f32::MAX, f32::min);
            figure.most_asked = series.clone().map(|series| entry(series).asked).fold(0.0, f32::max);
            // (One a day before one a transaction.)
            let plain = |series: u32| (!entry(series).daily, entry(series).cost / 4.0 - 2.0 * entry(series).asked);
            let plainest = series.min_by(|&a, &b| {
                let ((a_block, a_cost), (b_block, b_cost)) = (plain(a), plain(b));
                (a_block.cmp(&b_block)).then(a_cost.total_cmp(&b_cost)).then(entry(a).id.len().cmp(&entry(b).id.len()))
            });
            figure.plainest = plainest.expect("a figure has a series");
        }
    }

    /// A plain series is asked for as often as its own windows, totals and dollars: `net_realized_pnl` as
    /// `net_realized_pnl_sum_24h`.
    fn ask_for_the_plain(&mut self) {
        for at in 0..self.series.len() {
            let (mut id, asked) = (self.series[at].id, self.series[at].asked);
            while let Some(plain) = plainer(id) {
                id = plain;
                if let Some(&plain) = self.numbers.get(id) {
                    let plain = &mut self.series[plain as usize];
                    plain.asked = plain.asked.max(asked);
                }
            }
        }
    }

    /// How the last figure read, of `len` series, holds a word or a sentence.
    fn holding_of(&mut self, figure: u32, len: u32, marks: Vec<(u32, Mark)>) -> Holding {
        let first = marks[0].1;
        let alike = marks.len() == len as usize && marks.iter().all(|(_, mark)| *mark == first);
        let best = marks.iter().fold(Mark::default(), |best, (_, mark)| best.or(*mark));
        let start = self.marks.len() as u32;
        if !alike {
            let first = self.series.len() as u32 - len;
            let at = |series| u16::try_from(series - first).expect("a figure has fewer than 65,536 series");
            self.marks.extend(marks.into_iter().map(|(series, mark)| (at(series), mark)));
        }
        Holding { figure, best, alike: alike.then_some(first), marks: (start, self.marks.len() as u32) }
    }

    fn place(&mut self, word: &str) -> u32 {
        if let Some(&place) = self.places.get(word) {
            return place;
        }
        let place = self.held.len() as u32;
        self.places.insert(word.into(), place);
        // A window or a level is always a choice, however many figures have it; the day is the plain one, and a percentile
        // plainer than none. Any other word costs what it is rare, known once every figure is read (0 until then).
        let letters = word.trim_start_matches(|c: char| c.is_ascii_digit()).trim_end_matches(|c: char| c.is_ascii_digit());
        let cost = match letters {
            _ if word == "24h" => 0.1,
            "p" if word.starts_with('p') => 4.0,
            _ if letters.len() < 2 && letters.len() < word.len() => 1.5,
            _ => 0.0,
        };
        self.held.push(Held { cost, ..Held::default() });
        place
    }

    /// The places of a text's words, each once.
    fn places_of(&mut self, words: &[String]) -> Vec<u32> {
        let mut places: Vec<_> = words.iter().map(|word| self.place(word)).collect();
        places.sort_unstable();
        places.dedup();
        places
    }

    /// An id's words, those its abbreviations stand for and those two of its parts make together; and its own in their order.
    fn id_words(&mut self, id: &str) -> (FxHashMap<u32, Mark>, Box<[u32]>) {
        let parts: Vec<&str> = id.split('_').collect();
        let has_digit = |part: &&str| part.contains(|c: char| c.is_ascii_digit());
        let mut words = FxHashMap::<u32, Mark>::default();
        let mut run = Vec::with_capacity(parts.len());
        let mut say = |place: u32, id: u8| {
            let mark = words.entry(place).or_default();
            *mark = mark.or(Mark::new(NAME, id));
        };
        for (at, part) in parts.iter().enumerate() {
            let sized = at > 0 && has_digit(&parts[at - 1]);
            let plain = window(part).filter(|_| has_digit(part)).unwrap_or_else(|| stem(spelled(part, sized)));
            let stands_for = abbreviated(part);
            let place = self.place(&plain);
            run.push(place);
            say(place, if stands_for.is_empty() { HAS } else { SAYS });
            for (at, word) in stands_for.iter().enumerate() {
                say(self.place(&stem(word)), if at == 0 { HAS } else { SAYS });
            }
            if at > 0 && !has_digit(part) && !has_digit(&parts[at - 1]) {
                say(self.place(&stem(&format!("{}{part}", parts[at - 1]))), 0);
            }
        }
        // A band is known by where it starts: "over 10 years" is nearer 10 to 12 than 8 to 10.
        if let Some(to) = parts.iter().position(|part| *part == "to")
            && let Some(end) = parts.get(to + 1).filter(|end| has_digit(end))
        {
            let place = self.place(&window(end).unwrap_or_else(|| (*end).to_owned()));
            words.insert(place, Mark::new(REST, SAYS));
        }
        (words, run.into())
    }
}

impl<'a> Reader<'a> {
    /// The words by which each choice of a sheet says whose a series is: none if its family is the time, the statistic, the
    /// unit or the measure, or it is everybody ("all of them").
    fn whose(&mut self, sheet: &CatalogSheet) -> Vec<Vec<u32>> {
        let choices = sheet.choices.iter().flat_map(|choice| choice.words.iter().map(move |word| (&*choice.name, word)));
        choices
            .map(|(family, word)| {
                let mut said = words(word);
                said.retain(|word| ![TIME, FIGURE, UNIT, SHOWN].contains(&family) && !self.search.small.contains(word));
                self.search.places_of(&said)
            })
            .collect()
    }

    fn figure<'t>(
        &mut self,
        name: &str,
        series: impl Iterator<Item = (&'a str, Listed<'t>, Vec<u32>, Option<Period>, Box<[u16]>)>,
        asked: &FxHashMap<&str, f32>,
    ) {
        let named = self.search.places_of(&words(name));
        let (figure, first) = (self.search.figures.len() as u32, self.search.series.len() as u32);
        let (mut held, mut said) = (Marks::default(), Marks::default());
        let mut plain = FxHashSet::default();
        let mut kinds = Vec::new();
        for (id, listed, whose, period, choices) in series {
            let number = self.search.series.len() as u32;
            let mut words = self.series(&listed, number, &mut said);
            for &place in &named {
                place_at(&mut words, place, NAME);
            }
            // (An id's own say on a word is the last: the end of a band counts less than its text makes it.)
            let (id_words, run) = self.search.id_words(id);
            words.extend(&id_words);
            let names = words.iter().filter(|(_, mark)| mark.field >= ASIDE).map(|(&word, mark)| (word, mark.id > 0));
            if whose.is_empty() {
                plain.extend(names.map(|(word, _)| word));
            } else {
                self.names.push((number, names.collect()));
            }
            if number == first {
                self.count_uses(name, id, listed.description);
            }
            for (word, mark) in words {
                held.entry(word).or_default().push((number, mark));
            }
            if !kinds.contains(&listed.value_type) {
                kinds.push(listed.value_type);
            }
            self.ids.push(id_words);
            self.search.numbers.insert(id, number);
            self.search.series.push(Entry {
                id,
                run,
                figure,
                cost: 0.0,
                asked: asked.get(id).copied().unwrap_or(0.0),
                value_type: listed.value_type,
                daily: listed.daily,
                whose,
                period,
                choices,
            });
        }
        // (Where all are somebody's, the figure's name says whose, not theirs: "pool".)
        for (_, names) in self.names.iter_mut().rev().take_while(|(number, _)| *number >= first) {
            if plain.is_empty() {
                names.retain(|(_, says_id)| !says_id);
                names.extend(named.iter().map(|&word| (word, true)));
            } else {
                names.retain(|(word, _)| !plain.contains(word));
            }
        }
        let len = self.search.series.len() as u32 - first;
        for (word, marks) in held {
            let holding = self.search.holding_of(figure, len, marks);
            self.search.held[word as usize].figures.push(holding);
        }
        for (sentence, marks) in said {
            let holding = self.search.holding_of(figure, len, marks);
            self.search.sentences[sentence as usize].figures.push(holding);
        }
        self.search.figures.push(Figure {
            first,
            len,
            name: named.into(),
            name_cost: 0.0,
            kinds,
            least_cost: 0.0,
            most_asked: 0.0,
            plainest: first,
        });
    }

    /// The words of a series' texts, and in `said` its sentences.
    fn series(&mut self, listed: &Listed, number: u32, said: &mut Marks) -> FxHashMap<u32, Mark> {
        let (lead, rest) = listed.description.split_once("\n\n").unwrap_or((listed.description, ""));
        let mut held = FxHashMap::default();
        // (What `also` says stands in the rest too: read again, it adds nothing. Its second paragraph is what a series isn't.)
        let also = listed.also.iter().flat_map(|text| text.split("\n\n").zip([NAME, ASIDE]));
        let texts = [(lead, true, LEAD)].into_iter().chain(also.map(|(text, field)| (text, true, field)));
        for (text, colons, field) in texts.chain([(rest, false, REST)]) {
            for text in sentences(text, colons) {
                let sentence = self.sentence(text);
                for &word in &self.search.sentences[sentence as usize].words {
                    place_at(&mut held, word, field);
                }
                let tellers = said.entry(sentence).or_default();
                match tellers.last_mut() {
                    Some((teller, mark)) if *teller == number => *mark = mark.or(Mark::new(field, 0)),
                    _ => tellers.push((number, Mark::new(field, 0))),
                }
            }
        }
        for &text in listed.also {
            if self.also.insert(text) {
                for word in letters(&prose(text)) {
                    *self.uses.entry(word).or_default() += 3;
                }
            }
        }
        held
    }

    fn sentence(&mut self, text: &str) -> u32 {
        if let Some(&number) = self.sentences.get(text) {
            return number;
        }
        let number = self.search.sentences.len() as u32;
        let words = words(&prose(text));
        let run = words.iter().map(|word| self.search.place(word)).collect();
        let held = self.search.places_of(&words);
        for &word in &held {
            self.search.held[word as usize].sentences.push(number);
        }
        self.search.sentences.push(Sentence { words: held.into(), run, figures: Vec::new() });
        self.sentences.insert(text.into(), number);
        number
    }

    /// Counts the words of a figure as we write them: three times where it is named, once in the rest.
    fn count_uses(&mut self, name: &str, id: &str, description: &str) {
        let (lead, rest) = description.split_once("\n\n").unwrap_or((description, ""));
        let near: FxHashSet<String> = [name, id, lead].into_iter().flat_map(letters).collect();
        for word in letters(rest).collect::<FxHashSet<_>>().difference(&near) {
            *self.uses.entry(word.clone()).or_default() += 1;
        }
        for word in near {
            *self.uses.entry(word).or_default() += 3;
        }
    }

    fn finish(self) -> Search<'a> {
        let Self { mut search, uses, ids, names, .. } = self;
        // (`lth`, "whales": what names a series of somebody's and none of everybody's in its figure says whose, as its choice does.)
        let near = search.held.iter().map(|held| held.figures.iter().filter(|holding| holding.best.field > REST).count());
        let rare: Vec<bool> = near.map(|figures| figures * COMMON < search.figures.len()).collect();
        for (number, names) in names {
            let names = names.into_iter().filter(|&(word, says_id)| says_id || rare[word as usize]);
            search.series[number as usize].whose.extend(names.map(|(word, _)| word));
        }
        let asks = asking().map(|word| Written { word: word.into(), uses: 300, asks: true });
        search.written = (uses.into_iter())
            .filter(|(word, _)| !asking().any(|small| small == word))
            .map(|(word, uses)| Written { word: word.into(), uses, asks: false })
            .chain(asks)
            .collect();
        search.written.sort_unstable_by(|a, b| a.word.cmp(&b.word));
        search.to = search.place("to");
        search.weigh(&ids);
        search
    }
}

/// How often each series of a list of the most asked is asked for, 0 to 1: how far up it stands.
fn shares(asked: &str) -> FxHashMap<&str, f32> {
    let levels: Vec<Vec<&str>> =
        asked.lines().filter(|line| !line.starts_with('#')).map(|line| line.split_whitespace().collect()).collect();
    let up = |level: usize, at: usize, of: usize| 1.0 - (level as f32 + at as f32 / of as f32) / levels.len() as f32;
    (levels.iter().enumerate())
        .flat_map(|(level, ids)| ids.iter().enumerate().map(move |(at, id)| (*id, up(level, at, ids.len()))))
        .collect()
}

/// How much a word tells, by how many of `count` figures say it.
pub(super) fn rarity(count: f32, figures: f32) -> f32 {
    (1.0 + (count - figures + 0.5) / (figures + 0.5)).ln()
}

/// `id` without the window, the total, the share or the unit it ends with.
fn plainer(id: &str) -> Option<&str> {
    if let Some(plain) = ["_usd", "_share", "_cumulative"].iter().find_map(|end| id.strip_suffix(end)) {
        return Some(plain);
    }
    let plain = ["_24h", "_1w", "_1m", "_1y"].iter().find_map(|window| id.strip_suffix(window))?;
    Some(["_sum", "_avg", "_delta"].iter().find_map(|way| plain.strip_suffix(way)).unwrap_or(plain))
}

/// A text without the formulas and requests it gives: the ids in them are other series'.
fn prose(text: &str) -> String {
    let code = |(at, part): &(usize, &str)| at % 2 == 1 && part.contains(['(', '?']);
    text.split('`').enumerate().filter(|part| !code(part)).map(|(_, part)| part).collect()
}

/// The words of three letters or more in a text, as they are written.
fn letters(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_ascii_alphabetic()).filter(|word| word.len() > 2).map(str::to_lowercase)
}

/// Notes that a series has `word` in `field`.
fn place_at(held: &mut FxHashMap<u32, Mark>, word: u32, field: u8) {
    let mark = held.entry(word).or_default();
    *mark = mark.or(Mark::new(field, 0));
}

/// A text's sentences, and with `colons` what stands before one by itself: a name and what it means.
fn sentences(text: &str, colons: bool) -> impl Iterator<Item = &str> {
    let mut ended = false;
    text.split(move |c: char| {
        let boundary = ended && c.is_whitespace();
        ended = matches!(c, '.' | '!' | '?') || colons && c == ':';
        boundary
    })
    .map(str::trim)
    .filter(|sentence| !sentence.is_empty())
}
