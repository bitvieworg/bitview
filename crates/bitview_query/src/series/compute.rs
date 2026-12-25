//! Formulas over named columns: a Pratt parser into a small tree, evaluated a column at a time, each
//! bound a public server needs checked before the work it bounds. The names are series ids, over the
//! rows a [`ResolvedQuery`] pins (`/api/series/compute`), or a coin's fields ([`Formula::rule`]).

use std::fmt;

use bitview_primitives::{Index, SeriesName};
use bitview_api::{ComputeSelection, Format, MAX_FORMULA_BYTES, SeriesList, SeriesSelection};
use itoa::Buffer;
use serde_json::to_writer;
use vecdb::{BoundedVec, Formattable};

use super::ResolvedQuery;
use crate::{Error, Query, Result};

/// Terms (numbers, series and operations) in one formula.
const MAX_NODES: usize = 64;
const MAX_DEPTH: usize = 10;
const MAX_SERIES: usize = 8;
/// What reading a series costs per row, in passes of `+` over a row (~0.85 ns): a cast, ~5 ns a
/// value. These costs and [`ROW_COSTS`] were measured on 19 December 2026, when each pass called its
/// operation through a pointer: a pass is faster since, so a bound in these units still holds.
const SERIES_READ: usize = 6;
/// A series whose values are read through their decimal ([`vecdb::Formattable::DECIMAL_F64`]:
/// an f32's, ~34 ns a value).
const DECIMAL_SERIES_READ: usize = 40;
/// Rows read × (each term's [`row_cost`] + each distinct series' read): every operation runs over
/// its rows at its measured cost, so this bounds a call's time: sized for a year of blocks over one
/// series of any type (2010's 67,920 at 42 a row), the heaviest call then costs about a third more
/// than a series read at the server's max weight (see the commit). It bounds memory too:
/// at most `rows × (series + depth)` f64 are held, and `series + depth` is at most `terms + 1`,
/// each term costing at least one.
const MAX_WORK: usize = 3_000_000;
/// What a rule may cost a coin, in [`row_cost`] units. It runs over every block, close to a million,
/// whatever it costs, and only this bounds the total: 32 is 3.5 times the example in the docs (9) and
/// still takes one `^`.
const MAX_RULE_COST: usize = 32;

/// A call of `/api/series/compute` that works.
const EXAMPLE: &str =
    "formula=count(price_close < realized_price)&index=day1&start=2024-01-01&end=2025-01-01";

fn invalid(message: impl fmt::Display) -> Error {
    Error::InvalidParam(message.to_string())
}

fn over(message: impl fmt::Display) -> Error {
    Error::LimitExceeded(message.to_string().into())
}

/// A parsed formula: what it reads and how far back.
#[derive(Clone)]
pub struct Formula {
    root: Node,
    series: Vec<SeriesName>,
    /// Rows before the range its windows read: `usize::MAX` for the whole history.
    look_back: usize,
    /// The work of one row before its series are read: its terms' [`row_cost`].
    row_work: usize,
}

impl Formula {
    /// A formula over series.
    pub fn parse(text: &str) -> Result<Self> {
        Self::read(text).map_err(|error| error.with_example(EXAMPLE))
    }

    /// Its errors close with no example: the caller knows what the names stand for.
    fn read(text: &str) -> Result<Self> {
        if text.len() > MAX_FORMULA_BYTES {
            return Err(over(format!(
                "The formula is {} bytes, over the {MAX_FORMULA_BYTES} one call takes",
                text.len()
            )));
        }
        let mut parser = Parser {
            tokens: tokenize(text)?,
            at: 0,
            nodes: 0,
            series: Vec::new(),
        };
        let root = parser.expr(0)?;
        if let Some(token) = parser.peek() {
            return Err(invalid(format!(
                "`{token}` follows a complete formula: an operator is missing before it, or a parenthesis is unmatched"
            )));
        }
        let depth = root.depth();
        if depth > MAX_DEPTH {
            return Err(over(format!(
                "The formula nests {depth} deep, over the {MAX_DEPTH} one call takes"
            )));
        }
        Ok(Self {
            look_back: root.look_back(),
            row_work: root.row_work(),
            root,
            series: parser.series,
        })
    }

    /// A formula evaluated a chunk of rows at a time ([`Query::holds`]): each row by itself, at no
    /// more than [`MAX_RULE_COST`] a row. Its errors close with no example.
    #[cfg(feature = "full-api")]
    pub(crate) fn rule(text: &str) -> Result<Self> {
        let rule = Self::read(text)?;
        if let Some(name) = rule.root.across_rows() {
            return Err(invalid(format!(
                "`{name}` looks across rows, and a rule at one coin at a time, with + - * / ^, comparisons, `and`, `or`, abs, log, log10, sqrt, exp, min(a, b), max(a, b) and mod(a, b)"
            )));
        }
        if rule.row_work > MAX_RULE_COST {
            return Err(over(format!(
                "The rule costs {} a coin, over the {MAX_RULE_COST} one call takes: each number, field and operation costs 1 except {}",
                rule.row_work,
                costs()
            )));
        }
        Ok(rule)
    }

