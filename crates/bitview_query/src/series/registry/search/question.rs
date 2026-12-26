//! Reading a question: its words as ours, a half-typed one finished, a mistyped one corrected.

use rustc_hash::FxHashSet;

use super::{Search, index::rarity, words::{Period, Word, asked, asking, length, stem, tokens}};

/// What turns a question round: no series says it answers one of these.
const TURNS: [&str; 5] = ["not", "no", "isnt", "arent", "without"];

/// A question in our words.
pub(super) struct Question {
    /// The words we hold.
    pub(super) words: Vec<Asked>,
    /// Those that stand for themselves, when we hold every one: what can be said together.
    pub(super) together: Vec<u32>,
    /// Those of them a series must say to be what was asked: all but "bitcoin", unless it is all there is, or the unit ("in
    /// bitcoin").
    pub(super) need: Vec<u32>,
    /// Nothing turns it round, all of it is in letters we read, and no word was guessed: one read as a small word, a short one
    /// changed, or a last one of a letter, which is only begun and left out.
    pub(super) exact: bool,
    pub(super) dated: bool,
    pub(super) period: Option<Period>,
    /// The word our texts say it by.
    pub(super) length: Option<u32>,
    /// The question whole, small words included, but for its period; `None` when we don't hold one of them.
    pub(super) run: Option<Vec<u32>>,
    /// The same as an id would have it, without a "bitcoin" that isn't needed.
    pub(super) id_run: Option<Vec<u32>>,
    /// The rarity of its words, those nothing holds included, and of `words`, joined ones included.
    pub(super) all: f32,
    pub(super) whole: f32,
    pub(super) kind: Option<Kind>,
    /// The question as it was read, where a word was corrected.
    pub(super) searched_for: Option<String>,
}

pub(super) struct Asked {
    pub(super) word: u32,
    pub(super) rarity: f32,
    pub(super) cost: f32,
    /// It stands for itself: two typed ones joined don't.
    pub(super) itself: bool,
}

/// A word as we write it.
pub(super) struct Written {
    pub(super) word: Box<str>,
    /// How much it is used.
    pub(super) uses: u32,
    pub(super) asks: bool,
}

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Percent,
    Bitcoin,
    Count,
    Dollars,
}

