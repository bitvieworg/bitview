//! A text's words as the search compares them: the same for a series' texts and for what someone types.

use std::ops::Range;

/// What an id's parts also stand for, the usual word first.
const ABBREVIATIONS: [(&str, &[&str]); 8] = [
    ("avg", &["average"]),
    ("ema", &["average"]),
    ("max", &["highest", "largest", "biggest"]),
    ("min", &["lowest", "smallest"]),
    ("p2tr", &["p2tr", "taproot"]),
    ("share", &["share", "percent"]),
    ("sma", &["average"]),
    ("sum", &["sum", "total"]),
];

/// English's own small words, which ask rather than say. A fact of the language: it doesn't grow with our figures.
#[rustfmt::skip]
const ASKING: [&str; 106] = [
    "a", "about", "already", "also", "am", "an", "and", "any", "are", "as", "at", "be", "been", "being", "by", "can",
    "chart", "could", "currently", "current", "data", "did", "do", "does", "done", "ever", "for", "from", "get", "give",
    "got", "graph", "had", "happen", "has", "have", "having", "he", "her", "here", "his", "how", "i", "if", "in",
    "indicator", "is", "it", "its", "just", "many", "may", "me", "might", "much", "must", "my", "no", "not", "now", "of",
    "on", "or", "our", "please", "really", "right", "shall", "she", "should", "show", "so", "some", "still", "tell",
    "than", "that", "the", "their", "them", "then", "there", "these", "they", "this", "those", "to", "us", "was", "we",
    "were", "what", "when", "where", "which", "who", "whom", "whose", "why", "will", "with", "would", "yes", "yet", "you", "your",
];

const MONTHS: [&str; 12] = [
    "january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november",
    "december",
];

/// A word as compared, and as it was written: `None` for one the clock says ("daily", "10 years"), which has no spelling
/// to correct.
pub(super) struct Word {
    pub(super) said: String,
    pub(super) typed: Option<String>,
}

/// The length of time a figure is asked for over, by its unit: "per day" and "daily" are `d`. It chooses among a figure's series,
/// and isn't one of the words that find the figure: nearly every text of ours has a day in it.
pub(super) type Period = &'static str;

/// What turns "moved in a year" into an age: "coins that haven't moved in a year", where "coins moved in a year" are a year's.
#[rustfmt::skip]
const DENIED: [&str; 13] = [
    "not", "never", "no", "without", "havent", "hasnt", "didnt", "dont", "doesnt", "isnt", "arent", "wasnt", "werent",
];

/// The words that ask rather than say, as they are written.
pub(super) fn asking() -> impl Iterator<Item = &'static str> {
    ASKING.into_iter()
}

/// What stands for an id's part, if it is an abbreviation.
pub(super) fn abbreviated(part: &str) -> &'static [&'static str] {
    ABBREVIATIONS.iter().find(|(short, _)| *short == part).map_or(&[], |(_, words)| words)
}

/// One way to write a word that has several, whoever writes it. After a number, `btc` is a size.
pub(super) fn spelled(word: &str, sized: bool) -> &str {
    match word {
        "btc" if !sized => "bitcoin",
        "usd" => "dollar",
        "tx" | "txs" => "transaction",
        "addr" | "addrs" => "address",
        "onchain" => "chain",
        "percentage" => "percent",
        _ => word,
    }
}

/// The words of a text of ours.
pub(super) fn words(text: &str) -> Vec<String> {
    said(spans(tokens(text))).into_iter().map(|word| word.said).collect()
}