    /// The bounds one rule takes, as the coins route's description states them.
    pub fn rule_bounds() -> String {
        let costs = costs();
        format!(
            "{MAX_FORMULA_BYTES} bytes, {MAX_DEPTH} levels of nesting and a cost of {MAX_RULE_COST} a coin, where each \
             number, field and operation costs 1 except {costs}"
        )
    }

    /// The bounds one call takes, as the route's description states them.
    pub fn bounds() -> String {
        let costs = costs();
        format!(
            "{MAX_FORMULA_BYTES} bytes, {MAX_NODES} terms, {MAX_DEPTH} levels of nesting, {MAX_SERIES} series, \
             and {MAX_WORK} units of work: rows read (earlier rows windows need included) × the formula's cost per row, \
             where each number, series and operation costs 1 except {costs}, and each distinct series read adds {SERIES_READ} \
             ({DECIMAL_SERIES_READ} for a series read through its decimals: 32-bit floats, and exact BTC sums)"
        )
    }

    /// The series the formula reads, each once, in the order it names them.
    pub fn series(&self) -> &[SeriesName] {
        &self.series
    }

    /// Whether it answers row by row, rather than with one value over the range.
    pub fn is_column(&self) -> bool {
        self.root.is_column()
    }

    /// The selection to resolve for `params`: none for a formula naming no series.
    pub fn selection(&self, params: ComputeSelection) -> Result<Option<SeriesSelection>> {
        if self.series.is_empty() {
            return Ok(None);
        }
        let index = params
            .index
            .ok_or_else(|| invalid("`index` is needed when the formula names a series").with_example(EXAMPLE))?;
        let names: Vec<&str> = self.series.iter().map(|name| name.as_str()).collect();
        Ok(Some(SeriesSelection {
            series: SeriesList::from(names),
            index,
            start: params.start,
            end: params.end,
            limit: params.limit,
            format: Format::JSON,
        }))
    }
}

impl Query {
    /// `formula`'s answer as JSON, over the rows `resolved` pins (`None` for a formula naming no
    /// series). A row-by-row answer holds at most `max_rows` rows.
    pub fn compute(
        &self,
        formula: &Formula,
        resolved: Option<ResolvedQuery>,
        max_rows: usize,
    ) -> Result<Vec<u8>> {
        let (frame, index, note) = match resolved {
            Some(resolved) => (
                self.read_frame(formula, &resolved, max_rows)?,
                Some(resolved.index),
                self.no_rows_note(&resolved.read, resolved.start)?,
            ),
            None => (Frame::default(), None, None),
        };
        let value = self.eval(&formula.root, &frame).map_err(|error| error.with_example(EXAMPLE))?;
        write_answer(value, &frame, index, note)
    }

    /// `rule` over rows whose `columns` are its names', in its order: 1 where it holds, 0 where it
    /// doesn't, NaN where a value it reads is missing.
    #[cfg(feature = "full-api")]
    pub(crate) fn holds(&self, rule: &Formula, columns: Vec<Vec<f64>>) -> Result<Vec<f64>> {
        let frame = Frame { columns, ..Frame::default() };
        match self.eval(&rule.root, &frame)? {
            Value::Column(holds, true) => Ok(holds),
            _ => Err(invalid("A rule is true or false for each coin: compare a field, as in `paid > price`")),
        }
    }

    /// Each bound checked before the read: the answer's rows, then the work.
    fn read_frame(&self, formula: &Formula, resolved: &ResolvedQuery, max_rows: usize) -> Result<Frame> {
        let (start, end) = (resolved.start, resolved.end);
        if formula.root.is_column() && end - start > max_rows {
            return Err(over(format!(
                "The answer has {} rows, over the {max_rows} a call returns: reduce it (count, max, mean, last, ...), narrow the range or use a coarser index",
                end - start
            ))
            .with_example(EXAMPLE));
        }
        let from = start.saturating_sub(formula.look_back);
        let rows = end - from;
        let reads: usize = (resolved.read.columns())
            .map(|vec| if vec.decimal_f64() { DECIMAL_SERIES_READ } else { SERIES_READ })
            .sum();
        let row_work = formula.row_work + reads;
        let work = rows.saturating_mul(row_work);
        if work > MAX_WORK {
            let narrow = fitting(resolved, formula.look_back, MAX_WORK / row_work)
                .map_or_else(|| "Narrow the range".to_owned(), |range| {
                    format!("Send `{range}`, without `limit`, for the latest rows that fit, and ask those before them in other calls")
                });
            return Err(Error::LimitExceeded(format!(
                "The formula reads {rows} rows (earlier rows its windows need included) × {row_work} (its cost per row) = {work} units of work, over the {MAX_WORK} one call works through. {narrow}, or use a coarser index, read fewer series, or shorten the formula (cummax and cummin read the whole history). A series' highest or lowest rows of all are its `ranking`, in one call"
            ).into()));
        }
        let columns = (resolved.read.columns())
            .zip(&formula.series)
            .map(|(vec, name)| {
                let column = read_column(&vec, name, from, end)?;
                self.check_deadline()?;
                Ok(column)
            })
            .collect::<Result<_>>()?;
        Ok(Frame {
            columns,
            from,
            skip: start - from,
        })
    }