impl Search<'_> {
    /// Reads a question: its words as ours. One with a mistyped word is corrected first, and from there on is the question
    /// spelled right: its period, its date and the kind of number it asks for too.
    pub(super) fn read(&self, query: &str) -> Question {
        let mut said = asked(query);
        let (searched_for, sure) = self.corrected(query, &said.0).unzip();
        if let Some(corrected) = &searched_for {
            said = asked(corrected);
        }
        let (asked, period, dated) = said;
        let mut question = Question {
            words: Vec::new(),
            together: Vec::new(),
            need: Vec::new(),
            exact: sure != Some(false) && !query.contains(is_foreign) && !asked.iter().any(|word| TURNS.contains(&word.said.as_str())),
            dated,
            period,
            length: period.and_then(|period| self.places.get(length(period).as_str()).copied()),
            run: None,
            id_run: None,
            all: 0.0,
            whole: 0.0,
            kind: Kind::asked(searched_for.as_deref().unwrap_or(query)),
            searched_for,
        };
        let hold = |question: &mut Question, place: u32, itself: bool| {
            let held = &self.held[place as usize];
            question.words.push(Asked { word: place, rarity: held.rarity, cost: held.cost, itself });
            question.whole += held.rarity;
            question.all += if itself { held.rarity } else { 0.0 };
        };
        let mut unknown = false;
        let mut seen = FxHashSet::default();
        let last = asked.len().saturating_sub(1);
        for at in 0..asked.len() {
            if !seen.insert(asked[at].said.clone()) || self.small.contains(&asked[at].said) {
                continue;
            }
            if let Some(next) = asked.get(at + 1) {
                let joined = format!("{}{}", asked[at].said, next.said);
                if let Some(place) = self.held_place(&joined).filter(|&place| self.held[place as usize].is_word())
                    && seen.insert(joined)
                {
                    hold(&mut question, place, false);
                }
            }
            let begun = at > 0 && at == last && asked[at].typed.as_ref().is_some_and(|typed| typed.len() == 1);
            if begun && self.held_place(&asked[at].said).is_none() {
                question.exact = false;
                continue;
            }
            match self.held_place(&asked[at].said) {
                Some(place) => hold(&mut question, place, true),
                None => {
                    question.all += rarity(self.figures.len() as f32, 0.0);
                    unknown = true;
                }
            }
        }
        if !unknown {
            question.together = question.words.iter().filter(|asked| asked.itself).map(|asked| asked.word).collect();
        }
        question.run = asked.iter().map(|word| self.places.get(word.said.as_str()).copied()).collect();
        let unit = asked.windows(2).any(|pair| pair[0].said == "in" && pair[1].said == "bitcoin");
        let implied = self.places.get("bitcoin").filter(|_| question.together.len() > 1 && !unit);
        let needed = |word: &&u32| Some(*word) != implied;
        question.need = question.together.iter().filter(needed).copied().collect();
        question.id_run =
            question.run.as_ref().filter(|_| !question.need.is_empty()).map(|run| run.iter().filter(needed).copied().collect());
        question
    }

    /// `query`, of these `words`, with each one that nothing holds as the nearest of ours, and whether that is sure: a small
    /// word, or a short one changed, is a guess. `None` when there is none to correct.
    fn corrected(&self, query: &str, words: &[Word]) -> Option<(String, bool)> {
        let ends_word = |c: char| !(c.is_ascii_alphanumeric() || matches!(c, '\'' | '’'));
        let mut corrected: Option<String> = None;
        let mut sure = true;
        for (at, word) in words.iter().enumerate() {
            if self.small.contains(&word.said) || self.held_place(&word.said).is_some() {
                continue;
            }
            let Some(typed) = &word.typed else { continue };
            let Some(meant) = self.meant(typed, at + 1 == words.len()) else { continue };
            sure &= typed.len() > 4 || is_slip_of_finger(typed.as_bytes(), meant.as_bytes());
            sure &= !self.small.contains(&stem(meant));
            let text = corrected.get_or_insert_with(|| query.to_lowercase());
            *text = (text.split_inclusive(ends_word))
                .map(|part| {
                    let word = part.trim_end_matches(ends_word);
                    if tokens(word) == [typed.as_str()] { [meant, &part[word.len()..]].concat() } else { part.to_owned() }
                })
                .collect();
        }
        Some((corrected?, sure))
    }

    /// The place of a word a figure holds.
    fn held_place(&self, word: &str) -> Option<u32> {
        self.places.get(word).copied().filter(|&place| !self.held[place as usize].figures.is_empty())
    }

    /// Our word that `typed`, which is none, was meant to be: the last one is still being typed; another is cut short
    /// ("addr count") or mistyped, whichever makes the more used word.
    fn meant(&self, typed: &str, last: bool) -> Option<&str> {
        let finished = self.finished(typed).filter(|_| last || typed.len() > 3);
        let corrected = if last && finished.is_some() { None } else { self.nearest(typed) };
        finished.into_iter().chain(corrected).max_by_key(|(uses, _)| *uses).map(|(_, word)| word)
    }

    /// The most used of our words that `start` begins, and how much it is used.
    fn finished(&self, start: &str) -> Option<(u32, &str)> {
        if start.len() < 2 {
            return None;
        }
        let from = self.written.partition_point(|written| &*written.word < start);
        self.written[from..]
            .iter()
            .take_while(|written| written.word.starts_with(start))
            .filter(|written| !written.asks)
            .max_by(|a, b| a.uses.cmp(&b.uses).then(b.word.cmp(&a.word)))
            .map(|written| (written.uses, &*written.word))
    }

    /// Our word one slip away from `typed`, the most used, and how much: one with the same first letter counts four times.
    fn nearest(&self, typed: &str) -> Option<(u32, &str)> {
        if typed.len() < 4 || !typed.is_ascii() || typed.contains(|c: char| c.is_ascii_digit()) {
            return None;
        }
        let first = |word: &str| word.as_bytes()[0] == typed.as_bytes()[0];
        self.written
            .iter()
            .filter(|Written { word, .. }| one_slip(typed.as_bytes(), word.as_bytes()) && (first(word) || typed.len() > 4))
            .map(|Written { word, uses, .. }| (uses * if first(word) { 4 } else { 1 }, &**word))
            .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(a.1)))
    }
}

