# bitview_client

Synchronous Rust client for the [Bitview](https://bitview.space) Bitcoin analytics API.

Bitview is a free, open-source Bitcoin data server: on-chain metrics, blocks, mempool and mining data, with charts and an API, at [bitview.space](https://bitview.space) or beside your own Bitcoin Core node.

[crates.io](https://crates.io/crates/bitview_client) | [docs.rs](https://docs.rs/bitview_client)

## Installation

```bash
cargo add bitview_client
```

## Quick start

```rust,ignore
use bitview_client::{BitviewClient, Height, Index};

fn main() -> bitview_client::Result<()> {
    // Use the public API or point the client at a self-hosted Bitview server.
    let client = BitviewClient::new("https://bitview.space");

    let block_hash = client.get_block_hash_by_height(Height::new(800_000))?;

    // Typed, chainable series access.
    let prices = client
        .series()
        .price
        .close
        .by
        .day1()
        .last(30)
        .fetch()?;

    // Programmatic access when the series name is only known at runtime.
    let same_prices = client
        .series_endpoint("price_close", Index::Day1)
        .last(30)
        .fetch()?;

    Ok(())
}
```

## One number from many

The server works numbers out too, so a record, an average, a count or a ratio
takes one small answer instead of every day's value. `compute_series` takes a
[formula](https://bitview.space/api/#tag/series/GET/api/series/compute) over series names: `argmax` is the
highest value and its day, `mean(price_close)` an average, `market_cap / realized_cap`
a ratio for every day.

```rust,ignore
use bitview_client::{Date, Index};

// The day of 2024 whose transactions paid the most fees, and how much, in BTC.
let record = client.compute_series(
    "argmax(fees)",
    Some(Index::Day1),
    Some(Date::new(2024, 1, 1).into()),
    Some(Date::new(2025, 1, 1).into()),
    None,
)?;
// {"value": 1257.71544525, "row": 5588, "date": "2024-04-20"}
```

## Missing and undefined values

A value is `None` where it is missing (mostly a period before the first block) or
undefined (a NaN, or a ratio over zero). The types say exactly where:
`Option<T>` at the indexes where a value can be missing, and everywhere for value
types that can be undefined (floats, `Cents`, ratios, parts per million).

## Date and timestamp selectors

`date_range` and `timestamp_range` select the rows between two dates, in UTC, the
end's own row left out. They work by day, week and so on, and by block, with the
series at `Height`:

```rust,ignore
// The blocks of 1 January 2024: the fees each one collected, in BTC.
let blocks = client
    .series_endpoint("fees", Index::Height)
    .date_range(Date::new(2024, 1, 1), Date::new(2024, 1, 2))?
    .fetch()?;
// blocks.start is 823786, the first block's height
```

`get_date` and `get_timestamp` select the one row that holds a date, by day, week
and so on, and fail for a date before the first row. All four return a `Result`.

## Errors

An error answer from the server keeps its HTTP `status` and machine-readable `code` (an
`ErrorCode`) on `BitviewError`, next to the server's message; client-side failures (connection,
decoding, invalid selectors) have neither.

## Configuration

```rust,ignore
use bitview_client::{BitviewClient, BitviewClientOptions};

let client = BitviewClient::with_options(BitviewClientOptions {
    base_url: "https://bitview.space".to_string(),
    timeout_secs: 60,
});
```