    fn eval(&self, node: &Node, frame: &Frame) -> Result<Value> {
        let (name, func, args) = match node {
            Node::Number(x) => return Ok(Value::One(*x, false)),
            Node::Series(at) => return Ok(Value::Column(frame.columns[*at].clone(), false)),
            Node::Call { name, func, args } => (*name, *func, args),
        };
        let mut values = args
            .iter()
            .map(|arg| self.eval(arg, frame))
            .collect::<Result<Vec<_>>>()?;
        self.check_deadline()?;
        let last = values.pop().expect("every function takes an argument");
        let column = |value| match value {
            Value::Column(xs, bool) => Ok((xs, bool)),
            _ => Err(invalid(format!("{name} needs a series, not one value"))),
        };
        Ok(match func {
            Func::Map(map) => map(last)?,
            Func::Zip(zip, typing) => zip(values.pop().expect("two arguments"), last, typing)?,
            Func::Window(window, n) => {
                let (xs, bool) = column(last)?;
                let back = |i: usize| i.checked_sub(n).map_or(f64::NAN, |j| xs[j]);
                let out = match window {
                    Window::Lag => (0..xs.len()).map(back).collect(),
                    Window::Change => (0..xs.len()).map(|i| defined(xs[i] - back(i))).collect(),
                    Window::Sma => sma(&xs, n),
                };
                Value::Column(out, bool && window == Window::Lag)
            }
            Func::Cumsum => {
                let (mut xs, _) = column(last)?;
                xs[..frame.skip].fill(f64::NAN);
                let mut total = f64::NAN;
                for x in &mut xs[frame.skip..] {
                    if !x.is_nan() {
                        total = if total.is_nan() { *x } else { total + *x };
                        *x = total;
                    }
                }
                Value::Column(xs, false)
            }
            Func::Running(f) => {
                let (mut xs, _) = column(last)?;
                let mut best = f64::NAN;
                for x in xs.iter_mut().filter(|x| !x.is_nan()) {
                    // `f64::max` and `min` skip a NaN side: the first value starts the run.
                    best = f(best, *x);
                    *x = best;
                }
                Value::Column(xs, false)
            }
            Func::Reduce(reduction) => {
                let (xs, bool) = column(last)?;
                reduce(reduction, &xs, bool, frame)
            }
        })
    }
}

/// The latest rows of a refused range that a call reading `most` rows takes, as the `start` and `end` to send;
/// none where the windows alone reach that far back.
fn fitting(resolved: &ResolvedQuery, look_back: usize, most: usize) -> Option<String> {
    let rows = most.checked_sub(look_back).filter(|&rows| rows > 0)?;
    let index = resolved.index;
    // As `start` and `end` read it.
    let point = |row| match (index.index_to_date(row), index.index_to_timestamp(row)) {
        (Some(date), _) => date.to_string(),
        (None, Some(time)) => time.to_iso8601(),
        (None, None) => row.to_string(),
    };
    Some(format!("start={}&end={}", point(resolved.end - rows), point(resolved.end)))
}

/// Rows `from..` of each series, the range starting `skip` rows in.
#[derive(Default)]
struct Frame {
    columns: Vec<Vec<f64>>,
    from: usize,
    skip: usize,
}

/// NaN is null. A boolean holds 1 or 0, and arithmetic reads it so.
enum Value {
    One(f64, bool),
    Column(Vec<f64>, bool),
    /// argmax and argmin: the row and its value.
    Row(usize, f64),
}

impl Value {
    fn is_bool(&self) -> bool {
        matches!(self, Value::One(_, true) | Value::Column(_, true))
    }
}

/// Null for what isn't a finite number (a division by zero, the log of a negative).
fn defined(x: f64) -> f64 {
    if x.is_finite() { x } else { f64::NAN }
}

