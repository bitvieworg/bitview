# bitview-client

Zero-dependency JavaScript/TypeScript client for the [Bitview](https://bitview.space) Bitcoin analytics API.

Bitview is a free, open-source Bitcoin data server: on-chain metrics, blocks, mempool and mining data, with charts and an API, at [bitview.space](https://bitview.space) or beside your own Bitcoin Core node.

[HTTP API](https://bitview.space/api/) | [Source](https://github.com/bitvieworg/bitview/tree/main/modules/bitview-client)

AI clients can use the same API through the official stateless, read-only MCP
endpoint at [bitview.space/mcp](https://bitview.space/mcp). No authentication
is required.

## Getting it

Nothing to install. A web page imports it from the server it asks, so the two always match:

```javascript
import { BitviewClient } from 'https://bitview.space/modules/bitview-client/index.js';
```

Your own Bitview serves its own at the same path. For Node.js, Bun or a bundler, or to stay on one
version, copy `index.js` and `core.js` (which it imports) from a
[release](https://github.com/bitvieworg/bitview/releases)'s `modules/bitview-client` into your
project, and import `./index.js`. They depend on nothing else. A page that only makes requests
(`get`, `post`) can import `core.js` alone, for its `BitviewClientBase`.

In TypeScript, copy the files and set `allowJs`: the types are in their comments.

Releases after 0.14.0 are not on npm.

## Quick start

```javascript
import { BitviewClient } from 'https://bitview.space/modules/bitview-client/index.js';

// Use the public API or point the client at a self-hosted Bitview server.
const client = new BitviewClient('https://bitview.space');

// Mempool.space-compatible blockchain endpoints.
const blockHash = await client.getBlockHashByHeight(800000);
const tx = await client.getTx(
  'a1075db55d416d3ca199f55b6084e2115b9345e16c5cf302fc80e9d5fbf5d48d',
);

// Path parameters stay positional; query parameters share the request options object.
const distribution = await client.getUrpd('all', '2025-01-01', {
  agg: 'log100',
  weight: 'none',
  cache: false,
});
const matches = await client.searchSeries({ q: 'realized price', limit: 5 });

// Typed, chainable series access.
const prices = await client.series.price.close.by.day1
  .last(30)
  .fetch();

// Programmatic access when the series name is only known at runtime.
const samePrices = await client
  .seriesEndpoint('price_close', 'day1')
  .last(30)
  .fetch();
```

Series endpoints support `first(n)`, `last(n)`, `slice(start, end)`, `get(i)`,
`skip(n).take(m)`, `fetchCsv()`, `len()`, and `version()`. They are also
thenable, so `await endpoint.last(30)` is equivalent to calling `.fetch()`.

`slice` takes dates too, in UTC, and leaves out the end's own row. It works by day,
week and so on, and by block, with the series at `height`:

```javascript
// The blocks of 1 January 2024: the fees each one collected, in BTC.
const blocks = await client
  .seriesEndpoint('fees', 'height')
  .slice(new Date('2024-01-01'), new Date('2024-01-02'));
// blocks.start is 823786, the first block's height
```

The server sends values without their dates. At a calendar index (`minute10` to
`year10`), an answer works them out for you: `dates()`, `dateEntries()` and
`toDateMap()`. To get dates from the server, in a CSV file for instance, ask for
`date` or `timestamp` as a series beside yours:

```javascript
const csv = await client.getSeriesBulk({
  series: 'date,realized_price',
  index: 'day1',
  start: -3,
  format: 'csv',
});
// date,realized_price
// 2026-12-21,49735.82
// ...
```

`date` is served at `day1` and longer periods; `timestamp` (Unix seconds) also
at `height` and at periods shorter than a day.

The server works numbers out too, so a record, an average, a count or a ratio
takes one small answer instead of every day's value. `computeSeries` takes a
[formula](https://bitview.space/api/#tag/series/GET/api/series/compute) over series names: `argmax` is the
highest value and its day, `mean(price_close)` an average, `market_cap / realized_cap`
a ratio for every day.

```javascript
// The day of 2024 whose transactions paid the most fees, and how much, in BTC.
const record = await client.computeSeries({
  formula: 'argmax(fees)',
  index: 'day1',
  start: '2024-01-01',
  end: '2025-01-01',
});
// { value: 1257.71544525, row: 5588, date: '2024-04-20' }
```

Every answer also has `indexes()`, `entries()` and `toMap()`, and iterates as
`[position, value]` pairs. `client.indexToDate(index, i)` and
`client.dateToIndex(index, date)` turn a position into a date and back.

`client.getAddressPayloadHashPrefixMatches(type, payload, nibbles)` looks up an
address without telling the server which one it is. `type` is the address's kind and
`payload` the bytes it encodes. The method hashes those bytes on your side and sends
only the first `nibbles` hex digits of the hash. The answer lists up to 100 addresses
whose hash starts with those digits, and `truncated` says whether there are more.

A failed request throws a `BitviewError`, with the server's `status` and `code`.

A value is `null` where it is missing (mostly a period before the first block) or
undefined (a NaN, or a ratio over zero). The types say exactly where:
`T | null` at the indexes where a value can be missing, and everywhere for value
types that can be undefined (floats, `Cents`, ratios, parts per million).

Pass an options object to configure request behavior:

```javascript
const client = new BitviewClient({
  baseUrl: 'https://bitview.space',
  timeout: 10_000,
  browserCache: true,
  memCache: 100,
});
```

The memory cache retains parsed responses by URL and ETag. Node.js sends
`If-None-Match` when it retains a response. A `304` reuses the parsed value
without downloading or parsing another body.
Browsers handle HTTP revalidation themselves, preserving their HTTP cache and
avoiding extra CORS preflights. Changed responses are parsed and replace the cached value.

A GET the server fails (a 5xx from 502 up, or no answer: network error or the
client's `timeout`, which bounds each try) is asked again on its own: after a
second, then doubling, jittered and never sooner than the server's `Retry-After`
in seconds, or at once when the device comes back online, while the next try
would start within a minute of the call. Then the call throws the last failure.
Calls are independent: one failing route never holds up another. The call's
`signal` ends its wait at once. A POST is never sent twice.