/// The words of what someone typed; the period it asks for, left out of them unless it is all there is; and whether it had a
/// date, which says when, not what, and is left out. Bitcoins that are counted are a size, and an amount typed with its unit
/// ("1btc") is two words.
pub(super) fn asked(text: &str) -> (Vec<Word>, Option<Period>, bool) {
    let mut typed = Vec::new();
    for token in tokens(text) {
        match ["btc", "sat", "sats"].iter().find_map(|unit| Some((token.strip_suffix(unit).filter(|of| is_amount(of))?, *unit))) {
            Some((amount, unit)) => typed.extend([amount.to_owned(), unit.to_owned()]),
            None => typed.push(token),
        }
    }
    let count = typed.len();
    let mut tokens = without_dates(typed);
    // (A year alone may say when, "bitcoin price 2020", or whose, "2011 supply": it stays, and the question is dated.)
    let dated = tokens.len() < count || tokens.iter().any(|word| is_year(word));
    let mut at = 0;
    while at + 1 < tokens.len() {
        let size = tokens[at].starts_with(|first: char| first.is_ascii_digit());
        let whole = usize::from(tokens[at + 1] == "whole");
        if size && tokens.get(at + 1 + whole).is_some_and(|next| matches!(next.as_str(), "bitcoin" | "bitcoins")) {
            tokens.splice(at + 1..at + 2 + whole, ["btc".to_owned()]);
        }
        // (Half a year is a length our ids have.)
        let year = at + 1 + usize::from(tokens[at + 1] == "a");
        if tokens[at] == "half" && tokens.get(year).is_some_and(|word| word == "year") {
            tokens.splice(at..=year, ["6m".to_owned()]);
        }
        at += 1;
    }
    let rate = rate(&tokens).filter(|(rate, _)| {
        (tokens.iter().enumerate()).any(|(at, token)| !rate.contains(&at) && !ASKING.contains(&token.as_str()))
    });
    let period = rate.map(|(rate, period)| {
        tokens.drain(rate);
        period
    });
    (said(spans(tokens)), period, dated)
}

/// Where `tokens` ask for something over a period, "per day" or "monthly", and which. "For a year" and "a year old" are ages,
/// and so is "not moved in a year".
fn rate(tokens: &[String]) -> Option<(Range<usize>, Period)> {
    let word = |at: Option<usize>| at.and_then(|at| tokens.get(at)).map_or("", String::as_str);
    (tokens.iter().enumerate()).find_map(|(at, token)| {
        let each = match word(at.checked_sub(1)) {
            "per" | "each" | "every" => true,
            "a" => {
                let denied = || tokens[..at].iter().any(|word| DENIED.contains(&word.as_str()));
                let still = match word(at.checked_sub(3)) {
                    "unmoved" | "unspent" | "untouched" => true,
                    "moved" | "move" | "spent" | "touched" => denied(),
                    _ => false,
                };
                !(still && word(at.checked_sub(2)) == "in")
                    && !matches!(word(at.checked_sub(2)), "for" | "over" | "than" | "within" | "under" | "least" | "after" | "to")
                    && !matches!(word(Some(at + 1)), "ago" | "old" | "or")
            }
            _ => false,
        };
        match unit(token) {
            Some(period) if each => Some((at - 1..at + 1, period)),
            _ => Some((at..at + 1, adverb(token)?)),
        }
    })
}

/// The period a choice of the Catalog is: "a day".
pub(super) fn chosen_period(choice: &str) -> Option<Period> {
    choice.strip_prefix("a ").and_then(unit)
}