/// `f` row by row, in place, null where `f` gives no finite number.
fn zip(left: Value, right: Value, f: impl Fn(f64, f64) -> f64, typing: Typing) -> Result<Value> {
    let bool = match typing {
        Typing::Number => false,
        Typing::Compare => true,
        Typing::Logical => left.is_bool() && right.is_bool(),
        Typing::Joined if left.is_bool() && right.is_bool() => true,
        Typing::Joined => {
            return Err(invalid("`and` and `or` join comparisons, as in `a > 1 and b < 2`"));
        }
    };
    let f = |a: f64, b: f64| defined(f(a, b));
    Ok(match (left, right) {
        (Value::One(a, _), Value::One(b, _)) => Value::One(f(a, b), bool),
        (Value::Column(mut xs, _), Value::One(b, _)) => {
            xs.iter_mut().for_each(|x| *x = f(*x, b));
            Value::Column(xs, bool)
        }
        (Value::One(a, _), Value::Column(mut xs, _)) => {
            xs.iter_mut().for_each(|x| *x = f(a, *x));
            Value::Column(xs, bool)
        }
        (Value::Column(mut xs, _), Value::Column(ys, _)) => {
            xs.iter_mut().zip(&ys).for_each(|(x, y)| *x = f(*x, *y));
            Value::Column(xs, bool)
        }
        _ => {
            return Err(invalid(
                "argmax and argmin give a row and its value, not a number: use them alone, as in argmax(price_close)",
            ));
        }
    })
}

/// `f`, null where either side is: a comparison, `min`, `max` and `powf(null, 0)` would answer all
/// the same.
fn keeping_null(f: impl Fn(f64, f64) -> f64) -> impl Fn(f64, f64) -> f64 {
    move |a, b| if a.is_nan() || b.is_nan() { f64::NAN } else { f(a, b) }
}

/// True where either side is, whatever the other; null where neither is and one is missing.
fn or(a: f64, b: f64) -> f64 {
    if a == 1.0 || b == 1.0 { 1.0 } else { a + b }
}

/// False where either side is, whatever the other; null where neither is and one is missing.
fn and(a: f64, b: f64) -> f64 {
    if a == 0.0 || b == 0.0 { 0.0 } else { a * b }
}

/// [`zip`] for one operation.
type Zip = fn(Value, Value, Typing) -> Result<Value>;

/// `zip` compiled for `f` alone, so its loop works on several rows at once: half the time of calling
/// `f` through a pointer at each row.
macro_rules! zip {
    // `and` and `or` say themselves what a null gives.
    (settles $f:expr) => {
        |left: Value, right: Value, typing: Typing| zip(left, right, $f, typing)
    };
    ($f:expr) => {
        zip!(settles keeping_null($f))
    };
}

/// A function of one value.
type Map = fn(Value) -> Result<Value>;

/// [`zip`] with a constant, compiled for `f` the same way. A null passes through `f` by itself.
macro_rules! map {
    ($f:expr) => {
        |value: Value| zip(value, Value::One(0.0, false), |x, _| $f(x), Typing::Number)
    };
}

/// The mean of each row's last `n`, null until `n` rows are present.
fn sma(xs: &[f64], n: usize) -> Vec<f64> {
    let (mut sum, mut nulls) = (0.0, 0);
    (0..xs.len())
        .map(|i| {
            if xs[i].is_nan() {
                nulls += 1;
            } else {
                sum += xs[i];
            }
            if let Some(old) = i.checked_sub(n).map(|j| xs[j]) {
                if old.is_nan() {
                    nulls -= 1;
                } else {
                    sum -= old;
                }
            }
            if i + 1 >= n && nulls == 0 { sum / n as f64 } else { f64::NAN }
        })
        .collect()
}

/// The range's rows (from `frame.skip`) to one value, nulls left out. Count counts the rows
/// present and, for a comparison, true.
fn reduce(reduction: Reduction, xs: &[f64], bool: bool, frame: &Frame) -> Value {
    let defined = || {
        (frame.skip..xs.len())
            .map(|i| (i, xs[i]))
            .filter(|(_, x)| !x.is_nan())
    };
    let one = |x| Value::One(x, false);
    // One of the values themselves: a boolean stays one.
    let picked = |x| Value::One(x, bool);
    if reduction == Reduction::Count {
        return one(defined().filter(|&(_, x)| !bool || x != 0.0).count() as f64);
    }
    let Some((_, first)) = defined().next() else {
        return one(f64::NAN);
    };
    match reduction {
        Reduction::Count => unreachable!("counted above"),
        Reduction::First => picked(first),
        Reduction::Last => picked(xs.iter().rev().copied().find(|x| !x.is_nan()).unwrap_or(first)),
        Reduction::Sum => one(defined().map(|(_, x)| x).sum()),
        Reduction::Mean => {
            let (n, sum) = defined().fold((0u32, 0.0), |(n, sum), (_, x)| (n + 1, sum + x));
            one(sum / f64::from(n))
        }
        Reduction::Median => {
            let mut values: Vec<f64> = defined().map(|(_, x)| x).collect();
            let (len, middle) = (values.len(), values.len() / 2);
            let (below, &mut at, _) = values.select_nth_unstable_by(middle, f64::total_cmp);
            // An even count: the mean of the two middle values, the lower the highest below.
            let lower = below.iter().copied().fold(f64::NAN, f64::max);
            one(if len % 2 == 1 { at } else { (lower + at) / 2.0 })
        }
        Reduction::Min | Reduction::Max | Reduction::Argmin | Reduction::Argmax => {
            let highest = matches!(reduction, Reduction::Max | Reduction::Argmax);
            let (row, x) = defined()
                .reduce(|best, next| {
                    let better = if highest { next.1 > best.1 } else { next.1 < best.1 };
                    if better { next } else { best }
                })
                .expect("a row is present");
            if matches!(reduction, Reduction::Argmin | Reduction::Argmax) {
                Value::Row(frame.from + row, x)
            } else {
                picked(x)
            }
        }
    }
}

