//! The search: the figures that hold the words asked for, then the one series of each that says them best.
//!
//! A series' score is a sum of shares, so no weight depends on how long a question is: how much of the question it answers,
//! how much of its name was asked for, how often it is asked for, whether it is the kind of number asked for, and whether the
//! words stand together in one sentence. The most a figure's series can score is known before they are read, so most never are.

mod index;
mod question;
mod words;

use rustc_hash::{FxHashMap, FxHashSet};

use question::{Asked, Question, Written, asks_for_no_number};
use words::Period;

/// What a word is worth where it stands: in the rest of a description; in its first paragraph; where an `also` says what a
/// series isn't, which is looked for like a name and proves nothing; in a name, an id or an `also`.
const FIELD: [f32; 5] = [0.0, 0.5, 0.85, 1.0, 1.0];
const REST: u8 = 1;
const LEAD: u8 = 2;
const ASIDE: u8 = 3;
const NAME: u8 = 4;
/// How much of its name was asked for.
const NAMED: f32 = 0.3;
/// How often it is asked for.
const ASKED: f32 = 0.25;
/// The kind of number asked for.
const KIND: f32 = 0.2;
/// The words of the question together: in one sentence, in its order, or over a period where it asks for one; in any order, where
/// a series is named; in the rest.
const TOGETHER: [f32; 4] = [0.0, 0.1, 0.2, 0.5];
const IN_ORDER: u8 = 3;
const NAMED_TOGETHER: u8 = 2;
/// The question in its order in an id, above any sentence.
const IN_ID: f32 = 0.1;
/// Somebody's (a band, a pool, long-term holders) when nobody asked whose.
const UNASKED_WHOSE: f32 = 0.25;
/// No value a day: one a transaction, one an output. Or none over the period asked for.
const NOT_DAILY: f32 = 0.3;
/// Two scores this near are the same: the shorter id comes first.
const SAME: f32 = 0.005;
/// The least of a question an answer meets, unless the question says its figure's whole name.
const LEAST: f32 = 0.4;

/// What a series brings to the search.
pub(super) struct Listed<'a> {
    pub(super) description: &'a str,
    pub(super) also: &'a [&'static str],
    pub(super) value_type: &'static str,
    pub(super) daily: bool,
}

/// What a search found.
#[derive(Default)]
pub struct Found<'a> {
    /// Best first.
    pub series: Vec<Answer<'a>>,
    /// The question it searched for, where a word that nothing holds was read as another.
    pub searched_for: Option<String>,
    /// Whether it asks for the past: a series can be what was asked, its latest value isn't.
    pub dated: bool,
}

/// A series found.
pub struct Answer<'a> {
    pub id: &'a str,
    /// How much of the question it says, 0 to 1: a word in the rest of its description alone counts half, one that nothing of
    /// ours holds counts as not said.
    pub met: f32,
    /// Whether it is what was asked: its name and its id say every word, or one sentence that tells what it is does. Never when
    /// a word was guessed or turns the question round ("not"). "Bitcoin" goes without saying.
    pub full: bool,
}

pub(super) struct Search<'a> {
    series: Vec<Entry<'a>>,
    numbers: FxHashMap<&'a str, u32>,
    figures: Vec<Figure>,
    /// Each word's place in `held`.
    places: FxHashMap<Box<str>, u32>,
    held: Vec<Held>,
    sentences: Vec<Sentence>,
    /// Where the series of a figure differ in a word or a sentence: a series, by its place in the figure, and its [`Mark`].
    marks: Vec<(u16, Mark)>,
    /// The words as we write them, by spelling: what a typing error is read against.
    written: Vec<Written>,
    /// The words that ask rather than say, as they are compared.
    small: FxHashSet<String>,
    /// What stands before the end of a band in an id.
    to: u32,
}

struct Entry<'a> {
    id: &'a str,
    /// Its words, in their order.
    run: Box<[u32]>,
    figure: u32,
    /// What its id costs, word by word, when nobody asks for them.
    cost: f32,
    asked: f32,
    value_type: &'static str,
    daily: bool,
    /// The words that say whose it is, empty when it is everybody's.
    whose: Vec<u32>,
    /// The period its values are taken over, and what else it is a choice of, by its sheet's words.
    period: Option<Period>,
    choices: Box<[u16]>,
}

struct Figure {
    /// Its series, by number: `first..first + len`.
    first: u32,
    len: u32,
    name: Box<[u32]>,
    name_cost: f32,
    /// The kinds of value its series have.
    kinds: Vec<&'static str>,
    /// The least one of its ids costs, and the most one is asked for.
    least_cost: f32,
    most_asked: f32,
    /// The plainest of its series, which stands for it when no word tells them apart.
    plainest: u32,
}

