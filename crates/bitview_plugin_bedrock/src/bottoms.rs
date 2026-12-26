use std::ops::Range;

use bitview_compute::{Retained, prepare_days, write_locked};
use bitview_error::Result;
use bitview_exit::Exit;
use bitview_plugin_price::Vecs as PriceVecs;
use bitview_primitives::{
    Cents, Date, Day1, Dollars, Height, NullableCount, OHLCCents, Version, choices,
};
use bitview_traversable::{State, Traversable};
use bitview_vecs::{DayVec, OpenPeriods};
use log::warn;
use vecdb::{AnyStoredVec, AnyVec, Database, ReadableVec, Rw, StorageMode};

use super::{
    AWAKE_LEAD, BearId, Bears, LevelId, MOBILE_LEAD, MeasureId, MeasureVecs, Measures, ModeId,
};

/// How many floors there are.
const FLOORS: usize = 7;

/// The days' candles read last: every version folds the same ones, so they're read once.
pub(crate) type DayCandles = Option<(Range<usize>, Vec<OHLCCents>)>;

/// Bedrock's bear lines (bitview.space/bedrock): how deep each bear market since 2017 went, read on
/// every later day's floors, so that bottoms years apart compare. The visits before 2017 have none:
/// the floors then rested on few blocks.
#[derive(Traversable)]
#[traversable(choice = choices::COINS, opens = mobile)]
pub struct Bottoms<M: StorageMode = Rw> {
    /// Among Bedrock's mobile floors.
    #[traversable(choice, lead = MOBILE_LEAD)]
    pub mobile: Measures<BottomVecs<M>>,
    /// Among Bedrock's awake floors.
    #[traversable(choice, lead = AWAKE_LEAD)]
    pub awake: Measures<BottomVecs<M>>,
}

/// One version's lines.
#[derive(Traversable)]
pub struct BottomVecs<M: StorageMode = Rw> {
    /// A visit starts on the first day (UTC) that ends in the rock (`_in_loss_share_depth` of 1 or
    /// more) after a new all-time high, and lasts until the next high. Its bottom is the lowest its
    /// daily low prices have stood among their own day's floors, from the visit's first day to its
    /// latest one that ended in the rock: between which two floors, and how far from one to the other
    /// on a log scale. The line is the price that stands there among the represented day's floors, to
    /// the cent. It steps down as the visit goes deeper, and moves with the floors after it. Null
    /// before the visit's first day; a day uses nothing later than itself. The year is the one the visit
    /// began in.
    #[traversable(flatten, lead = "Bear bottom: how low a bear market went, restated as a price for each day. It sits as far down among that day's Bedrock floors (prices where holders' losses would be extreme) as that market's lowest price sat among the floors of its time. Here, the bear market of")]
    lines: Bears<M::Stored<DayVec<Dollars, State>>>,
    /// The closed days folded so far, kept between updates.
    folded: M::WriteOnly<Retained<Folded>>,
}

impl Bottoms {
    pub(crate) fn import(db: &Database, version: Version, open_days: &OpenPeriods) -> Result<Self> {
        let of = |mode| {
            Measures::try_from_fn(|measure| BottomVecs::import(db, mode, measure, version, open_days))
        };
        Ok(Self {
            mobile: of(ModeId::Mobile)?,
            awake: of(ModeId::Awake)?,
        })
    }
}

impl BottomVecs {
    fn import(
        db: &Database,
        mode: ModeId,
        measure: MeasureId,
        version: Version,
        open_days: &OpenPeriods,
    ) -> Result<Self> {
        let name = format!("{}_{}_bottom", mode.id(), measure.name());
        Ok(Self {
            lines: Bears::try_from_fn(|bear| {
                DayVec::import(db, &format!("{name}_{}", bear.year()), version, open_days)
            })?,
            folded: Default::default(),
        })
    }