fn read_column(vec: &BoundedVec, name: &SeriesName, from: usize, to: usize) -> Result<Vec<f64>> {
    vec.read_f64(from, to)?.ok_or_else(|| {
        invalid(format!(
            "`{name}` holds {} values, not numbers: a formula reads numbers only",
            vec.value_type_name()
        ))
        .with_example(EXAMPLE)
    })
}

/// `{"value":…}`; argmax and argmin add `"row"`, and on a calendar index `"date"`, or `"time"` where a row is
/// shorter than a day; a column is `{"index":…,"start":…,"end":…,"data":[…]}` over the range's rows. Any of them ends with
/// `note`, if there is one.
fn write_answer(value: Value, frame: &Frame, index: Option<Index>, note: Option<String>) -> Result<Vec<u8>> {
    let mut integer = Buffer::new();
    let mut buf = Vec::new();
    match value {
        Value::One(x, bool) => {
            buf.extend_from_slice(b"{\"value\":");
            write_value(x, bool, &mut buf);
        }
        Value::Row(row, x) => {
            buf.extend_from_slice(b"{\"value\":");
            x.fmt_json(&mut buf);
            buf.extend_from_slice(b",\"row\":");
            buf.extend_from_slice(integer.format(row).as_bytes());
            if let Some(date) = index.and_then(|index| index.index_to_date(row)) {
                buf.extend_from_slice(b",\"date\":");
                date.fmt_json(&mut buf);
            } else if let Some(time) = index.and_then(|index| index.index_to_timestamp(row)) {
                buf.extend_from_slice(b",\"time\":\"");
                buf.extend_from_slice(time.to_iso8601().as_bytes());
                buf.push(b'"');
            }
        }
        Value::Column(xs, bool) => {
            let xs = &xs[frame.skip..];
            let index = index.expect("a column comes from a series");
            let start = frame.from + frame.skip;
            buf.reserve(xs.len() * 12 + 64);
            buf.extend_from_slice(b"{\"index\":\"");
            buf.extend_from_slice(index.name().as_bytes());
            buf.extend_from_slice(b"\",\"start\":");
            buf.extend_from_slice(integer.format(start).as_bytes());
            buf.extend_from_slice(b",\"end\":");
            buf.extend_from_slice(integer.format(start + xs.len()).as_bytes());
            buf.extend_from_slice(b",\"data\":[");
            for (i, &x) in xs.iter().enumerate() {
                if i > 0 {
                    buf.push(b',');
                }
                write_value(x, bool, &mut buf);
            }
            buf.push(b']');
        }
    }
    if let Some(note) = note {
        buf.extend_from_slice(b",\"note\":");
        to_writer(&mut buf, &note)?;
    }
    buf.push(b'}');
    Ok(buf)
}

fn write_value(x: f64, bool: bool, buf: &mut Vec<u8>) {
    match (bool, x) {
        (true, x) if x.is_nan() => buf.extend_from_slice(b"null"),
        (true, x) => buf.extend_from_slice(if x != 0.0 { b"true" } else { b"false" }),
        (false, x) => x.fmt_json(buf),
    }
}

#[derive(Clone)]
enum Node {
    Number(f64),
    /// A position in [`Formula::series`].
    Series(usize),
    /// An operator (by its symbol) or a function.
    Call {
        name: &'static str,
        func: Func,
        args: Vec<Node>,
    },
}

impl Node {
    fn args(&self) -> &[Node] {
        match self {
            Node::Call { args, .. } => args,
            _ => &[],
        }
    }

    /// Whether its value is one per row: a series not under a reduction.
    fn is_column(&self) -> bool {
        match self {
            Node::Number(_) => false,
            Node::Series(_) => true,
            Node::Call { func: Func::Reduce(_), .. } => false,
            Node::Call { args, .. } => args.iter().any(Node::is_column),
        }
    }

    fn depth(&self) -> usize {
        1 + self.args().iter().map(Node::depth).max().unwrap_or(0)
    }

    /// What one row costs: each term its [`row_cost`].
    fn row_work(&self) -> usize {
        let own = match self {
            Node::Call { name, .. } => row_cost(name),
            _ => 1,
        };
        own + self.args().iter().map(Node::row_work).sum::<usize>()
    }