/// A word of ours: how rare it is, what it costs in a name when it isn't asked for, the figures that hold it, and the
/// sentences that say it.
#[derive(Default)]
struct Held {
    rarity: f32,
    cost: f32,
    figures: Vec<Holding>,
    sentences: Vec<u32>,
}

impl Held {
    /// Whether a text or an id has it as it is: "hashrate", not two parts of an id written as one ("costbasis").
    fn is_word(&self) -> bool {
        !self.sentences.is_empty() || self.figures.iter().any(|holding| holding.best.id > 0)
    }
}

/// One figure's hold on a word, or on a sentence.
struct Holding {
    figure: u32,
    /// The best its series make of it together.
    best: Mark,
    /// All its series have it alike, or `marks`, from one to the other, says which do and how.
    alike: Option<Mark>,
    marks: (u32, u32),
}

/// Where one series has a word or a sentence: its place in [`FIELD`], and what its id has of the word.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct Mark {
    field: u8,
    /// Whether what tells what the series is has it, wherever else it stands.
    tells: bool,
    /// 0, [`SAYS`] or [`HAS`].
    id: u8,
}

/// An id says the word by another (`sma`: "average"), or has it.
const SAYS: u8 = 1;
const HAS: u8 = 2;

struct Sentence {
    words: Box<[u32]>,
    /// The same in their order, repeats included.
    run: Box<[u32]>,
    /// Who says it.
    figures: Vec<Holding>,
}

/// A sentence that says every word of the question, by who says it.
struct Told<'s> {
    holding: &'s Holding,
    in_order: bool,
    /// Over a period, where the question asks for one: our texts say "a day", whatever the figure's other periods.
    over: bool,
    /// "Bitcoin" too.
    whole: bool,
}

/// A figure's best series, scored.
struct Hit {
    score: f32,
    series: u32,
    /// The rarity of the words it says, those of the rest of its description at half.
    met: f32,
    full: bool,
}

impl<'a> Search<'a> {
    /// The series that answer `query`, best first: the one whose id it is, one of each figure, then the others of the figures
    /// that are what was asked. With `full`, only those that are, unless none is.
    pub(super) fn ask(&self, query: &str, itself: Option<&'a str>, limit: usize, full: bool) -> Found<'a> {
        let question = self.read(query);
        if limit == 0 || asks_for_no_number(question.searched_for.as_deref().unwrap_or(query)) {
            return Found::default();
        }
        let mut tally = Tally::default();
        let told = self.told(&question);
        let mut hits = if full { self.hits(&question, &told, limit, true, &mut tally) } else { Vec::new() };
        if hits.is_empty() && !(full && itself.is_some()) {
            hits = self.hits(&question, &told, limit, false, &mut tally);
        }
        let mut answers = Vec::new();
        let mut seen = FxHashSet::default();
        let mut answer = |id: &'a str, met: f32, full: bool| {
            if answers.len() < limit && seen.insert(id) {
                answers.push(Answer { id, met: if full { 1.0 } else { met.min(1.0) }, full });
            }
            answers.len() < limit
        };
        let id = |series: u32| self.series[series as usize].id;
        if let Some(itself) = itself {
            answer(itself, 1.0, true);
        }
        for hit in &hits {
            answer(id(hit.series), hit.met / question.all, hit.full);
        }
        for hit in hits.iter().filter(|hit| hit.full) {
            let number = self.series[hit.series as usize].figure;
            let shared = self.count(&question, &told, number, &mut tally);
            let figure = &self.figures[number as usize];
            let mut others = (0..figure.len)
                .filter(|&at| question.is_met(&shared.and(tally.of(at))) && self.is_over(&question, figure.first + at));
            if !others.all(|at| answer(id(figure.first + at), 1.0, true)) {
                break;
            }
        }
        Found { series: answers, searched_for: question.searched_for, dated: question.dated && itself.is_none() }
    }

