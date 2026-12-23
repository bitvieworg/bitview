//! The size of every answer: one too long for a client to read is cut to whole rows, and opens with `more`, the call
//! that reads the next ones.
//!
//! The rows are the entries of an answer's outermost lists. A page holds the same rows of each, as many as fit, so
//! lists side by side still match. A table's `columns` are on every page, and so is a list of a few small entries.

use std::borrow::Cow;

use indexmap::IndexMap;
use serde::Deserialize;
use serde_json::{Map, Value, from_str, value::RawValue};

/// An answer stays under this many characters. Claude Code, the client most used, puts a whole answer in a file past
/// 25,000 tokens or 50,000 characters, and tokens come first: ours hold 1.5 characters each in transactions and 1.8 in
/// rows of numbers (measured in its transcripts). Counted in bytes, which are never fewer.
pub const MAX_CHARACTERS: usize = 36_000;
/// What `more` takes at most, beside the call and the address it names.
const SENTENCE: usize = 400;
/// A list of this many entries at most, that takes one part in [`SMALL`] of a page at most, is on every page. The count
/// keeps columns side by side alike: `count`'s digits would fit where `height`'s don't.
const FEW: usize = 24;
const SMALL: usize = 8;

/// One page of a call's answer.
pub struct Page<'a> {
    /// The call, whose `skip` asks for another page.
    pub tool: &'a str,
    pub arguments: &'a Map<String, Value>,
    /// The rows of each list the pages before held.
    pub skip: usize,
    /// Whether every list is read from its end, where its newest or largest rows are.
    pub from_end: bool,
    /// Where the API answers uncut.
    pub uncut: &'a str,
}

impl Page<'_> {
    /// `more` and this page of `answer`, together in `room` characters.
    pub fn of(&self, answer: &str, room: usize) -> Result<(String, String), String> {
        // Quotes in the call are escaped: twice its length is enough.
        let room = room.saturating_sub(SENTENCE + 2 * self.call(self.skip).len() + self.uncut.len());
        let node = Node::open(answer, room, self.from_end);
        let (rows, from_end) = node.longest();
        if self.skip > 0 && self.skip >= rows {
            return Err(format!("`skip` is {}, past the last row: the longest list here has {rows}", self.skip));
        }
        // The most rows that fit, by halving steps.
        let (mut count, mut text) = (0, String::new());
        let mut step = (rows - self.skip).next_power_of_two();
        while step > 0 {
            if self.skip + count + step <= rows {
                let longer = node.text(self.skip, count + step);
                if longer.len() <= room {
                    (count, text) = (count + step, longer);
                }
            }
            step /= 2;
        }
        if count == 0 {
            return Err(format!(
                "This answer is {} characters and one holds {MAX_CHARACTERS}, with no row that fits: ask for less at \
                 once, or read it at {}",
                answer.len(),
                self.uncut
            ));
        }
        let (first, last) = (self.skip + 1, self.skip + count);
        let from = if from_end { "end, the newest or largest" } else { "start" };
        let next = if last < rows { format!(" Next rows: call {}.", self.call(last)) } else { String::new() };
        let more = format!(
            "Cut to fit: rows {first} to {last} of each list; the longest has {rows}, counted from its {from}.{next} \
             Uncut: {}",
            self.uncut
        );
        Ok((more, text))
    }

    fn call(&self, skip: usize) -> String {
        let mut arguments = self.arguments.clone();
        arguments.insert("skip".to_owned(), skip.into());
        format!("{} {}", self.tool, Value::Object(arguments))
    }
}

/// An answer opened down to its outermost lists, each part as the API wrote it.
enum Node<'a> {
    Text(Cow<'a, str>),
    Object(Vec<(String, Node<'a>)>),
    /// And whether they are read from their end.
    Rows(Vec<Cow<'a, str>>, bool),
}

impl<'a> Node<'a> {
    fn open(json: &'a str, room: usize, from_end: bool) -> Self {
        match json.as_bytes()[0] {
            b'{' => {
                let fields = parsed::<IndexMap<String, &RawValue>>(json).into_iter();
                let opened = |(name, value): (String, &'a RawValue)| {
                    // (Rows without their columns' names say nothing.)
                    let is_whole = name == "columns";
                    let part = if is_whole { Self::Text(value.get().into()) } else { Self::open(value.get(), room, from_end) };
                    (name, part)
                };
                Self::Object(fields.map(opened).collect())
            }
            b'[' => {
                let rows = parsed::<Vec<&RawValue>>(json);
                if rows.len() <= FEW && json.len() <= room / SMALL {
                    return Self::Text(json.into());
                }
                let from_end = from_end || rises(&rows);
                Self::Rows(rows.into_iter().map(|row| shortened(row.get(), room)).collect(), from_end)
            }
            // Hex can't be read by halves.
            b'"' if json.len() > room / 2 => Self::Text(left_out(json.len() - 2, "characters").into()),
            _ => Self::Text(json.into()),
        }
    }

    /// The rows of the longest list, and whether they are read from their end.
    fn longest(&self) -> (usize, bool) {
        match self {
            Self::Text(_) => (0, false),
            Self::Object(fields) => fields.iter().map(|(_, value)| value.longest()).max().unwrap_or_default(),
            Self::Rows(rows, from_end) => (rows.len(), *from_end),
        }
    }

    /// The JSON with the `count` rows of each list after its first `skip`; with none, each says how many it has.
    fn text(&self, skip: usize, count: usize) -> String {
        match self {
            Self::Text(text) => text.to_string(),
            Self::Object(fields) => {
                let fields = fields
                    .iter()
                    .map(|(name, value)| format!("{}:{}", Value::from(name.as_str()), value.text(skip, count)))
                    .collect::<Vec<_>>();
                format!("{{{}}}", fields.join(","))
            }
            Self::Rows(rows, _) if count == 0 => left_out(rows.len(), "entries"),
            Self::Rows(rows, from_end) => {
                let (from, to) = (rows.len().min(skip), rows.len().min(skip + count));
                let shown = if *from_end { rows.len() - to..rows.len() - from } else { from..to };
                format!("[{}]", rows[shown].join(","))
            }
        }
    }
}

/// A row, without its long lists and strings when it takes over half of `room`: two such would not share a page.
fn shortened(row: &str, room: usize) -> Cow<'_, str> {
    if row.len() > room / 2 { Node::open(row, room, false).text(0, 0).into() } else { row.into() }
}

/// What stands for a string or a list that is left out.
fn left_out(count: usize, what: &str) -> String {
    Value::from(format!("({count} {what} left out)")).to_string()
}

/// Whether `rows` run up to the newest: by their time or height, or their first cell when each is a list.
fn rises(rows: &[&RawValue]) -> bool {
    let at = |row: Option<&&RawValue>| {
        let row = from_str::<Value>(row?.get()).ok()?;
        ["timestamp", "time", "height"].iter().find_map(|name| row.get(name)).or_else(|| row.get(0))?.as_f64()
    };
    at(rows.first()).zip(at(rows.last())).is_some_and(|(first, last)| first < last)
}

/// A part of JSON read once already.
fn parsed<'a, T: Deserialize<'a>>(json: &'a str) -> T {
    from_str(json).expect("a part of valid JSON is valid")
}