    /// The first operation reading other rows than the one it answers for.
    #[cfg(feature = "full-api")]
    fn across_rows(&self) -> Option<&'static str> {
        match self {
            Node::Call { func: Func::Map(_) | Func::Zip(..), args, .. } => args.iter().find_map(Node::across_rows),
            Node::Call { name, .. } => Some(*name),
            _ => None,
        }
    }

    /// Windows' lengths along the deepest path: more than any row needs, never less.
    fn look_back(&self) -> usize {
        let own = match self {
            Node::Call { func: Func::Window(_, n), .. } => *n,
            Node::Call { func: Func::Running(_), .. } => usize::MAX,
            _ => 0,
        };
        own.saturating_add(self.args().iter().map(Node::look_back).max().unwrap_or(0))
    }
}

#[derive(Clone, Copy)]
enum Func {
    Map(Map),
    /// Row by row.
    Zip(Zip, Typing),
    /// `n` rows back.
    Window(Window, usize),
    /// From the range's start.
    Cumsum,
    /// The highest or lowest since the series began.
    Running(fn(f64, f64) -> f64),
    Reduce(Reduction),
}

/// What a row-by-row operation gives: a comparison booleans; `*`, `min` and `max` of two booleans
/// a boolean (and, and, or), a number otherwise; `and` and `or` a boolean, of booleans only.
#[derive(Clone, Copy)]
enum Typing {
    Number,
    Compare,
    Logical,
    Joined,
}

#[derive(Clone, Copy, PartialEq)]
enum Window {
    Sma,
    Lag,
    Change,
}

#[derive(Clone, Copy, PartialEq)]
enum Reduction {
    Sum,
    Mean,
    Median,
    Min,
    Max,
    First,
    Last,
    Count,
    Argmax,
    Argmin,
}

/// What an operation costs a row (1 unless listed), in passes of `+` over a row: `^` (powf) ~15,
/// `exp` ~7, `log` and `log10` ~5, `sma` ~4, `median` (a copy and a selection) ~3, rounded up; the
/// rest about one. Measured with [`SERIES_READ`]. `mod` (a division, then a multiplication and an
/// addition in one), under a third of `^`, was timed apart.
const ROW_COSTS: &[(&str, usize)] =
    &[("^", 16), ("mod", 5), ("exp", 8), ("log", 6), ("log10", 6), ("sma", 4), ("median", 4)];

fn row_cost(name: &str) -> usize {
    ROW_COSTS.iter().find(|(op, _)| *op == name).map_or(1, |&(_, cost)| cost)
}

/// `a` mod `b`, null where `b` goes into `a` 2^53 times or more: a float has no exact count of them there. The bits of
/// [`f64::rem_euclid`], whose time grows with how far apart the two are; this one's doesn't. The quotient, rounded, may
/// count one time too many, never one too few. Either way `rest` is exact, and a negative one takes `b` once more.
fn modulo(a: f64, b: f64) -> f64 {
    let times = (a / b).trunc();
    // (The quotient of 0 by 0 is no number either.)
    if times.is_nan() || times.abs() >= 2f64.powi(53) {
        return f64::NAN;
    }
    // Zero times an infinite `b` is no number, and `a` is what is left.
    let rest = if times == 0.0 { a } else { (-times).mul_add(b, a) };
    if rest < 0.0 {
        rest + b.abs()
    } else if rest == 0.0 {
        rest.copysign(a)
    } else {
        rest
    }
}

/// As a bound's text lists them.
fn costs() -> String {
    let costs: Vec<_> = ROW_COSTS.iter().map(|(op, cost)| format!("{op} {cost}")).collect();
    costs.join(", ")
}

const FUNCTIONS: &[(&str, Func)] = &[
    ("abs", Func::Map(map!(f64::abs))),
    ("log", Func::Map(map!(f64::ln))),
    ("log10", Func::Map(map!(f64::log10))),
    ("sqrt", Func::Map(map!(f64::sqrt))),
    ("exp", Func::Map(map!(f64::exp))),
    ("mod", Func::Zip(zip!(modulo), Typing::Number)),
    ("sma", Func::Window(Window::Sma, 0)),
    ("lag", Func::Window(Window::Lag, 0)),
    ("change", Func::Window(Window::Change, 0)),
    ("cumsum", Func::Cumsum),
    ("cummax", Func::Running(f64::max)),
    ("cummin", Func::Running(f64::min)),
    ("sum", Func::Reduce(Reduction::Sum)),
    ("mean", Func::Reduce(Reduction::Mean)),
    ("median", Func::Reduce(Reduction::Median)),
    ("min", Func::Reduce(Reduction::Min)),
    ("max", Func::Reduce(Reduction::Max)),
    ("first", Func::Reduce(Reduction::First)),
    ("last", Func::Reduce(Reduction::Last)),
    ("count", Func::Reduce(Reduction::Count)),
    ("argmax", Func::Reduce(Reduction::Argmax)),
    ("argmin", Func::Reduce(Reduction::Argmin)),
];