    /// The best series of each figure, best first, `limit` at most.
    fn hits(&self, question: &Question, told: &[Told], limit: usize, full: bool, tally: &mut Tally) -> Vec<Hit> {
        if question.words.is_empty() || full && !question.exact {
            return Vec::new();
        }
        let mut most = vec![Count::default(); self.figures.len()];
        for asked in &question.words {
            for holding in &self.held[asked.word as usize].figures {
                let named = full && self.figures[holding.figure as usize].name.binary_search(&asked.word).is_ok();
                most[holding.figure as usize].hold(holding.best, asked, question, named);
            }
        }
        for told in told {
            most[told.holding.figure as usize].tell(told.holding.best, told);
        }
        for most in &mut most {
            if question.id_run.is_some() && most.says_id as usize >= question.need.len() {
                most.say_in_id(question);
            }
        }
        let mut near: Vec<(f32, u32)> = (most.iter().zip(&self.figures).zip(0..))
            .filter(|((most, figure), _)| most.met >= figure.least(question) && (!full || question.is_met(most)))
            .map(|((most, figure), number)| {
                let name = figure.asked_name(question);
                let named = (most.id / figure.least_cost).max((name + most.id) / (figure.name_cost + most.id)).min(1.0);
                let kind = figure.kinds.iter().any(|value_type| question.asks_for(value_type));
                (question.score(most, figure.is_named(question), named, figure.most_asked, kind), number)
            })
            .collect();
        near.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));

        let mut hits: Vec<Hit> = Vec::new();
        for (most, figure) in near {
            // (One a hair below the last can still come before it: its id is shorter.)
            if hits.len() >= limit && most < hits[limit - 1].score - SAME {
                break;
            }
            let Some(hit) = self.best_of(question, told, figure, full, tally) else { continue };
            let id = |hit: &Hit| self.series[hit.series as usize].id.len();
            let at = hits.iter().rposition(|other| {
                other.score >= hit.score + SAME || (other.score > hit.score - SAME && id(other) <= id(&hit))
            });
            hits.insert(at.map_or(0, |at| at + 1), hit);
            hits.truncate(limit);
        }
        hits
    }

    /// Who says all the needed words of the question in one sentence, by figure. (One word alone is said wherever it is held: only
    /// its period is left to say.)
    fn told(&self, question: &Question) -> Vec<Told<'_>> {
        let words = &question.need;
        let day = question.period.and_then(|_| self.places.get("24h"));
        let rarest = words.iter().map(|&word| &self.held[word as usize].sentences).min_by_key(|sentences| sentences.len());
        let mut told: Vec<_> = (rarest.into_iter().flatten())
            .filter(|_| question.together.len() > 1 || question.period.is_some())
            .map(|&sentence| &self.sentences[sentence as usize])
            .filter(|sentence| words.iter().all(|word| sentence.words.binary_search(word).is_ok()))
            .flat_map(|sentence| {
                let in_order = question.together.len() > 1
                    && question.run.as_ref().is_some_and(|run| sentence.run.windows(run.len()).any(|at| at == run.as_slice()));
                let over = day.is_some_and(|day| sentence.words.binary_search(day).is_ok());
                let whole = question.together.iter().all(|word| sentence.words.binary_search(word).is_ok());
                sentence.figures.iter().map(move |holding| Told { holding, in_order, over, whole })
            })
            .collect();
        told.sort_unstable_by_key(|told| told.holding.figure);
        told
    }

    /// What the words of the question add to the series of a figure: what they share, returned, and in `tally` what each adds
    /// of its own.
    fn count(&self, question: &Question, told: &[Told], number: u32, tally: &mut Tally) -> Count {
        let figure = &self.figures[number as usize];
        tally.start(figure.len);
        let mut shared = Count::default();
        for asked in &question.words {
            let figures = &self.held[asked.word as usize].figures;
            if let Ok(at) = figures.binary_search_by_key(&number, |holding| holding.figure) {
                let named = figure.name.binary_search(&asked.word).is_ok();
                self.each(&figures[at], &mut shared, tally, |count, mark| count.hold(mark, asked, question, named));
            }
        }
        let told = &told[told.partition_point(|told| told.holding.figure < number)..];
        for told in told.iter().take_while(|told| told.holding.figure == number) {
            self.each(told.holding, &mut shared, tally, |count, mark| count.tell(mark, told));
        }
        shared
    }

    /// Counts a figure's hold on a word or a sentence, once if its series have it alike.
    fn each(&self, holding: &Holding, shared: &mut Count, tally: &mut Tally, count: impl Fn(&mut Count, Mark)) {
        if let Some(mark) = holding.alike {
            count(shared, mark);
        }
        for &(at, mark) in &self.marks[holding.marks.0 as usize..holding.marks.1 as usize] {
            count(tally.own(at.into()), mark);
        }
    }

    /// The series of a figure that answers best: the plainest, or one a word of the question tells apart. With `full`, the best
    /// that is what was asked.
    fn best_of(&self, question: &Question, told: &[Told], number: u32, full: bool, tally: &mut Tally) -> Option<Hit> {
        let figure = &self.figures[number as usize];
        let shared = self.count(question, told, number, tally);
        tally.own(figure.plainest - figure.first);
        let name = figure.asked_name(question);
        let says_name = figure.is_named(question);
        let least = figure.least(question);
        let mut best: Option<Hit> = None;
        for &at in &tally.touched {
            let own = tally.of(at);
            let mut count = shared.and(own);
            let is_full = question.is_met(&count);
            if count.met < least || full && !is_full {
                continue;
            }
            let series = figure.first + at;
            let entry = &self.series[series as usize];
            if count.says_id as usize >= question.need.len() && self.is_in_order(question, &entry.run) {
                count.say_in_id(question);
            }
            let extra = entry.cost - figure.least_cost;
            let by_name = (name + extra.min(own.id)) / (figure.name_cost + extra);
            let named = (count.id / entry.cost).max(by_name);
            let mut score = question.score(&count, says_name, named, entry.asked, question.asks_for(entry.value_type));
            if !entry.whose.is_empty() && !question.words.iter().any(|asked| entry.whose.contains(&asked.word)) {
                score -= UNASKED_WHOSE;
            }
            if !entry.daily {
                score -= NOT_DAILY;
            }
            let better = best.as_ref().is_none_or(|best| {
                score > best.score + SAME
                    || score > best.score - SAME && entry.id.len() < self.series[best.series as usize].id.len()
            });
            if better {
                best = Some(Hit { score, series, met: count.met, full: is_full });
            }
        }
        let mut hit = best?;
        if let Some(period) = question.period {
            if let Some(at) = self.sibling(hit.series, figure, period) {
                hit.series = figure.first + at;
                hit.full = question.is_met(&shared.and(tally.of(at)));
            } else {
                if !self.of(figure).iter().any(|entry| entry.period == Some(period)) {
                    hit.score -= NOT_DAILY;
                }
                hit.full &= self.is_over(question, hit.series);
            }
        }
        (hit.full || !full).then_some(hit)
    }

    /// The place in its figure of what `series` is, over a period: the series that shares the most of its choices and has none
    /// it lacks (a block's average over a day isn't the day's count).
    fn sibling(&self, series: u32, figure: &Figure, period: Period) -> Option<u32> {
        let choices = &self.series[series as usize].choices;
        (0..).zip(self.of(figure))
            .filter(|(_, entry)| entry.period == Some(period) && entry.choices.iter().all(|choice| choices.contains(choice)))
            .min_by_key(|(_, entry)| choices.len() - entry.choices.len())
            .map(|(at, _)| at)
    }

    /// The series of a figure.
    fn of(&self, figure: &Figure) -> &[Entry<'a>] {
        &self.series[figure.first as usize..(figure.first + figure.len) as usize]
    }

    /// Whether a series is over the period asked for, if any: its own, else one its text says, or a day, as a daily one has.
    fn is_over(&self, question: &Question, series: u32) -> bool {
        let entry = &self.series[series as usize];
        question.period.is_none_or(|period| match entry.period {
            Some(own) => own == period,
            None => period == "d" && entry.daily || self.says_length(question, series),
        })
    }

    /// Whether what tells what a series is says the length of the period asked for ("growth in a year").
    fn says_length(&self, question: &Question, series: u32) -> bool {
        let number = self.series[series as usize].figure;
        let at = series - self.figures[number as usize].first;
        question.length.is_some_and(|length| {
            let figures = &self.held[length as usize].figures;
            figures.binary_search_by_key(&number, |holding| holding.figure).is_ok_and(|holding| {
                let Holding { alike, marks, .. } = &figures[holding];
                let own = self.marks[marks.0 as usize..marks.1 as usize].iter().find(|(other, _)| u32::from(*other) == at);
                alike.as_ref().or(own.map(|(_, mark)| mark)).is_some_and(|mark| mark.tells)
            })
        })
    }

    /// Whether an id says the question in its order. The end of a band alone doesn't: `8y_to_10y_supply` isn't "10y supply".
    fn is_in_order(&self, question: &Question, id: &[u32]) -> bool {
        question.id_run.as_ref().is_some_and(|run| {
            (0..id.len()).any(|at| id[at..].starts_with(run) && (at == 0 || id[at - 1] != self.to))
        })
    }
}

