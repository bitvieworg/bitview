# <a href="https://bitview.space"><img src="../website/assets/logo/logo.svg" width="30" height="30" align="absmiddle" alt="" /></a> Bitview

**Bitview reads every Bitcoin block and turns it into charts and data.** It is a free, open-source Bitcoin data server:
use it at [bitview.space](https://bitview.space), [call its API](#call-the-api),
[connect an AI assistant](#connect-an-ai-assistant) or [run your own](#run-your-own).

<a href="https://bitview.space/bedrock/"><img src="../website/assets/cards/bedrock.jpg" width="100%" alt="Bedrock, one of Bitview's apps: Bitcoin's price as a white line over ground made of water, sand and rock. The price has rarely been down on the rock." /></a>

## Open an app

Free and live, with no account. [See them all →](https://bitview.space)

<a href="https://bitview.space/explorer/"><img src="../website/assets/cards/explorer.jpg" width="49%" alt="Explorer: what it costs to get into the next block, and every block, transaction and address" /></a>
<a href="https://bitview.space/exposed/"><img src="../website/assets/cards/exposed.jpg" width="49%" alt="Exposed: how much bitcoin would be at risk first if a quantum computer broke Bitcoin's signatures" /></a>
<a href="https://bitview.space/oracle/"><img src="../website/assets/cards/oracle.jpg" width="49%" alt="Oracle: Bitcoin's price, read from the chain alone, with no exchange" /></a>
<a href="https://bitview.space/studio/"><img src="../website/assets/cards/studio.jpg" width="49%" alt="Studio: chart any of Bitview's metrics, compare them and share the link" /></a>

## Call the API

```bash
curl https://bitview.space/api/series/realized_price/day1/latest
```

```json
49741.06
```

This is the realized price: the average price at which the coins now held last moved. At the end of 22 December
2026 it was $49,741.06.

Over 34,000 on-chain metrics come with their whole history, as JSON or CSV. They include metrics that Glassnode and
CryptoQuant sell, such as MVRV and SOPR. Blocks, transactions, addresses, fees and the mempool use the same paths as
mempool.space's API. There is no key and no rate limit.

A metric's values come with no dates beside them. The dates are a metric of their own, `date`: ask for both at once.

```bash
curl 'https://bitview.space/api/series/bulk?series=date,realized_price&index=day1&start=-3&format=csv'
```

```text
date,realized_price
2026-12-21,49735.82
2026-12-22,49741.06
2026-12-23,49679.27
```

The last row is today so far.

`timestamp` gives the time in Unix seconds instead. It also works by the hour (`index=hour1`) and by block
(`index=height`).

[API docs](https://bitview.space/api/) · [Every metric](https://bitview.space/catalog/) ·
[OpenAPI](https://bitview.space/openapi.json) · [llms.txt](https://bitview.space/llms.txt)

## Connect an AI assistant

Give Claude, ChatGPT, Cursor or any other assistant the address of Bitview's MCP server, then ask about Bitcoin in plain
words. It needs no sign-in and can only read. [How to add it →](https://bitview.space/mcp)

```text
https://bitview.space/mcp
```

## Run your own

You can run all of bitview.space on your own Mac or Linux machine, beside your own Bitcoin node.

| You need | |
|---|---|
| **Computer** | A Mac or a Linux machine with at least 16 GB of memory |
| **Bitcoin Core** | Running on the same machine, fully synced, not pruned, with `server=1` in `bitcoin.conf` |
| **Free disk** | About 260 GiB for Bitview, which keeps about 200 of it after the first sync, and 850 GiB for Bitcoin Core (December 2026). Both grow: [today's figures](https://bitview.space/self-host/). |
| **Time** | About half an hour for Bitview's first sync on a recent Mac [with a fast SSD](https://bitview.space/benchmarks/) |

Install [Rust](https://rustup.rs), then build Bitview and start it (on Linux, install a C compiler and Git first: `sudo apt install build-essential git` on Debian or Ubuntu):

<!-- install -->
```bash
rustup update && RUSTFLAGS="-C target-cpu=native" cargo install --locked bitviewd --tag v2026.12.3 --git https://github.com/bitvieworg/bitview
bitviewd
```
<!-- /install -->

Then open [localhost:3110](http://localhost:3110): it says what Bitview is doing, then becomes the site. [Full guide](https://bitview.space/self-host/) ·
[Settings](../crates/bitviewd) · [Paid hosting](./PROFESSIONAL_HOSTING.md)

## Who uses it, who pays for it

<!-- used by -->
Used by <a href="https://sparrowwallet.com/"><picture><source media="(prefers-color-scheme: dark)" srcset="used-by/sparrowwallet-dark.png" /><img src="../website/assets/used-by/sparrowwallet.png" width="24" height="24" align="absmiddle" alt="" /></picture> Sparrow Wallet</a>&emsp;
<a href="https://www.lookintobitcoin.com/"><picture><source media="(prefers-color-scheme: dark)" srcset="used-by/lookintobitcoin-dark.png" /><img src="../website/assets/used-by/lookintobitcoin.png" width="156" height="19" align="absmiddle" alt="Look Into Bitcoin" /></picture></a>&emsp;
<a href="https://www.checkonchain.com/"><picture><source media="(prefers-color-scheme: dark)" srcset="../website/assets/used-by/checkonchain-dark.svg" /><img src="../website/assets/used-by/checkonchain.svg" width="107" height="25" align="absmiddle" alt="Checkonchain" /></picture></a>&emsp;
<a href="https://thebitcoinlayer.com/"><picture><source media="(prefers-color-scheme: dark)" srcset="used-by/thebitcoinlayer-dark.png" /><img src="../website/assets/used-by/thebitcoinlayer.png" width="69" height="29" align="absmiddle" alt="The Bitcoin Layer" /></picture></a>&emsp;
<a href="https://www.criptonoticias.com/"><img src="../website/assets/used-by/criptonoticias.png" width="153" height="22" align="absmiddle" alt="CriptoNoticias" /></a>&emsp;
<a href="https://newhedge.io/"><picture><source media="(prefers-color-scheme: dark)" srcset="used-by/newhedge-dark.svg" /><img src="../website/assets/used-by/newhedge.svg" width="137" height="19" align="absmiddle" alt="Newhedge" /></picture></a>&emsp;
<a href="https://axeladlerjr.com/"><picture><source media="(prefers-color-scheme: dark)" srcset="used-by/axeladlerjr-dark.svg" /><img src="../website/assets/used-by/axeladlerjr.svg" width="153" height="20" align="absmiddle" alt="Axel Adler Jr" /></picture></a>&emsp;
<a href="https://secretsatoshis.com/">Secret Satoshis</a>&emsp;
<a href="https://www.bitcoinaddict.com/"><picture><source media="(prefers-color-scheme: dark)" srcset="used-by/bitcoinaddict-dark.png" /><img src="../website/assets/used-by/bitcoinaddict.png" width="113" height="30" align="absmiddle" alt="Bitcoin Addict Thailand" /></picture></a>&emsp;
<a href="https://blockunity.io/"><picture><source media="(prefers-color-scheme: dark)" srcset="used-by/blockunity-dark.png" /><img src="../website/assets/used-by/blockunity.png" width="150" height="13" align="absmiddle" alt="Blockunity" /></picture></a>&emsp;
<a href="https://qfilabs.substack.com/"><img src="../website/assets/used-by/qfilabs.png" width="22" height="22" align="absmiddle" alt="" /> QFI Labs</a>&emsp;
<a href="https://glimpse.markets/"><picture><source media="(prefers-color-scheme: dark)" srcset="used-by/glimpse-dark.svg" /><img src="../website/assets/used-by/glimpse.svg" width="92" height="25" align="absmiddle" alt="Glimpse" /></picture></a>&emsp;
<a href="https://bitview.space/sponsors/who-builds-on-it/">and 31 more →</a>
<!-- /used by -->

<!-- sponsors -->
Sponsored by <a href="https://www.checkonchain.com/"><picture><source media="(prefers-color-scheme: dark)" srcset="../website/assets/used-by/checkonchain-dark.svg" /><img src="../website/assets/used-by/checkonchain.svg" width="107" height="25" align="absmiddle" alt="Checkonchain" /></picture></a>&emsp;<a href="https://bitview.space/sponsors/">Become a sponsor →</a>
<!-- /sponsors -->

Supported by [OpenSats](https://opensats.org/) since December 2024. Donations came from:

<a href="https://x.com/_Checkmatey_"><img src="donors/checkmatey.png" width="50" height="50" alt="Checkmatey" title="Checkmatey" /></a>
<a href="https://x.com/JohanMBergman"><img src="donors/johanmbergman.png" width="50" height="50" alt="Johan Bergman" title="Johan Bergman" /></a>
<a href="https://x.com/alonshvartsman"><img src="donors/alonshvartsman.png" width="50" height="50" alt="Alon Shvartsman" title="Alon Shvartsman" /></a>
<a href="https://x.com/clearmined1"><img src="donors/clearmined1.png" width="50" height="50" alt="ClearMined" title="ClearMined" /></a>
<a href="https://x.com/PositiveCrypto"><img src="donors/positivecrypto.png" width="50" height="50" alt="Philip Swift" title="Philip Swift" /></a>

Donate bitcoin to this address ([QR code](./qr.png)):

```text
bc1pkqvzn3pepug695xtvwmpm0sjd6n9j55v792cwfruzkqzrf2jn47s3hq0ts
```

## For developers

Clients: `npm install bitview-client` · `pip install bitview-client` · `cargo add bitview_client`

| Folder | What is in it |
|---|---|
| [`crates`](../crates) | The server, in Rust. Some parts can be used alone, such as [`bitview_reader`](../crates/bitview_reader) for block files |
| [`website`](../website) | The site and its apps, in plain JavaScript |
| [`examples`](../examples/custom_plugin) | How to add a metric of your own |
| [`docs`](.) | [How it fits together](./ARCHITECTURE.md), [what each release changed](./CHANGELOG.md) |

[How to contribute](./CONTRIBUTING.md) · [Report a security problem](./SECURITY.md)

[Discord](https://discord.gg/WACpShCB7M) · [X](https://x.com/_bitview_) ·
[support@bitview.space](mailto:support@bitview.space)

## License

[MIT](../LICENSE). Bitview was formerly the Bitcoin Research Kit (BRK).