/// Binding powers (left, right), the operation, and its typing. `^` binds right to left; a
/// prefix minus binds between `*` and `^`, so `-x^2` is `-(x^2)`.
fn binary(symbol: &str) -> Option<(u8, u8, Zip, Typing)> {
    use Typing::*;
    Some(match symbol {
        "or" => (1, 2, zip!(settles or), Joined),
        "and" => (3, 4, zip!(settles and), Joined),
        "<" => (5, 6, zip!(|a, b| f64::from(a < b)), Compare),
        ">" => (5, 6, zip!(|a, b| f64::from(a > b)), Compare),
        "<=" => (5, 6, zip!(|a, b| f64::from(a <= b)), Compare),
        ">=" => (5, 6, zip!(|a, b| f64::from(a >= b)), Compare),
        "==" => (5, 6, zip!(|a, b| f64::from(a == b)), Compare),
        "!=" => (5, 6, zip!(|a, b| f64::from(a != b)), Compare),
        "+" => (7, 8, zip!(|a, b| a + b), Number),
        "-" => (7, 8, zip!(|a, b| a - b), Number),
        "*" => (9, 10, zip!(|a, b| a * b), Logical),
        "/" => (9, 10, zip!(|a, b| a / b), Number),
        "^" => (13, 12, zip!(f64::powf), Number),
        _ => return None,
    })
}
const PREFIX_BP: u8 = 11;

#[derive(Clone, Copy, PartialEq)]
enum Token<'a> {
    Number(f64),
    Name(&'a str),
    Symbol(&'static str),
}

impl fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Number(x) => write!(f, "{x}"),
            Token::Name(name) => f.write_str(name),
            Token::Symbol(symbol) => f.write_str(symbol),
        }
    }
}

/// Operators spelled as words, in either case.
const WORDS: [&str; 2] = ["and", "or"];
const SYMBOLS: [&str; 14] = ["<=", ">=", "==", "!=", "<", ">", "+", "-", "*", "/", "^", "(", ")", ","];

fn tokenize(text: &str) -> Result<Vec<Token<'_>>> {
    let mut tokens = Vec::new();
    let mut at = 0;
    while let Some(&byte) = text.as_bytes().get(at) {
        let rest = &text[at..];
        let len = if byte.is_ascii_whitespace() {
            1
        } else if byte.is_ascii_digit() || byte == b'.' {
            // It would be read as a subtraction: `2020-05-11` is 2004.
            if let [a, b, c, d, b'-', e, f, b'-', g, h, ..] = *rest.as_bytes()
                && [a, b, c, d, e, f, g, h].iter().all(u8::is_ascii_digit)
            {
                return Err(invalid(format!(
                    "`{}` is a date, and a formula takes numbers: for a day, its first block's height",
                    &rest[..10]
                )));
            }
            let len = number_len(rest.as_bytes());
            let number = &rest[..len];
            let x = number.parse().map_err(|_| invalid(format!("`{number}` is not a number")))?;
            tokens.push(Token::Number(x));
            len
        } else if byte.is_ascii_alphabetic() || byte == b'_' {
            let len = rest.bytes().take_while(|b| b.is_ascii_alphanumeric() || *b == b'_').count();
            let name = &rest[..len];
            let word = WORDS.into_iter().find(|word| name.eq_ignore_ascii_case(word));
            tokens.push(word.map_or(Token::Name(name), Token::Symbol));
            len
        } else if let Some(symbol) = SYMBOLS.into_iter().find(|symbol| rest.starts_with(symbol)) {
            tokens.push(Token::Symbol(symbol));
            symbol.len()
        } else {
            let character = rest.chars().next().expect("a byte is left");
            return Err(invalid(format!(
                "`{character}` (character {at}) has no meaning in a formula, which takes numbers, names, + - * / ^, comparisons < > <= >= == !=, `and`, `or` and function calls"
            )));
        };
        at += len;
    }
    Ok(tokens)
}

/// Digits, then optionally `.` and digits, then optionally an exponent.
fn number_len(bytes: &[u8]) -> usize {
    let digits = |from: usize| from + bytes[from.min(bytes.len())..].iter().take_while(|b| b.is_ascii_digit()).count();
    let mut end = digits(0);
    if bytes.get(end) == Some(&b'.') {
        end = digits(end + 1);
    }
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(end + 1), Some(b'+' | b'-')));
        let exponent = digits(end + 1 + sign);
        if exponent > end + 1 + sign {
            end = exponent;
        }
    }
    end
}

