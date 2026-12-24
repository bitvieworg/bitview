# bitview-client

Zero-dependency Python client for the [Bitview](https://bitview.space) Bitcoin analytics API.

Bitview is a free, open-source Bitcoin data server: on-chain metrics, blocks, mempool and mining data, with charts and an API, at [bitview.space](https://bitview.space) or beside your own Bitcoin Core node.

Requires Python 3.9+.

[PyPI](https://pypi.org/project/bitview-client/) | [HTTP API](https://bitview.space/api/) | [Source](https://github.com/bitvieworg/bitview/tree/main/packages/bitview_client)

AI clients can use the same API through the official stateless, read-only MCP
endpoint at [bitview.space/mcp](https://bitview.space/mcp). No authentication
is required.

## Installation

```bash
pip install bitview-client
# or
uv add bitview-client
```

You can also copy [`bitview_client/__init__.py`](./bitview_client/__init__.py)
into a project. The client has no runtime dependencies; Pandas and Polars are
only needed for their optional conversion helpers.

## Quick start

```python
from bitview_client import BitviewClient

# Use the public API or point the client at a self-hosted Bitview server.
client = BitviewClient("https://bitview.space")

# Mempool.space-compatible blockchain endpoints.
block_hash = client.get_block_hash_by_height(800000)
tx = client.get_tx(
    "a1075db55d416d3ca199f55b6084e2115b9345e16c5cf302fc80e9d5fbf5d48d"
)

# Typed, chainable series access.
prices = (
    client.series.price.close.by.day1()
    .tail(30)
    .fetch()
)

# Programmatic access when the series name is only known at runtime.
same_prices = client.series_endpoint("price_close", "day1").tail(30).fetch()
```

Series endpoints support integer and date slices, `head(n)`, `tail(n)`,
`skip(n).take(m)`, `fetch_csv()`, `len()`, and `version()`.

A slice between two dates, in UTC, leaves out the end's own row. It works by day,
week and so on, and by block, with the series at `height`:

```python
from datetime import date

# The blocks of 1 January 2024: the fees each one collected, in BTC.
fees = client.series_endpoint("fees", "height")
blocks = fees[date(2024, 1, 1):date(2024, 1, 2)].fetch()
# blocks.start is 823786, the first block's height
```

The server sends values without their dates. At a calendar index (`minute10` to
`year10`), an answer works them out for you: `dates()`, `date_items()`,
`to_date_dict()`, and a `date` column from `to_pandas()` and `to_polars()`. To
get dates from the server, in a CSV file for instance, ask for `date` or
`timestamp` as a series beside yours:

```python
csv = client.get_series_bulk(
    series="date,realized_price", index="day1", start=-3, format="csv"
)
print(csv)
# date,realized_price
# 2026-12-21,49735.82
# ...
```

`date` is served at `day1` and longer periods; `timestamp` (Unix seconds) also
at `height` and at periods shorter than a day.

The server works numbers out too, so a record, an average, a count or a ratio
takes one small answer instead of every day's value. `compute_series` takes a
[formula](https://bitview.space/api/#tag/series/GET/api/series/compute) over series names: `argmax` is the
highest value and its day, `mean(price_close)` an average, `market_cap / realized_cap`
a ratio for every day.

```python
# The day of 2024 whose transactions paid the most fees, and how much, in BTC.
record = client.compute_series(
    formula="argmax(fees)", index="day1", start="2024-01-01", end="2025-01-01"
)
# {'value': 1257.71544525, 'row': 5588, 'date': '2024-04-20'}
```

Every answer also has `indexes()`, `items()` and `to_dict()`, iterates as
`(position, value)` pairs, and converts with `to_pandas()` or `to_polars()`.
`client.index_to_date(index, i)` and `client.date_to_index(index, date)` turn a
position into a date and back.

`client.get_address_payload_hash_prefix_matches(type, payload, nibbles)` looks up an
address without telling the server which one it is. `type` is the address's kind and
`payload` the bytes it encodes. The method hashes those bytes on your side and sends
only the first `nibbles` hex digits of the hash. The answer lists up to 100 addresses
whose hash starts with those digits, and `truncated` says whether there are more.

A failed request raises a `BitviewError`, with the server's `status` and `code`.

A value is `None` where it is missing (mostly a period before the first block) or
undefined (a NaN, or a ratio over zero). The type hints say exactly where:
`Optional` at the indexes where a value can be missing, and everywhere for value
types that can be undefined (floats, `Cents`, ratios, parts per million).