    /// Writes the days from the one before block `from`'s on, among `floors`' own.
    pub(crate) fn compute(
        &mut self,
        from: Height,
        day_of_height: &impl ReadableVec<Height, Day1>,
        price: &PriceVecs,
        floors: &MeasureVecs,
        candles: &mut DayCandles,
        exit: &Exit,
    ) -> Result<()> {
        let day_candles = price.day_candles();
        let depth = &floors.in_loss_share_depth.day1;
        let above = &floors.prices.cost_basis_above_p95_floor.select(LevelId::P10).usd.day1;
        let edges = || std::iter::once(above).chain(floors.prices.floor.iter().map(|floor| &floor.usd.day1));
        let end = edges()
            .map(|edge| edge.len())
            .fold(day_candles.len().min(depth.len()), usize::min);
        let version = Version::ONE
            + day_of_height.version()
            + day_candles.version()
            + depth.version()
            + edges().map(|edge| edge.version()).sum::<Version>();
        let start = prepare_days(self.outputs(), version, day_of_height, from, end, exit)?;
        // Continued from the open day it stopped at, else from the first day (a restart, a rewrite
        // into an earlier day, a new version).
        let (first, mut folded) = self.folded.resume(start, version, Folded::default);
        candles.take_if(|(days, _)| *days != (first..end));
        let (_, candles) =
            candles.get_or_insert_with(|| (first..end, day_candles.collect_range_at(first, end)));
        let depths = depth.collect_range_at(first, end);
        let edges = edges().map(|edge| edge.collect_range_at(first, end)).collect::<Vec<_>>();
        for (at, day) in (first..end).enumerate() {
            let floors = Floors(std::array::from_fn(|k| edges[k][at].map_or(f64::NAN, f64::from).ln()));
            // The last day may have more blocks to come: published, not kept.
            let kept = folded;
            let open = day + 1 == end;
            folded.read(
                day,
                f64::from(Dollars::from(candles[at].low)).ln(),
                f64::from(Dollars::from(candles[at].high)),
                depths[at].is_some_and(|depth| !depth.is_nan() && depth > NullableCount::ZERO),
                &floors,
                !open,
            );
            if day >= start {
                for (line, &place) in self.lines.iter_mut().zip(folded.bottoms.iter()) {
                    line.push_period(place.map_or(Dollars::NAN, |place| floors.price_at(place)), open);
                }
            }
            if open {
                folded = kept;
            }
        }
        write_locked(self.outputs(), exit)?;
        self.folded.keep(end.saturating_sub(1), version, folded);
        Ok(())
    }

    fn outputs(&mut self) -> Vec<&mut dyn AnyStoredVec> {
        self.lines
            .iter_mut()
            .map(|line| line as &mut dyn AnyStoredVec)
            .collect()
    }
}

/// What the lines keep of the days read.
#[derive(Clone, Copy, Default)]
struct Folded {
    /// The highest price so far.
    highest: f64,
    /// The visit since that high, once a day has ended in the rock.
    visit: Option<Visit>,
    /// The deepest place each bear has reached.
    bottoms: Bears<Option<f64>>,
}

#[derive(Clone, Copy)]
struct Visit {
    /// None for a visit in a year without a line.
    bear: Option<BearId>,
    /// The deepest place of its lows so far, those since its last day in the rock too.
    deepest: f64,
}

impl Folded {
    /// Reads a day: its lowest price (its log), its highest, whether it ended in the rock, and
    /// whether it's over (the open day is read again at each update).
    fn read(
        &mut self,
        day: usize,
        low: f64,
        high: f64,
        in_rock: bool,
        floors: &Floors,
        closed: bool,
    ) {
        if high > self.highest {
            self.highest = high;
            self.visit = None;
        }
        if self.visit.is_none() && in_rock {
            let year = Date::from(Day1::from(day)).year();
            let bear = BearId::ALL.iter().copied().find(|bear| bear.year() == year);
            // A visit after the last bear named would be missing from the series in silence.
            if closed && BearId::ALL.last().is_some_and(|last| year > last.year()) {
                warn!("Bedrock: the visit that began in {year} has no bear line: add it to Bears");
            }
            self.visit = Some(Visit {
                bear,
                deepest: f64::NEG_INFINITY,
            });
        }
        let Some(visit) = &mut self.visit else {
            return;
        };
        visit.deepest = visit.deepest.max(floors.place_of(low));
        if in_rock && let Some(bear) = visit.bear {
            let bottom = self.bottoms.select_mut(bear);
            *bottom = Some(bottom.map_or(visit.deepest, |bottom| bottom.max(visit.deepest)));
        }
    }
}

/// The logs of a day's floors, the highest first, under that of the edge above them: a tenth of what
/// was bought over the first floor was bought below it.
struct Floors([f64; FLOORS + 1]);

impl Floors {
    /// Where a price, by its log, stands: 0 at the edge above the floors, k at the k-th floor, a
    /// fraction of the way between two; under the last, as far below it as it is.
    fn place_of(&self, price: f64) -> f64 {
        let Self(edges) = self;
        let floor = edges[1..].iter().take_while(|&&edge| price <= edge).count();
        if floor == FLOORS {
            return FLOORS as f64 + edges[FLOORS] - price;
        }
        let height = edges[floor] - edges[floor + 1];
        // (Only the edge can meet the floor under it: a price between two floors has them apart.)
        floor as f64 + (edges[floor] - price) / if height == 0.0 { 1.0 } else { height }
    }

    /// The price at a place, to the cent.
    fn price_at(&self, place: f64) -> Dollars {
        let Self(edges) = self;
        let floor = (place.max(0.0) as usize).min(FLOORS);
        let under = place - floor as f64;
        let height = if floor == FLOORS { 1.0 } else { edges[floor] - edges[floor + 1] };
        Dollars::from(Cents::from(Dollars::from((edges[floor] - under * height).exp())))
    }
}