struct Parser<'a> {
    tokens: Vec<Token<'a>>,
    at: usize,
    nodes: usize,
    series: Vec<SeriesName>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<Token<'a>> {
        self.tokens.get(self.at).copied()
    }

    fn take(&mut self, symbol: &'static str) -> bool {
        let found = self.peek() == Some(Token::Symbol(symbol));
        self.at += usize::from(found);
        found
    }

    fn node(&mut self, node: Node) -> Result<Node> {
        self.nodes += 1;
        if self.nodes > MAX_NODES {
            return Err(over(format!(
                "The formula has over {MAX_NODES} terms, the most one call takes"
            )));
        }
        Ok(node)
    }

    fn expr(&mut self, min_bp: u8) -> Result<Node> {
        let mut left = self.operand()?;
        let mut compared = false;
        while let Some(Token::Symbol(symbol)) = self.peek() {
            let Some((left_bp, right_bp, f, typing)) = binary(symbol) else {
                break;
            };
            if left_bp < min_bp {
                break;
            }
            if matches!(typing, Typing::Compare) {
                if compared {
                    return Err(invalid(format!(
                        "Comparisons don't chain: for `a < x {symbol} b` write `a < x and x {symbol} b`"
                    )));
                }
                compared = true;
            }
            self.at += 1;
            let right = self.expr(right_bp)?;
            let func = Func::Zip(f, typing);
            left = self.node(Node::Call { name: symbol, func, args: vec![left, right] })?;
        }
        Ok(left)
    }

    fn operand(&mut self) -> Result<Node> {
        let token = self.peek();
        self.at += 1;
        match token {
            Some(Token::Number(x)) => self.node(Node::Number(x)),
            Some(Token::Symbol("(")) => {
                let inner = self.expr(0)?;
                self.close()?;
                Ok(inner)
            }
            Some(Token::Symbol("-")) => {
                let arg = self.expr(PREFIX_BP)?;
                let func = Func::Map(map!(|x: f64| -x));
                self.node(Node::Call { name: "-", func, args: vec![arg] })
            }
            Some(Token::Name(name)) => {
                let name = name.to_ascii_lowercase();
                if self.take("(") {
                    self.call(&name)
                } else {
                    self.series(name)
                }
            }
            Some(token) => Err(invalid(format!("`{token}` stands where a value belongs"))),
            None => Err(invalid("The formula ends where a value belongs")),
        }
    }

    fn close(&mut self) -> Result<()> {
        if self.take(")") {
            return Ok(());
        }
        Err(invalid(match self.peek() {
            Some(token) => format!("`)` belongs before `{token}`"),
            None => "The formula ends before a `)`".to_string(),
        }))
    }

    fn call(&mut self, name: &str) -> Result<Node> {
        let mut args = Vec::new();
        if !self.take(")") {
            loop {
                args.push(self.expr(0)?);
                if !self.take(",") {
                    break;
                }
            }
            self.close()?;
        }
        let Some(&(name, func)) = FUNCTIONS.iter().find(|(known, _)| *known == name) else {
            let names: Vec<&str> = FUNCTIONS.iter().map(|(name, _)| *name).collect();
            return Err(invalid(format!("`{name}` is no function; there are {}", names.join(", "))));
        };
        let func = match (func, args.as_slice()) {
            (Func::Reduce(Reduction::Min), [_, _]) => Func::Zip(zip!(f64::min), Typing::Logical),
            (Func::Reduce(Reduction::Max), [_, _]) => Func::Zip(zip!(f64::max), Typing::Logical),
            (Func::Window(window, _), [_, Node::Number(n)]) if n.fract() == 0.0 && *n >= 1.0 => {
                let n = *n as usize;
                args.pop();
                Func::Window(window, n)
            }
            (Func::Window(..), _) => {
                return Err(invalid(format!(
                    "{name}(x, n) takes a series and n, a whole number of rows, as in {name}(price_close, 7)"
                )));
            }
            (Func::Zip(..), [_, _]) => func,
            (Func::Zip(..), _) => {
                return Err(invalid(format!("{name} takes two arguments, not {}", args.len())));
            }
            (func, [_]) => func,
            (Func::Reduce(Reduction::Min | Reduction::Max), _) => {
                return Err(invalid(format!(
                    "{name} takes one argument (over the range) or two (row by row), not {}",
                    args.len()
                )));
            }
            (_, args) => {
                return Err(invalid(format!("{name} takes one argument, not {}", args.len())));
            }
        };
        self.node(Node::Call { name, func, args })
    }

    fn series(&mut self, name: String) -> Result<Node> {
        let at = match self.series.iter().position(|known| known.as_str() == name) {
            Some(at) => at,
            None => {
                if self.series.len() == MAX_SERIES {
                    return Err(over(format!(
                        "The formula names over {MAX_SERIES} series, the most one call reads"
                    )));
                }
                self.series.push(SeriesName::from(name));
                self.series.len() - 1
            }
        };
        self.node(Node::Series(at))
    }
}