impl Kind {
    /// The kind of number a question asks for, by how it asks.
    fn asked(query: &str) -> Option<Self> {
        let query = query.to_lowercase();
        let words: Vec<&str> = query.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty()).collect();
        let has = |any: &[&str]| words.iter().any(|word| any.contains(word));
        let pair = |a: &str, b: &str| words.windows(2).any(|pair| pair == [a, b]);
        if query.contains('%') || has(&["percent", "percentage", "share"]) || pair("what", "part") {
            return Some(Self::Percent);
        }
        // ("How many bitcoins", "how much bitcoin is": not "how much bitcoin costs" nor "how many bitcoin addresses".)
        let amount = words.windows(3).enumerate().any(|(at, words3)| match words3 {
            ["how", "much" | "many", "bitcoins" | "coins"] => true,
            ["how", "much" | "many", "bitcoin" | "btc"] => {
                words.get(at + 3).is_none_or(|next| asking().any(|small| small == *next))
            }
            _ => false,
        });
        if amount || pair("in", "btc") {
            return Some(Self::Bitcoin);
        }
        if pair("number", "of") || pair("how", "many") {
            return Some(Self::Count);
        }
        let dollars = ["worth", "dollar", "dollars", "usd", "price", "cost", "value"];
        (query.contains('$') || has(&dollars)).then_some(Self::Dollars)
    }

    pub(super) fn is(self, value_type: &str) -> bool {
        match self {
            Self::Percent => value_type.starts_with("Percent"),
            Self::Bitcoin => value_type == "Bitcoin",
            Self::Count => value_type.starts_with("Count"),
            Self::Dollars => matches!(value_type, "Dollars" | "OHLCDollars"),
        }
    }
}

/// A letter or a currency's sign that no text of ours has: the words it stands in are left out of the question.
fn is_foreign(c: char) -> bool {
    !c.is_ascii() && c != '₿' && (c.is_alphanumeric() || matches!(c, '¢'..='¥' | '\u{20a0}'..='\u{20cf}'))
}

/// Whether a question asks for a reason, a place, an instruction or advice, which no number answers. ("Can you tell me" and
/// "where is the" open any other.)
pub(super) fn asks_for_no_number(query: &str) -> bool {
    let query = query.to_lowercase();
    let mut words = query.split(|c: char| !c.is_ascii_alphanumeric()).filter(|word| !word.is_empty());
    match words.next() {
        Some("can" | "could") => {
            words.next() != Some("you")
                || !matches!(words.find(|word| *word != "please"), Some("tell" | "show" | "give"))
        }
        Some("where") => words.next() != Some("is") || words.next() != Some("the"),
        Some("why" | "should") => true,
        Some("how") => matches!(words.next(), Some("do" | "does" | "can" | "could" | "should" | "to")),
        _ => false,
    }
}

/// Whether one letter dropped, added or changed, or two swapped, makes one word of the other.
fn one_slip(a: &[u8], b: &[u8]) -> bool {
    if a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let same = a.iter().zip(b).take_while(|(a, b)| a == b).count();
    let (a, b) = (&a[same..], &b[same..]);
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Greater => a[1..] == *b,
        std::cmp::Ordering::Less => *a == b[1..],
        std::cmp::Ordering::Equal => {
            a.is_empty() || a[1..] == b[1..] || a.len() > 1 && a[0] == b[1] && a[1] == b[0] && a[2..] == b[2..]
        }
    }
}

/// Whether `typed` is `meant` cut short, or with a letter left out, doubled or swapped with the next: how fingers miss, where a
/// letter changed or added in a short word makes another word.
fn is_slip_of_finger(typed: &[u8], meant: &[u8]) -> bool {
    let same = typed.iter().zip(meant).take_while(|(a, b)| a == b).count();
    match typed.len().cmp(&meant.len()) {
        _ if typed == meant => true,
        std::cmp::Ordering::Less => true,
        std::cmp::Ordering::Greater => same > 0 && typed[same] == typed[same - 1] && typed[same + 1..] == meant[same..],
        std::cmp::Ordering::Equal => typed[same..].len() > 1 && typed[same] == meant[same + 1] && typed[same + 1] == meant[same],
    }
}
