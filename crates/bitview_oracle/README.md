# bitview_oracle

**Version 7**

BTC/USD price oracle that derives the bitcoin price from round-dollar patterns in transaction outputs, with no exchange feed or external API. It tracks block by block from height 340,000 (January 2015) onward, starting from a seed price; bundled exchange prices cover the earlier heights.

Inspired by [UTXOracle](https://utxo.live/oracle/) by [@SteveSimple](https://x.com/SteveSimple), redesigned for per-block resolution and rolling operation; see the [comparison](#comparison-with-utxoracle) below.

## The signal

People buy bitcoin in round dollar amounts. Each purchase creates a transaction output whose satoshi value depends on the current price:

```
  $100 at  $50,000/BTC  →  200,000 sats
  $100 at $100,000/BTC  →  100,000 sats
```

Thousands of these round-dollar purchases happen every day: $10, $20, $50, $100, $200, $500. Plot every transaction output in a block on a log-scale histogram and clear spikes emerge at each round-dollar amount:

```
       $5  $10 $20 $50 $100 $200 $500  $1k       $5k $10k
        ↓   ↓   ↓   ↓    ↓    ↓    ↓    ↓         ↓   ↓
   │            ▌        ▌         ▌                  ▌
   │    ▌   █   █   ▌    █    ▌    █    █         ▌   █
   │   ▐█▌ ▐█▌  █▌  █   ▐█▌  ▐█   ▐█▌  ▐█▌  █    ▐█  ▐█▌
   │▄▄████▄███████▄▐█▌▄█████▄██▌▄█████▄███▄▐█▌▄▄▄███▄████▄▄
   └─────────────────────────────────────────────────────────→
                          log₁₀(satoshis)
```

On a log scale, when the price changes **all spikes shift together** by the same number of bins. A 2x price move always shifts the pattern by ~60 bins, whether bitcoin moves from $1k to $2k or from $50k to $100k:

```
  price × 2  →  sats ÷ 2  →  shift left by log₁₀(2) × 200 ≈ 60 bins

  $50k:  ···· █ ···· █ ···· █ ···· █ ····
  $100k: ·· █ ···· █ ···· █ ···· █ ······
              ◄── 60 bins ──►
```

The spacing between spikes is constant (set by the ratios between dollar amounts). Only the position changes. The oracle detects this pattern and reads the price from where it lands.

## How it works

The oracle follows the price block by block from a known seed. For every price of a decade, 200 of them 1.16% apart, it keeps a score over the last 12 blocks: how well their payments fit that price, less what it costs to get there from the answer before them. The price is picked by its score, its neighbours' and its distance from the last answer (step 4). One rule and one set of numbers hold for all heights; the filter alone changes, at height 630,000 (step 1).

For each new block:

### 1. Filter outputs

Skip the coinbase transaction, and skip every output of a transaction carrying an `OP_RETURN` output (that opcode, then only pushes): that transaction is protocol machinery, not a dollar-denominated payment, so its payout amounts are not price signal. Below height 630,000, also skip every output of a transaction with more than 100 outputs: a large fan-out is a batch payout (exchange sweep, mixer), not a round-dollar payment, and the thin early signal needs it removed. At and above height 630,000, the transaction fan-out cap relaxes to 250 outputs so dense-chain payment activity remains visible while very large fan-outs cannot dominate a block. Then exclude noisy outputs: P2TR ones (mostly protocol activity), dust below 1,000 sats, and amounts round in bitcoin: three digits or fewer and then zeros (0.04, 0.125 BTC), or within 0.1% of 1, 2, 3, 5 or 6 times a power of ten sats (of that round amount, exactly 0.1% included).

Round bitcoin amounts have to go because at some prices they line up exactly as round dollars do. At $2,512, 0.04 BTC is $100, 0.004 is $10 and 0.4 is $1,000: the oracle once held that price for days while the exchanges had left it.

### 2. Build a log-scale histogram

Each remaining output amount has a place on a scale of 2,400 bins spanning 12 decades, and is shared between the two bins it lies between, in proportion:

```
  place = log₁₀(sats) × 200       200 bins per decade
```

The shares are whole 256ths, to the nearest, so a payment added and taken out again leaves no trace. An amount from bin 2,399 up (over 9,885 BTC) is left out.

### 3. Weigh each price against the block

The oracle listens to 19 amounts: $1, 2, 3, 5, 10, 15, 20, 25, 30, 50, 100, 150, 200, 300, 500, 1,000, 2,000, 5,000 and 10,000. The fixed ratios between them make a fingerprint: at any price, each amount lands at a known distance from where $100 lands.

```
   $1       $5     $10          $50  $100  $200        $1k          $10k
    ↓        ↓      ↓            ↓     ↓     ↓          ↓             ↓
    ·────────·──────·────────────·─────·─────·──────────·─────────────·
  -400     -260   -200          -60    0    +60       +200          +400
                      bins from where $100 lands (rounded here)
```

At each of the 200 prices, each amount says how far its payments stand over what is usual around it. Its place falls between two bins, `log₁₀(dollars / 100) × 200` bins from the price's:

```
  b = what is usual at a bin: W / 25 / T × B + 0.02
      W, the payments of the last 12 blocks, this one included, in 25 bins:
      the bin and the 12 either side; T, all those 12 blocks' payments;
      B, all of this block's
  h = the block's payments in a bin, held to that bin's own limit: b + 2 at most
  n = h at the amount's place: read between its two bins, in proportion
  the amount's word = (n − b) / (b + 3), with b of the bin at the place,
                      or of the one just below it
```

A price's fit is the sum of its 19 words. The limit of `b + 2` gives one service that pays the same amount a hundred times one voice, not a hundred; the 3 keeps a payment or two where none are usual from saying much.

The pattern repeats at ten times the price, so it can't tell the decade. The last price does: the 200 bins looked at run from 100 below the last answer, rounded to a whole bin, to 99 above. Each block is weighed once, around the answer before it. To be added up in step 4, blocks whose 200 bins begin elsewhere are lined up by a bin's place in the decade, its number modulo 200.

### 4. Take the best way there

The window is the last 12 blocks, this one included (fewer for the first 11, from 340,000 on: it starts empty). Over them, from the answer before the first of them (rounded to a whole bin), a price's score is that of the best way to it: each block adds its fit where the way stands, and each bin moved costs a point. The decade is a circle: a way that leaves one end comes in at the other. From one block of the window to the next a way moves at most 3 bins (3.5%). Into the window's first block it may come from any distance, for the same point a bin, so the answer itself can move further in one block: it did by more than 3.5 bins in 248 of 634,803 blocks, 26 bins at most. This is the dynamic programming pitch trackers use on sound, another pattern that repeats at multiples.

For block 800,000, the window is blocks 799,989 to 800,000, the ways start from the answer at 799,988, and "the last answer" is 799,999's.

The answer's bin is the one where a second number is highest: its score, plus half of each neighbour's, less a quarter point per bin from the last answer (rounded to a whole bin), so two prices that fit about as well don't take turns.

Where in the bin the price lies is read off the payments themselves:

- Add up the window's payments bin by bin, each block's worth half the next one's.
- For each of the 19 amounts, take the seven bins around its place at the best bin: the nearest and the 3 either side. Each bin says a price: its own place less the amount's distance from $100. It says it with its payments, divided by the square root of all seven bins' payments, so a loud amount doesn't decide alone.
- The answer is the mean of those prices, in bins. One counts in full where the mean stands, less the further it lies, and not at all from 2 bins on: `1 − distance / 2`. The mean starts at the best bin and is taken again around its own result until it moves by less than 0.0001 bin, ten times at most.
- A mean more than 1.5 bins from the best bin speaks of another price: the best bin itself is then the answer. So it is when no payment counts.

An answer rests on the payments of 23 blocks (the window's 12, and the 11 before them that its first was weighed against) and on the answer before each of the window's 12. So an oracle that stopped is brought back from what is stored: `Oracle::new` with an answer, then `replay` of the 24 blocks after it (`REPLAY`, twice the window) with theirs, is the oracle that ran throughout, bit for bit.

### 5. Convert bin to price

A $100 purchase at price P produces `$100 / P × 10⁸` sats, which lands in bin:

```
  bin = log₁₀($100 / P × 10⁸) × 200
      = (2 + 8 − log₁₀(P)) × 200
      = (10 − log₁₀(P)) × 200
```

So the place where $100 purchases land is the price:

```
  price = 10^(10 − bin / 200)  dollars
```

## Input

`Oracle::process(&histogram)` takes one block's payments, a `[u32; 2400]` array in 256ths of a payment, and returns the new answer as a fractional bin.

The caller filters as it builds the histogram, by the [step 1](#1-filter-outputs) rules. `PaymentFilter::for_height(height).histogram(txs)` builds a block's from the outputs of all its transactions but the coinbase. A caller that keeps one as transactions come and go uses `PaymentFilter::MODERN.for_each_payment(outputs, emit)` with the histogram's `add` and `remove`.

The initial seed must be close to the real price at the starting height. The crate includes typed pre-oracle helpers for exchange prices at heights 0..340,000, made by `src/generate-prices.js` (its header says how); the seed at 339,999 keeps the price the measured path below starts from.

## The numbers

| Number | Value | Why |
|--------|-------|-----|
| Window | 12 blocks | long enough for a thin block, short enough to follow a crash |
| Moving | 1 point a bin; 3 bins at most between two blocks of the window | a price moves less than its echoes are apart |
| Staying | a quarter point a bin from the last answer | two prices as good don't take turns |
| Surroundings | 12 bins either side | what is usual around an amount |
| Limit, doubt | 2 and 3 payments | one loud amount doesn't decide |

They were chosen by how close the prices came to exchanges' in the odd years, 2015 to 2025. The even years were looked at between rounds: they raised two questions, whose answers were again chosen on the odd ones. So the accuracy below is measured on blocks the numbers were chosen with; only 974,803 to 981,245, 46 days read once after everything was frozen, are a clean test. There no day was 5% off, and the middle one was 0.11%. No exchange price enters the rule itself. Doubling or halving most of them moves the number of blocks more than 5% off by under 15%.

## Features

`schemars` adds JSON Schema derives to the histogram types (Bitview's server enables it for its oracle endpoints);
the default build does not depend on `schemars`.

## Comparison with UTXOracle

Both detect round dollar amounts in a log-scale histogram of output values; they make different engineering choices:

| | bitview_oracle | UTXOracle |
|---|---|---|
| Resolution | Per-block (~10 min); daily OHLC built downstream | Per-run consensus price + per-output intraday scatter |
| Operation | Rolling: the last 12 blocks, updates each block | Batch: processes a full day from scratch, stateless |
| Algorithm | Evidence per amount against its surroundings; the best way through the window's blocks | Multi-step: dual stencil → rough estimate → output-to-USD mapping → iterative convergence |
| Amounts | 19 round-USD amounts ($1 to $10k), each heard to a limit | 803-point Gaussian + weighted spike template targeting 17 round-USD amounts |
| Round BTC handling | Excluded from histogram entirely | Histogram bins smoothed by averaging neighbors |
| Output filtering | Per-tx OP_RETURN drop, then per-output: script type, dust threshold, round BTC | Per-tx: not coinbase, no OP_RETURN, exactly 2 outputs, ≤5 inputs, no same-day inputs, ≤500-byte witness |
| Validated from | Height 340,000 (January 2015) | Dec 15, 2023 |
| Language | Rust | Python |
| Dependencies | None (pure computation, caller provides block data) | bitcoin-cli + direct blk file reads |
| Bins per decade | 200 | 200 |

## Accuracy

Tested over 641,246 exchange-covered blocks after running the oracle from height 340,000 through height 981,245 (22 December 2026). Error is measured per block as distance from the oracle estimate to the exchange high/low range at that height. If the oracle falls within the range, the error is zero. The exchange tape is Bitview v0.1.9's prices through height 941,899 (2026-03-23), then Binance BTCUSDT minute candles built per block the same way (each block's open the previous block's minute close; its high and low over the minutes since; its close its own minute's), from [bitvieworg/price](https://github.com/bitvieworg/price).

### Per-block

| Metric | Value |
|--------|-------|
| Median error | 0.06% |
| 95th percentile | 0.77% |
| 99th percentile | 2.0% |
| 99.9th percentile | 5.3% |
| RMSE | 0.49% |
| Max error | 23.2% |
| Bias | +0.00 bins |
| Blocks > 5% error | 777 (0.121%) |
| Blocks > 10% error | 88 |
| Blocks > 20% error | 2 |

### Daily candles

Oracle daily OHLC built from per-block prices vs exchange daily OHLC:

| | Median | RMSE | Max |
|-------|--------|------|-----|
| Open | 0.15% | 0.73% | 28.9% |
| High | 0.38% | 0.73% | 8.6% |
| Low | 0.51% | 1.62% | 54.5% |
| Close | 0.19% | 0.82% | 29.0% |

### By year

| Year | Blocks | Median | RMSE | Max | >5% | >10% | >20% | Price range |
|------|--------|--------|------|-----|-----|------|------|-------------|
| 2015 | 51,182 | 0.14% | 0.60% | 12.5% | 133 | 17 | 0 | $198–$500 |
| 2016 | 54,851 | 0.20% | 0.51% | 10.0% | 47 | 1 | 0 | $351–$989 |
| 2017 | 55,928 | 0.23% | 1.05% | 16.9% | 361 | 37 | 0 | $0–$19,892 |
| 2018 | 54,498 | 0.13% | 0.64% | 13.4% | 64 | 6 | 0 | $3,129–$17,178 |
| 2019 | 54,232 | 0.10% | 0.53% | 15.0% | 81 | 10 | 0 | $3,338–$13,868 |
| 2020 | 53,222 | 0.05% | 0.40% | 23.2% | 53 | 11 | 2 | $3,858–$29,322 |
| 2021 | 52,686 | 0.00% | 0.38% | 14.6% | 29 | 6 | 0 | $27,678–$69,000 |
| 2022 | 53,188 | 0.00% | 0.21% | 6.8% | 4 | 0 | 0 | $15,460–$48,240 |
| 2023 | 53,999 | 0.01% | 0.17% | 6.4% | 4 | 0 | 0 | $16,490–$44,700 |
| 2024 | 53,473 | 0.02% | 0.18% | 7.0% | 1 | 0 | 0 | $38,555–$108,298 |
| 2025 | 53,082 | 0.03% | 0.15% | 4.4% | 0 | 0 | 0 | $74,409–$126,198 |
| 2026 | 50,905 | 0.03% | 0.15% | 4.7% | 0 | 0 | 0 | $40,833–$97,900 |

`src/accuracy.rs` holds the Max column: a figure that rests on the price says the worst year's so far and its own.

Against Coin Metrics' daily price, the day's last block is within 0.12% on half the 4,353 days since 22 January 2015, within 1.9% on 99% of them, and more than 5% off on 8.

**Where it is wrong.** The oracle reads payments, so it learns of a crash when people pay at the new price. The worst block, 621,415, came 23.2% over the exchanges on 13 March 2020, in the middle of the largest fall since 2015; the next ones are 10 March 2017 (16.9%), 22 December 2017 (15.7%) and 19 May 2021 (14.6%), each within hours of a sharp move. Seven of the 8 wrong days are of that kind: the price had moved in the last hours before midnight. On the eighth, 30 November 2017, people were paying at two prices at once, one of them eight hours old, and the old one won for two blocks, the day's last among them.

**Against version 6:** blocks more than 5% off 777, from 3,117; more than 10% off 88, from 1,232; RMSE 0.49%, from 0.95%. In 2020 the largest errors are worse: 11 blocks are more than 10% off, from 3, two of them more than 20%, from none, and its worst is 23.2%, from 11.6%. That is the first half hour of 13 March: exchanges had fallen from $5,700 to $4,700 in half an hour, and in the 12 blocks read, payments at the rate of four hours before, about $6,070, still fitted nearly as well as those at the new one, which lay four times as far from the last answers. The day's price is 0.8% off.

### Why no outlier smoothing?

Post-hoc smoothing, for example correcting any block whose price deviates more than 5% from both its neighbors, would improve the aggregate numbers. This is deliberately not done, for two reasons:

1. **Simplicity**: The oracle is a single forward pass with no lookback corrections. Adding smoothing means defining thresholds, neighbor windows, and replacement strategies, all of which add complexity for marginal gain.
2. **Finality**: Each block's price is produced once and never revised (unless the block itself is reorged). Downstream consumers can treat the oracle output as append-only. Smoothing would require retroactively changing already-published prices, breaking that property.

## Changelog

Algorithm changes are recorded in the workspace [changelog](../../docs/CHANGELOG.md); each one that changes a published price bumps `VERSION` so downstream consumers recompute stored prices.