impl Figure {
    /// What the words of its name that were asked for cost.
    fn asked_name(&self, question: &Question) -> f32 {
        question.words.iter().filter(|asked| self.name.binary_search(&asked.word).is_ok()).map(|asked| asked.cost).sum()
    }

    /// The least that one of its series says of the question to be an answer. ("Realized price tradingview" is about the
    /// realized price; a name of one word is too little to tell.)
    fn least(&self, question: &Question) -> f32 {
        let named = self.name.len() > 1 && self.name.iter().all(|word| question.words.iter().any(|asked| asked.word == *word));
        if named { f32::MIN_POSITIVE } else { question.all * LEAST }
    }

    /// Whether its name says every word of the question.
    fn is_named(&self, question: &Question) -> bool {
        question.together.iter().all(|word| self.name.binary_search(word).is_ok())
    }
}

impl Question {
    /// Whether a series is what was asked ([`Answer::full`]).
    fn is_met(&self, count: &Count) -> bool {
        self.exact && !self.need.is_empty() && (count.near || count.named as usize == self.need.len())
    }

    fn asks_for(&self, value_type: &str) -> bool {
        self.kind.is_some_and(|kind| kind.is(value_type))
    }

    /// A score before what is taken off: exact for a series, the most there can be for a figure.
    fn score(&self, count: &Count, says_name: bool, named: f32, asked: f32, kind: bool) -> f32 {
        let named_together = says_name || count.says_id as usize == self.together.len();
        let together = match self.together.len() {
            0 => 0.0,
            _ => TOGETHER[usize::from(if named_together { count.said.max(NAMED_TOGETHER) } else { count.said })],
        } + if count.in_id { IN_ID } else { 0.0 };
        count.score / self.whole + NAMED * named + ASKED * asked + if kind { KIND } else { 0.0 } + together
    }
}