/// One word for a word's forms: a plural, -ing, -ed.
pub(super) fn stem(word: &str) -> String {
    let mut stem = word.to_owned();
    if word.len() < 4 || !word.bytes().all(|byte| byte.is_ascii_lowercase()) {
        return stem;
    }
    let vowel = |byte: u8| b"aeiou".contains(&byte);
    if stem.ends_with("ies") {
        stem.replace_range(stem.len() - 3.., "y");
    }
    if ["sses", "shes", "ches", "xes", "zes"].iter().any(|end| stem.ends_with(end)) {
        stem.truncate(stem.len() - 2);
    }
    if stem.ends_with('s') && !stem.ends_with("ss") && !stem.ends_with("us") {
        stem.pop();
    }
    let cut = ["ing", "ed"].iter().find_map(|end| stem.strip_suffix(end)).filter(|cut| cut.len() > 2).map(str::len);
    // ("Mining" is "mine"; "running" isn't "rune".)
    let mut doubled = false;
    if let Some(cut) = cut {
        stem.truncate(cut);
        if let [.., a, b] = *stem.as_bytes()
            && a == b
            && !b"aeiouls".contains(&b)
        {
            stem.pop();
            doubled = true;
        }
    }
    if stem.len() > 4 {
        if stem.ends_with('e') {
            stem.pop();
        }
    } else if cut.is_some()
        && !doubled
        && let &[a, b, c] = stem.as_bytes()
        && !vowel(a)
        && vowel(b)
        && !vowel(c)
        && !b"wxy".contains(&c)
    {
        stem.push('e');
    }
    stem
}

/// The runs of letters and digits in `text`, in small letters: `p2pkh`, `200w` and `1.5` are one each, `%`, `₿` and `$` are
/// words, and an amount in dollars is only "dollar".
pub(super) fn tokens(text: &str) -> Vec<String> {
    let text: Vec<char> = text.to_lowercase().chars().collect();
    let digit = |at: usize| text.get(at).is_some_and(char::is_ascii_digit);
    let letter = |at: usize| text.get(at).is_some_and(char::is_ascii_lowercase);
    let quote = |at: usize| matches!(text.get(at), Some('\'' | '’'));
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < text.len() {
        if text[at] == '%' {
            tokens.push("percent".to_owned());
            at += 1;
        } else if text[at] == '₿' {
            tokens.push("bitcoin".to_owned());
            at += 1;
        } else if text[at] == '$' {
            tokens.push("dollar".to_owned());
            at += 1;
            let mut amount = at;
            while text.get(amount) == Some(&' ') {
                amount += 1;
            }
            if digit(amount) {
                at = amount;
                while digit(at) || matches!(text.get(at), Some('.' | ',')) {
                    at += 1;
                }
                at += usize::from(matches!(text.get(at), Some('k' | 'm')));
            }
        } else if letter(at) || digit(at) {
            let mut token = String::new();
            // (Letters take digits, and letters again: `p2pkh`. A number takes letters, and no digit after them: `200w`.)
            let counted = digit(at);
            let mut lettered = false;
            loop {
                if letter(at) {
                    token.push(text[at]);
                    lettered = true;
                } else if digit(at) && !(counted && lettered) {
                    token.push(text[at]);
                } else if text.get(at) == Some(&'.') && counted && !lettered && !token.contains('.') && digit(at + 1) {
                    token.push('.');
                } else if quote(at) && letter(at + 1) {
                    // "Bitcoin's" is "bitcoin", "isn't" is "isnt".
                    at += usize::from(text[at + 1] == 's' && !letter(at + 2) && !digit(at + 2));
                } else if !(text.get(at) == Some(&',') && counted && !lettered && digit(at + 1)) {
                    break;
                }
                at += 1;
            }
            tokens.push(token);
        } else {
            at += 1;
        }
    }
    tokens
}

/// `tokens` with a length of time in one word, as our ids say it: "10 years" is `10y`, "4th" is `4`.
fn spans(tokens: Vec<String>) -> Vec<String> {
    let mut spans: Vec<String> = Vec::with_capacity(tokens.len());
    for token in tokens {
        let start = token.find(|c: char| c.is_ascii_lowercase()).unwrap_or(token.len());
        let (number, letters) = token.split_at(start);
        if let Some(unit) = unit(letters) {
            let counted = if number.is_empty() {
                spans.pop_if(|last| last.bytes().all(|byte| byte.is_ascii_digit()))
            } else {
                Some(number.to_owned())
            };
            if let Some(count) = counted {
                spans.push(format!("{count}{unit}"));
                continue;
            }
        }
        spans.push(if !number.is_empty() && matches!(letters, "st" | "nd" | "rd" | "th") { number.to_owned() } else { token });
    }
    spans
}

