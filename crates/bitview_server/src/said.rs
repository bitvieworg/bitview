//! What a block's, a transaction's or an address's page says as served, for whoever reads it without running its script:
//! a few sentences, each figure with the day and the block it holds for, that stay true once kept. So none counts
//! confirmations or says what is spent, and none repeats a text somebody put on the chain.

use std::time::{Duration, Instant};

use bitview_primitives::{Address, Height, Sats, Timestamp, VSize};
use bitview_query::{AddressFacts, BlockFacts, BlockName, Error, Query, Result, TxFacts, grouped};
use bitview_website::Said;
use jiff::Timestamp as JiffTimestamp;
use tracing::error;

use crate::AppState;

/// How long a page waits for its sentences, past which it goes without: they are worth having only at once.
const WAIT: Duration = Duration::from_millis(500);

impl AppState {
    /// What is at `/explorer/<kind>/<id>`.
    pub async fn said(self, kind: &'static str, id: String) -> Said {
        let gate = self.chain().admission;
        if gate.available_permits() == 0 {
            return Said::Unknown;
        }
        let query = self.query.with_deadline(Instant::now() + WAIT);
        let said = query.read(Some(gate), move |q| say(q, kind, &id)).await;
        said.unwrap_or_else(|error| match error {
            Error::NotFound(_) | Error::OutOfRange(_) | Error::InvalidAddress(_) | Error::InvalidNetwork => Said::Nothing,
            // (An address of a type to come: the page says so.)
            Error::UnsupportedType(_) => Said::PLAIN,
            // (Behind the node, in a reorg, without a mempool or busy: no fault to log.)
            Error::StateUpdating(_) | Error::MempoolNotAvailable | Error::ReadTimeout => Said::Unknown,
            error => {
                error!("The page of a place ({kind}) went without its sentences: {error}");
                Said::Unknown
            }
        })
    }
}

fn say(q: &Query, kind: &str, id: &str) -> Result<Said> {
    let (sentences, settled) = match kind {
        "block" => {
            let name = match id.parse::<u32>() {
                Ok(height) if id.len() < 64 => BlockName::Height(Height::new(height)),
                _ => BlockName::Hash(id.parse()?),
            };
            let block = q.block_facts(name)?;
            (block_sentences(&block), block.settled)
        }
        "tx" => {
            let tx = q.tx_facts(&id.parse().map_err(|_| Error::Internal("a place that is no txid"))?)?;
            (tx_sentences(&tx), matches!(tx, TxFacts::Mined { settled: true, .. }))
        }
        "address" => (address_sentences(&q.address_facts(&id.parse::<Address>()?)?), false),
        _ => return Err(Error::Internal("not a kind of place")),
    };
    Ok(Said::Sentences { sentences, settled })
}

fn block_sentences(block: &BlockFacts) -> Vec<String> {
    let BlockFacts { height, time, tx_count, miner, reward, fees, .. } = block;
    let miner = miner.map_or_else(String::new, |name| format!(", {name} by the mark it left,"));
    // (A miner may take less than its due, its fees too: what it took then has no such parts.)
    let parts = u64::from(*reward)
        .checked_sub(u64::from(*fees))
        .map_or_else(String::new, |new| format!(": {} new and {} in fees", btc(Sats::from(new)), btc(*fees)));
    vec![
        format!("Bitcoin block {} is dated {}.", grouped(**height), minute(*time)),
        format!("It holds {}.", counted(*tx_count, "transaction")),
        format!("Its miner{miner} was paid {} BTC{parts}.", btc(*reward)),
    ]
}

fn tx_sentences(tx: &TxFacts) -> Vec<String> {
    let now = || minute(Timestamp::now());
    match tx {
        TxFacts::Mined { height, time, outputs, paid_out, fee, .. } => vec![
            format!("This transaction is in block {}, dated {}.", grouped(**height), minute(*time)),
            match fee {
                Some((fee, vsize)) => format!(
                    "It paid out {} BTC to {}, change included, for a fee of {} ({} sat/vB).",
                    btc(*paid_out),
                    counted(outputs, "output"),
                    counted(u64::from(*fee), "sat"),
                    rate(*fee, *vsize)
                ),
                None => format!("It is the block's payment to its miner: {} BTC.", btc(*paid_out)),
            },
        ],
        TxFacts::Waiting => vec![format!("This transaction was waiting for a block on {}.", now())],
        TxFacts::Replaced { by } => vec![format!("As of {}, another transaction had replaced this one: {by}.", now())],
        TxFacts::Unseen => vec![
            format!("This server's Bitcoin node didn't see this transaction on {}.", now()),
            "It may be waiting elsewhere, have been replaced by another, or not exist.".to_owned(),
        ],
    }
}

fn address_sentences(AddressFacts { stats, height, time, waiting }: &AddressFacts) -> Vec<String> {
    let block = format!("{} ({})", grouped(**height), day(*time));
    let waiting = (*waiting > 0).then(|| {
        let was = if *waiting == 1 { "was" } else { "were" };
        format!("{} with this address {was} waiting for a block on {}.", counted(waiting, "transaction"), minute(Timestamp::now()))
    });
    // (What waits comes first where it is all there is: the first sentence is the one a preview shows.)
    if stats.tx_count == 0 {
        return waiting.into_iter().chain([format!("No block up to {block} had used this address.")]).collect();
    }
    let used = [
        format!("This address held {} BTC at block {block}.", btc(stats.balance)),
        format!(
            "It had received {} BTC and sent {} BTC, in {}.",
            btc(stats.funded_txo_sum),
            btc(stats.spent_txo_sum),
            counted(stats.tx_count, "transaction")
        ),
    ];
    used.into_iter().chain(waiting).collect()
}

/// `3,050 transactions`, `1 transaction`.
fn counted(count: impl ToString, noun: &str) -> String {
    let count = grouped(count);
    let plural = if count == "1" { "" } else { "s" };
    format!("{count} {noun}{plural}")
}

/// `158`, `15.3`, `1.02`: the digits the page gives a rate (`rateNum`, modules/fee-rate).
fn rate(fee: Sats, vsize: VSize) -> String {
    let rate = f64::from(fee) / f64::from(vsize);
    let parts = match rate {
        ..1.0 => 1000.0,
        ..10.0 => 100.0,
        ..100.0 => 10.0,
        _ => 1.0,
    };
    grouped((rate * parts).round() / parts)
}

/// Every satoshi of an amount, in bitcoin: `40.75061499`, `3.125`, `0`.
fn btc(sats: Sats) -> String {
    let sats = u64::from(sats);
    let whole = u64::from(Sats::ONE_BTC);
    let written = format!("{}.{:08}", sats / whole, sats % whole);
    grouped(written.trim_end_matches('0').trim_end_matches('.'))
}

/// `20 April 2024`.
fn day(time: Timestamp) -> String {
    JiffTimestamp::from(time).strftime("%-d %B %Y").to_string()
}

/// `20 April 2024, 00:09 UTC`.
fn minute(time: Timestamp) -> String {
    JiffTimestamp::from(time).strftime("%-d %B %Y, %H:%M UTC").to_string()
}