impl Mark {
    fn new(field: u8, id: u8) -> Self {
        Self { field, tells: matches!(field, LEAD | NAME), id }
    }

    fn or(self, other: Self) -> Self {
        Self {
            field: self.field.max(other.field),
            tells: self.tells || other.tells,
            id: self.id.max(other.id),
        }
    }
}

/// What the words of a question add to one series.
#[derive(Clone, Copy, Default)]
struct Count {
    score: f32,
    met: f32,
    /// What its id says of them, by cost, and how many.
    id: f32,
    says_id: u32,
    /// How many of the needed ones its id or its figure's name says.
    named: u32,
    /// Whether a sentence that tells what it is says all the needed ones.
    near: bool,
    /// Whether its id says them in the question's order.
    in_id: bool,
    /// How it says them all together: a place in [`TOGETHER`].
    said: u8,
    touched: bool,
}

impl Count {
    fn hold(&mut self, mark: Mark, asked: &Asked, question: &Question, named: bool) {
        self.score += asked.rarity * FIELD[usize::from(mark.field)];
        if asked.itself {
            let says_id = mark.id > 0;
            self.met += if mark.field == REST && !says_id { asked.rarity * 0.5 } else { asked.rarity };
            self.says_id += u32::from(says_id);
            if question.need.contains(&asked.word) {
                self.named += u32::from(says_id || named);
                if question.need.len() == 1 {
                    self.say(mark, false, question.together.len() == 1);
                }
            }
        }
        if mark.id == HAS {
            self.id += asked.cost;
        }
    }

    fn say(&mut self, mark: Mark, in_order: bool, whole: bool) {
        if whole {
            self.said = self.said.max(if in_order { IN_ORDER } else { 1 + u8::from(mark.field > REST) });
        }
        self.near |= mark.tells;
    }

    /// Counts a sentence that says the question. Over its period where it names the series, nothing says it better.
    fn tell(&mut self, mark: Mark, told: &Told) {
        let over = told.over && mark.field > REST;
        self.say(mark, told.in_order || over, told.whole || over);
    }

    fn say_in_id(&mut self, question: &Question) {
        self.in_id = true;
        self.said = self.said.max(if question.need.len() > 1 { IN_ORDER } else { NAMED_TOGETHER });
    }

    fn and(self, own: Self) -> Self {
        Self {
            score: self.score + own.score,
            met: self.met + own.met,
            id: self.id + own.id,
            says_id: self.says_id + own.says_id,
            named: self.named + own.named,
            near: self.near || own.near,
            in_id: false,
            said: self.said.max(own.said),
            touched: true,
        }
    }
}

/// What each series of the figure being read adds of its own, those with nothing left out.
#[derive(Default)]
struct Tally {
    counts: Vec<Count>,
    touched: Vec<u32>,
}

impl Tally {
    fn start(&mut self, len: u32) {
        for at in self.touched.drain(..) {
            self.counts[at as usize] = Count::default();
        }
        if self.counts.len() < len as usize {
            self.counts.resize(len as usize, Count::default());
        }
    }

    fn own(&mut self, at: u32) -> &mut Count {
        let count = &mut self.counts[at as usize];
        if !count.touched {
            count.touched = true;
            self.touched.push(at);
        }
        count
    }

    fn of(&self, at: u32) -> Count {
        self.counts[at as usize]
    }
}