fn adverb(word: &str) -> Option<Period> {
    Some(match word {
        "hourly" => "h",
        "daily" => "d",
        "weekly" => "w",
        "monthly" => "m",
        "yearly" | "annual" | "annually" => "y",
        _ => return None,
    })
}

fn unit(word: &str) -> Option<Period> {
    Some(match word.strip_suffix('s').unwrap_or(word) {
        "hour" | "hr" => "h",
        "day" => "d",
        "week" => "w",
        "month" => "m",
        "year" | "yr" => "y",
        _ => return None,
    })
}

/// A length of time as our ids write it, from the other ways to say it: "daily", `7d`, "a month".
pub(super) fn window(word: &str) -> Option<String> {
    Some(match word {
        "today" | "yesterday" | "1d" => "24h".to_owned(),
        "7d" => "1w".to_owned(),
        "30d" => "1m".to_owned(),
        "365d" | "12m" | "52w" => "1y".to_owned(),
        // (One of them: "coin days", "days left" and "weeks" say no length.)
        _ if word.ends_with('s') => return None,
        _ => length(adverb(word).or_else(|| unit(word))?),
    })
}

/// A period as our ids write it.
pub(super) fn length(period: Period) -> String {
    if period == "d" { "24h".to_owned() } else { format!("1{period}") }
}

fn said(tokens: Vec<String>) -> Vec<Word> {
    let mut sized = false;
    (tokens.iter())
        .map(|token| {
            let word = spelled(token, sized);
            sized = is_amount(token);
            match window(word) {
                Some(said) => Word { said, typed: None },
                None => Word { said: stem(word), typed: Some(word.to_owned()) },
            }
        })
        .collect()
}

/// `tokens` without the dates: "in 2016", "on January 1st 2024", "Aug 2020", "since May". A year with nothing before it stays,
/// as it can say whose: coins of 2011.
fn without_dates(tokens: Vec<String>) -> Vec<String> {
    let year = |at: usize| tokens.get(at).is_some_and(|word| is_year(word));
    let month = |at: usize| {
        tokens.get(at).is_some_and(|word| {
            word == "sept" || MONTHS.iter().any(|month| month == word || (word.len() == 3 && month.starts_with(word.as_str())))
        })
    };
    let day = |at: usize| {
        tokens.get(at).is_some_and(|word| {
            let number = word.trim_end_matches(|c: char| c.is_ascii_lowercase());
            is_number(number) && number.len() <= 2 && matches!(&word[number.len()..], "" | "st" | "nd" | "rd" | "th")
        })
    };
    let mut kept = Vec::with_capacity(tokens.len());
    let mut at = 0;
    while at < tokens.len() {
        let mut date = at;
        while tokens.get(date).is_some_and(|word| {
            matches!(word.as_str(), "in" | "on" | "since" | "during" | "at" | "by" | "this" | "of")
        }) {
            date += 1;
        }
        let when = date > at && !matches!(tokens[date - 1].as_str(), "this" | "of");
        let end = if month(date) && day(date + 1) && year(date + 2) {
            date + 3
        } else if month(date) && year(date + 1) || when && year(date) && year(date + 1) {
            date + 2
        } else if when && (month(date) || year(date)) {
            date + 1
        } else {
            kept.push(tokens[at].clone());
            at + 1
        };
        at = end;
    }
    kept
}

fn is_year(word: &str) -> bool {
    word.len() == 4 && word.starts_with("20") && is_number(word)
}

/// "10", "1.5", "1k".
fn is_amount(word: &str) -> bool {
    let number = word.strip_suffix(|c: char| c.is_ascii_lowercase()).unwrap_or(word);
    !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit() || byte == b'.')
}

fn is_number(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit())
}
