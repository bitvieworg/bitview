// Auto-generated Bitview JavaScript client
// Do not edit manually

/**
 * How a series' values combine over time.
 *
 * @typedef {(("flow")|("level")|("cumulative"))} Accumulation
 */
/**
 * Bitcoin address, or the hex public key of a P2PK output.
 *
 * @typedef {string} Address
 */
/**
 * The addresses whose balance falls in one band, and those holding its lowest balance or more.
 *
 * @typedef {Object} AddressBalanceBand
 * @property {Bitcoin} min - The band's lowest balance, in BTC: 0 for addresses holding only zero-value outputs, then 1
 *   satoshi and each power of ten.
 * @property {Bitcoin} max - The next band's lowest balance, which this band's balances stay under, in BTC. The last
 *   band's is the 21M BTC cap.
 * @property {AddressHoldings} within - The addresses holding `min` up to, not including, `max`.
 * @property {AddressHoldings} atLeast - The addresses holding `min` or more.
 */
/**
 * Every funded address after a block, by balance: each band of balances, and all addresses from
 * its lowest balance up. An address isn't a person: an exchange keeps many people's coins at one,
 * and one person can use many.
 *
 * @typedef {Object} AddressBalances
 * @property {Height} height
 * @property {BlockHash} hash
 * @property {Date} date - UTC date of the represented block's monotonic timestamp (the running maximum of block
 *   times).
 * @property {number} count - Number of funded addresses.
 * @property {Bitcoin} supply - BTC they hold.
 * @property {AddressBalanceBand[]} bands - The 15 bands, from the lowest balances.
 */
/**
 * Every funded address after a block, by address type, exposure, the calendar year it last
 * signed and balance.
 *
 * @typedef {Object} AddressBreakdown
 * @property {Height} height
 * @property {BlockHash} hash
 * @property {Date} date - UTC date of the represented block's monotonic timestamp (the running maximum of block
 *   times).
 * @property {number} count - Number of funded addresses.
 * @property {Bitcoin} supply - BTC they hold.
 * @property {number} outputs - Unspent outputs these addresses hold.
 * @property {Bitcoin[]} edges - The balance bins' edges in BTC: bin `i` holds balances from `edges[i]` up to, not
 *   including, `edges[i + 1]`. Bin 0 is the zero balance (addresses holding only zero-value
 *   outputs); the others cover 1 satoshi to the 21M BTC cap, 16 a decade: edges at 10^(k/16)
 *   satoshis rounded, each listed once, so every power of ten is one and the lowest bins are a
 *   satoshi or two wide. The last edge is the cap.
 * @property {AddressBreakdownGroup[]} groups - The groups holding any address, by type, hidden before exposed, then by year.
 */
/**
 * Columnar balance bins of a group.
 *
 * @typedef {Object} AddressBreakdownBins
 * @property {number[]} bin - The bin's index into `edges`.
 * @property {number[]} count - Number of addresses in the bin.
 * @property {Bitcoin[]} supply - BTC they hold.
 * @property {number[]} outputs - Unspent outputs these addresses hold.
 */
/**
 * The funded addresses of one type, exposure and last-signed year, by balance bin.
 *
 * @typedef {Object} AddressBreakdownGroup
 * @property {AddressTypeId} type
 * @property {boolean} exposed - Whether their public key is exposed: shown on the chain, as a pay-to-key or Taproot
 *   address's always is and any other's is once it spent.
 * @property {number} lastSignedYear - UTC calendar year, of the block's monotonic time, the address last signed: its last spend,
 *   or its first funding if it never spent. Funding an address more keeps its year; one
 *   emptied and funded again counts from that funding.
 * @property {number} count - Number of addresses in the group.
 * @property {Bitcoin} supply - BTC they hold.
 * @property {number} outputs - Unspent outputs these addresses hold.
 * @property {AddressBreakdownBins} bins - The bins holding any of them, as columns from the lowest balances.
 */
/**
 * Address statistics on the blockchain (confirmed transactions only)
 *
 * Based on mempool.space's format with type_index extension.
 *
 * @typedef {Object} AddressChainStats
 * @property {Sats} balance - Current confirmed balance in satoshis
 * @property {number} fundedTxoCount - Total number of transaction outputs that funded this address
 * @property {Sats} fundedTxoSum - Total amount in satoshis received by this address across all funded outputs
 * @property {number} spentTxoCount - Total number of transaction outputs spent from this address
 * @property {Sats} spentTxoSum - Total amount in satoshis spent from this address
 * @property {number} txCount - Total number of confirmed transactions involving this address
 * @property {?TypeIndex} typeIndex - Index of this address within its type on the blockchain, null for an address without
 *   confirmed activity
 * @property {?Dollars} realizedPrice - Realized price (average cost basis) in USD
 */
/**
 * Whether an address's public key is on show, and the first reason it is.
 *
 * @typedef {Object} AddressExposed
 * @property {boolean} exposed - `true` when Bitview finds the key shown on the chain or in the mempool. `false` says only
 *   that it isn't in the places Bitview looks: `unchecked` names the others.
 * @property {?ExposedBy} by - The first reason that applies, `null` when not exposed.
 * @property {Unchecked[]} unchecked - Where the key could be on show without this answer knowing. Empty when `exposed` is `true`
 *   (nothing left to find) and for a `p2a` address (it has no key).
 */
/**
 * @typedef {Object} AddressHashPrefixMatches
 * @property {AddressOutputType} addressType
 * @property {string} prefix - The requested prefix, lowercased.
 * @property {boolean} truncated
 * @property {Address[]} addresses
 */
/**
 * JSON response of `GET /api/address/{address}/history`: an address's payments, newest first, or oldest first with
 * `order=oldest`.
 *
 * @typedef {Object} AddressHistory
 * @property {Address} address
 * @property {number} openingSat - The address's balance before the oldest row, in satoshis. `null` when it isn't known.
 * @property {number} closingSat - The address's balance after the newest row, in satoshis: `opening_sat` plus every `change_sat`. `null` when
 *   it isn't known.
 * @property {boolean} more - Whether more rows of what was asked are left, older ones, or with `order=oldest` newer ones: ask again with
 *   `after_txid`, the last row's `txid`. Rows not in a block yet are all on one page: the first, or with `order=oldest`
 *   the last.
 * @property {string[]} columns - The name of each cell of a row.
 * @property {*[][]} rows - One row per transaction that pays the address or spends from it, in the order asked, its cells in the order of
 *   `columns`. `null` is no value, never zero.
 * @property {{ [key: string]: string }} unit - What each column holds, by its name.
 * @property {Object} unfinished - The first rows, or with `order=oldest` the last, when their transactions aren't in a block yet: they can still
 *   change or go. `null` when every row is in a block.
 * @property {number} waitingLeftOut - How many payments not in a block yet are left out of the page they belong on: all of them when there are more than
 *   100, else 0. (Those an `end` leaves out aren't counted.)
 * @property {?string=} note - That payments not in a block yet are left out, when some are; how far off exchanges' prices Bitview's
 *   own can be, and where there is no price yet. Absent when none applies.
 */
/**
 * Some of the funded addresses, and what they hold together.
 *
 * @typedef {Object} AddressHoldings
 * @property {number} count - Number of addresses.
 * @property {?Percent=} countShare - Their part of all funded addresses, in percent. `null` while there is none.
 * @property {Bitcoin} supply - BTC they hold.
 * @property {?Percent=} supplyShare - Its part of what all addresses hold, in percent. `null` while they hold nothing.
 */
/**
 * An address that starts and ends like another one: which of the two is genuine isn't known
 *
 * @typedef {Object} AddressLookAlike
 * @property {Address} address - The address in this transaction
 * @property {Address} like - The address it looks like
 * @property {?Height=} likeHeight - Height of the block of the oldest of these transactions that names `like`. Absent while that one waits in
 *   the mempool, and when `like` is the address asked for
 */
/**
 * Address statistics in the mempool (unconfirmed transactions only), in mempool.space's format.
 *
 * @typedef {Object} AddressMempoolStats
 * @property {SatsSigned} balanceDelta - Net pending (unconfirmed) balance change in satoshis; negative when pending spends exceed receipts
 * @property {number} fundedTxoCount - Number of unconfirmed transaction outputs funding this address
 * @property {Sats} fundedTxoSum - Total amount in satoshis being received in unconfirmed transactions
 * @property {number} spentTxoCount - Number of unconfirmed transaction inputs spending from this address
 * @property {Sats} spentTxoSum - Total amount in satoshis being spent in unconfirmed transactions
 * @property {number} txCount - Number of unconfirmed transactions involving this address
 */
/**
 * The output type of an address: any output type but `p2ms`, `op_return`, `empty_script` and `unknown_script`.
 *
 * @typedef {("p2pk65"|"p2pk33"|"p2pkh"|"p2sh"|"p2wpkh"|"p2wsh"|"p2tr"|"p2a")} AddressOutputType
 */
/**
 * Address information compatible with mempool.space API format.
 *
 * @typedef {Object} AddressStats
 * @property {Address} address - Bitcoin address, or the hex public key of a P2PK output
 * @property {OutputType} addressType - Output script type
 * @property {AddressChainStats} chainStats - Statistics for confirmed transactions on the blockchain
 * @property {AddressMempoolStats} mempoolStats - Statistics for unconfirmed transactions in the mempool
 * @property {Sats} balance - Total current balance in satoshis, including pending (unconfirmed) mempool changes
 */
/**
 * One of an address's latest transactions: what it did to the address's balance, and the addresses in it that look like others
 *
 * @typedef {Object} AddressTxBrief
 * @property {Txid} txid
 * @property {?Height=} height - Height of its block. Absent while it waits in the mempool
 * @property {?Timestamp=} time - Time of its block. Absent while it waits in the mempool
 * @property {?number=} value - What the address received less what it spent (sats): negative when it spent more. Absent while what a
 *   waiting transaction spends is still being looked up
 * @property {boolean=} paidItself - `true` when the address only paid itself: every coin the transaction spends and every amount it pays is the
 *   address's own, those of 0 sats aside. It has less by the fee alone, which is `-value`. Absent otherwise
 * @property {AddressLookAlike[]} lookAlikes - Addresses in it that start and end like the one asked for, or like an address in another of these
 *   transactions. Those like the one asked for come first
 */
/**
 * A confirmed transaction of an address and what it did to the address's balance
 *
 * @typedef {Object} AddressTxSummary
 * @property {Txid} txid
 * @property {Height} height - Height of its block
 * @property {number} value - What the address received less what it spent (sats): negative when it spent more
 * @property {Timestamp} time - Time of its block
 * @property {BlockTxIndex} txPosition - Its place in its block, 0 for the coinbase
 */
/**
 * An address type: P2PK counts its 33- and 65-byte keys together.
 *
 * @typedef {("p2pk"|"p2pkh"|"p2sh"|"p2wpkh"|"p2wsh"|"p2tr")} AddressTypeId
 */
/**
 * @typedef {Object} AddressValidation
 * @property {boolean} isvalid
 * @property {?Address=} address - The validated address
 * @property {?Hex=} scriptPubKey - The scriptPubKey in hex
 * @property {?boolean=} isscript - Whether the address is P2SH, P2WSH or P2TR
 * @property {?boolean=} iswitness
 * @property {?number=} witnessVersion - Witness version (0 for P2WPKH/P2WSH, 1 for P2TR, 2 to 16 for future versions; none for P2A)
 * @property {?Hex=} witnessProgram - Witness program in hex
 * @property {?number[]=} errorLocations - Positions of the characters at fault in an invalid address (Bitcoin Core's), possibly none;
 *   omitted for valid ones
 * @property {?string=} error - Error message for invalid addresses
 */
/**
 * A block's audit: its health against the block template expected from the mempool.
 *
 * @typedef {Object} AuditDetail
 * @property {number} version
 * @property {Height} height
 * @property {BlockHash} id
 * @property {Timestamp} timestamp
 * @property {number} matchRate
 * @property {Sats} expectedFees
 * @property {Weight} expectedWeight
 * @property {string} observer - The server whose mempool the block was compared with, by its own URL, or `local`, a server
 *   without one: the server answering, or the one its audit of this block was imported from.
 * @property {Txid[]} unseenTxs
 * @property {Txid[]} missingTxs
 * @property {Txid[]} addedTxs
 * @property {Txid[]} prioritizedTxs
 * @property {Txid[]} freshTxs
 * @property {Txid[]} sigopTxs
 * @property {Txid[]} fullrbfTxs
 * @property {Txid[]} acceleratedTxs
 */
/**
 * @typedef {Object} AuditScore
 * @property {BlockHash} hash
 * @property {number} matchRate
 * @property {Sats} expectedFees
 * @property {Weight} expectedWeight
 */
/**
 * Mempool v1 uses the JSON string `"null"` for an absent score.
 *
 * @typedef {(AuditScore|string)} AuditScoreResponse
 */
/**
 * A block's audit: its health against the block template expected from the mempool.
 *
 * @typedef {Object} AuditSummary
 * @property {number} version
 * @property {Height} height
 * @property {BlockHash} id
 * @property {Timestamp} timestamp
 * @property {number} matchRate
 * @property {Sats} expectedFees
 * @property {Weight} expectedWeight
 * @property {string} observer - The server whose mempool the block was compared with, by its own URL, or `local`, a server
 *   without one: the server answering, or the one its audit of this block was imported from.
 */
/**
 * An amount in bitcoin, as a decimal number (1 BTC = 100,000,000 satoshis).
 *
 * @typedef {number} Bitcoin
 */
/**
 * A block's hash.
 *
 * @typedef {Object} BlindbitBlockHash
 * @property {BlockHash} blockHash
 */
/**
 * The last indexed block's height.
 *
 * @typedef {Object} BlindbitBlockHeight
 * @property {Height} blockHeight
 */
/**
 * A BIP158 Golomb-coded set (the basic filters' parameters, keyed by the block hash).
 *
 * @typedef {Object} BlindbitFilter
 * @property {BlockHash} blockHash
 * @property {Height} blockHeight
 * @property {Hex} data - The filter: the element count, then the coded deltas.
 * @property {number} filterType - Always 4, BlindBit's Taproot-only filters.
 */
/**
 * Which of a block's two filters.
 *
 * @typedef {(("new-utxos")|("spent"))} BlindbitFilterKind
 */
/**
 * What the server serves.
 *
 * @typedef {Object} BlindbitInfo
 * @property {string} network - Bitcoin Core's chain name: `main`.
 * @property {Height} height - The last indexed block.
 * @property {boolean} tweaksOnly - Whether only tweaks are served: `false`, filters and UTXOs are too.
 * @property {boolean} tweaksFullBasic - Whether the full tweak index is served without dust limits: `false`, transactions whose
 *   Taproot outputs all hold less than 600 sats aren't held.
 * @property {boolean} tweaksFullWithDustFilter - Whether the full tweak index takes a dust limit: `true`.
 * @property {boolean} tweaksCutThroughWithDustFilter - Whether cut-through tweaks (of transactions with an unspent Taproot output) take a dust
 *   limit: `true`.
 */
/**
 * A block's spends of Taproot outputs.
 *
 * @typedef {Object} BlindbitSpentIndex
 * @property {BlockHash} blockHash
 * @property {SpentOutputHash[]} data
 */
/**
 * A Taproot output of an eligible transaction.
 *
 * @typedef {Object} BlindbitUtxo
 * @property {Txid} txid
 * @property {Vout} vout
 * @property {Sats} value
 * @property {Hex} scriptpubkey - Its script, `OP_1` and a 32-byte push of the output key.
 * @property {Height} blockHeight
 * @property {BlockHash} blockHash
 * @property {Timestamp} timestamp - The block's header time.
 * @property {boolean} spent - Whether a published block spends it.
 */
/**
 * Extended block data matching mempool.space /api/v1/blocks extras
 *
 * @typedef {Object} BlockExtras
 * @property {Sats} totalFees - Total fees in satoshis
 * @property {FeeRate} medianFee - Median effective (CPFP) fee rate in sat/vB, by vsize: the rate half the block's space
 *   paid at most (Bitcoin Core's `getblockstats` rule; mempool.space averages the middle
 *   0.25% of a 4M WU block instead)
 * @property {FeeRate[]} feeRange - Effective (CPFP) fee rate range in sat/vB: [min, 10%, 25%, 50%, 75%, 90%, max], the
 *   percentiles of block space (vsize-weighted, as `medianFee`; mempool.space ranks
 *   transactions by count), max the higher of the 99th percentile and the highest rate in the
 *   block's first 2% of vsize, min the lower of the 1st percentile and the lowest rate in the
 *   last 2%, both among the transactions that paid (0 only when nobody paid)
 * @property {Sats} reward - Total block reward (subsidy + fees) in satoshis
 * @property {?BlockPool} pool
 * @property {Sats} avgFee - Mean fee per non-coinbase transaction in satoshis, rounded down (0 without any)
 * @property {number} avgFeeRate - Average fee rate in whole sat/vB, rounded down: the fees over the virtual size of the
 *   transactions that pay them, as Bitcoin Core's `getblockstats` and mempool.space give it (0
 *   in a block with its coinbase alone)
 * @property {Hex} coinbaseRaw - Raw coinbase transaction scriptsig as hex
 * @property {?Address} coinbaseAddress - Primary coinbase output address
 * @property {Address[]} coinbaseAddresses - All coinbase output addresses
 * @property {string} coinbaseSignature - Coinbase output script in ASM format
 * @property {string} coinbaseSignatureAscii - Coinbase scriptsig with each byte read as the Unicode code point of the same value
 * @property {number} avgTxSize - Non-coinbase transaction bytes over the transaction count (coinbase included), rounded to
 *   2 decimals
 * @property {number} totalInputs - Total number of inputs (excluding coinbase)
 * @property {number} totalOutputs
 * @property {Sats} totalOutputAmt - Total output amount in satoshis, coinbase excluded
 * @property {Sats} medianFeeAmt - Median fee amount in satoshis
 * @property {Sats[]} feePercentiles - Fee amount percentiles in satoshis: [min, 10%, 25%, 50%, 75%, 90%, max]
 * @property {number} segwitTotalTxs
 * @property {number} segwitTotalSize - Total size of segwit transactions in bytes
 * @property {Weight} segwitTotalWeight
 * @property {Hex} header - Raw 80-byte block header as hex
 * @property {number} utxoSetChange - UTXO set change as mempool.space and bitcoin-cli report it: total outputs minus total
 *   inputs, unspendable outputs (OP_RETURN) included, unlike `utxoSetSize`
 * @property {number} utxoSetSize - Total spendable UTXO set size at this height (excludes OP_RETURN and other unspendable outputs)
 * @property {Sats} totalInputAmt - Total input amount in satoshis
 * @property {number} virtualSize - Virtual size in vbytes: weight / 4, unrounded
 * @property {?boolean} coinbaseBip54 - Whether the coinbase follows BIP54 (its lock time is the height minus one and its input's
 *   sequence isn't final), from timestamp 1,771,507,776 on; null before
 * @property {boolean} sv2 - Whether the block was built with Stratum V2, as its coinbase says: the tag after the height reads
 *   `Sv2/pool/miner/`, either name possibly empty (mempool.space's rule)
 * @property {?Timestamp} firstSeen - Timestamp when the block was first seen (always null, not yet supported)
 * @property {BlockOrphan[]} orphans - Stale blocks at this height the server's node knows, each server's own
 * @property {?number} matchRate - Match rate of this server's live pre-block observation; null for unaudited blocks.
 * @property {?Sats} expectedFees - Base fees of this server's expected block, excluding coinbase.
 * @property {?Weight} expectedWeight - Raw transaction weight of the expected block, excluding header and coinbase reserve.
 * @property {?number} similarity - Matched expected weight plus actual coinbase weight, divided by expected plus coinbase.
 * @property {?Dollars} price - USD price at block height, null before the first price (block 74,641, August 2010)
 */
/**
 * One time bucket of blocks. Each `avgFee_*` field is the bucket's mean of its blocks' own
 * percentile of their non-coinbase transactions' effective fee rates, weighted by vsize (a block
 * without such transactions counts as 0), rounded to a whole sat/vB.
 *
 * @typedef {Object} BlockFeeRatesEntry
 * @property {Height} avgHeight - Average block height in this bucket
 * @property {Timestamp} timestamp - Average block timestamp in this bucket
 * @property {number} avgFee_0 - Mean of the blocks' minimum fee rate (sat/vB)
 * @property {number} avgFee_10 - Mean of the blocks' 10th percentile fee rate (sat/vB)
 * @property {number} avgFee_25 - Mean of the blocks' 25th percentile fee rate (sat/vB)
 * @property {number} avgFee_50 - Mean of the blocks' median fee rate (sat/vB)
 * @property {number} avgFee_75 - Mean of the blocks' 75th percentile fee rate (sat/vB)
 * @property {number} avgFee_90 - Mean of the blocks' 90th percentile fee rate (sat/vB)
 * @property {number} avgFee_100 - Mean of the blocks' maximum fee rate (sat/vB)
 */
/**
 * One time bucket of blocks, as [`BlockFeeRatesEntry`] with each `avgFee_*` field to 3
 * decimals.
 *
 * @typedef {Object} BlockFeeRatesPreciseEntry
 * @property {Height} avgHeight - Average block height in this bucket
 * @property {Timestamp} timestamp - Average block timestamp in this bucket
 * @property {FeeRate} avgFee_0 - Mean of the blocks' minimum fee rate (sat/vB)
 * @property {FeeRate} avgFee_10 - Mean of the blocks' 10th percentile fee rate (sat/vB)
 * @property {FeeRate} avgFee_25 - Mean of the blocks' 25th percentile fee rate (sat/vB)
 * @property {FeeRate} avgFee_50 - Mean of the blocks' median fee rate (sat/vB)
 * @property {FeeRate} avgFee_75 - Mean of the blocks' 75th percentile fee rate (sat/vB)
 * @property {FeeRate} avgFee_90 - Mean of the blocks' 90th percentile fee rate (sat/vB)
 * @property {FeeRate} avgFee_100 - Mean of the blocks' maximum fee rate (sat/vB)
 */
/**
 * One time bucket of blocks.
 *
 * @typedef {Object} BlockFeesEntry
 * @property {Height} avgHeight - Average block height in this bucket
 * @property {Timestamp} timestamp - Average block timestamp in this bucket
 * @property {Sats} avgFees - Mean fees per block in this bucket, rounded half up (sats)
 * @property {?Dollars} USD - Mean BTC/USD spot price over the bucket's blocks (the price, not the fees in USD); null before the
 *   first price (block 74,641, August 2010)
 */
/**
 * Double-SHA256 block-header hash, serialized in Bitcoin's conventional
 * hexadecimal byte order.
 *
 * @typedef {string} BlockHash
 */
/**
 * Block information matching mempool.space /api/block/{hash}
 *
 * @typedef {Object} BlockInfo
 * @property {BlockHash} id - Block hash
 * @property {Height} height
 * @property {number} version
 * @property {Timestamp} timestamp - Block timestamp (Unix time)
 * @property {number} bits - Compact target (bits)
 * @property {number} nonce
 * @property {number} difficulty
 * @property {MerkleNode} merkleRoot
 * @property {number} txCount
 * @property {number} size - Block size in bytes
 * @property {Weight} weight - Block weight in weight units
 * @property {?BlockHash} previousblockhash - Hash of the previous block (null for the genesis block)
 * @property {Timestamp} mediantime - Median time of the last 11 blocks
 */
/**
 * Block information with extras, matching mempool.space /api/v1/blocks
 *
 * @typedef {Object} BlockInfoV1
 * @property {BlockHash} id - Block hash
 * @property {Height} height
 * @property {number} version
 * @property {Timestamp} timestamp - Block timestamp (Unix time)
 * @property {number} bits - Compact target (bits)
 * @property {number} nonce
 * @property {number} difficulty
 * @property {MerkleNode} merkleRoot
 * @property {number} txCount
 * @property {number} size - Block size in bytes
 * @property {Weight} weight - Block weight in weight units
 * @property {?BlockHash} previousblockhash - Hash of the previous block (null for the genesis block)
 * @property {Timestamp} mediantime - Median time of the last 11 blocks
 * @property {boolean} stale - Whether this block has been replaced by a longer chain
 * @property {BlockExtras} extras
 */
/**
 * A block's notes by kind: how many of its transactions carry an `OP_RETURN` output, the coinbase left out, and what sort
 * of note each is, by the first where it has several. `OP_RETURN` marks an output that only carries data; one followed by
 * anything but data is no note. Every note is in one of the five kinds
 *
 * @typedef {Object} BlockNotes
 * @property {Height} height
 * @property {number} notes - How many transactions carry a note
 * @property {number} runeMint - Notes that ask to mint a Runes token (Runes is a way of putting tokens on Bitcoin), whether or not the mint
 *   succeeded
 * @property {number} rune - Other notes of the Runes protocol: tokens sent or created
 * @property {number} words - Text with a space in it: only printable ASCII characters
 * @property {number} text - Text without a space, as codes, addresses and orders to exchanges are: only printable ASCII characters
 * @property {number} other - All others: bytes for a program, text in other characters, or nothing at all
 */
/**
 * A stale block at a height of the best chain: a block of a fork the node knows (bitcoind's
 * `getchaintips`), as mempool.space lists it.
 *
 * @typedef {Object} BlockOrphan
 * @property {Height} height
 * @property {BlockHash} hash
 * @property {number} branchlen - Length of the fork's branch, in blocks
 * @property {BlockOrphanStatus} status
 * @property {BlockHash} prevhash - Hash of the block the stale block builds on
 */
/**
 * How far the node validated a fork (bitcoind's `getchaintips` statuses for the forks it holds
 * as valid).
 *
 * @typedef {(("valid-headers")|("valid-fork"))} BlockOrphanStatus
 */
/**
 * @typedef {Object} BlockPool
 * @property {number} id - Zero-based pool ID, matching mempool.space's `unique_id`: no change of name moves it
 * @property {string} name - The name the pool went by on the block's day (mempool.space gives today's): match on `id`
 * @property {PoolSlug} slug - URL-friendly pool identifier
 * @property {number} blockNumber - This block's ordinal among blocks attributed to this pool
 * @property {?string[]} minerNames - Miner name tags found in coinbase scriptsig
 */
/**
 * One time bucket of blocks.
 *
 * @typedef {Object} BlockRewardsEntry
 * @property {Height} avgHeight - Average block height in this bucket
 * @property {Timestamp} timestamp - Average block timestamp in this bucket
 * @property {Sats} avgRewards - Mean coinbase reward (subsidy + fees) per block in this bucket, rounded half up (sats)
 * @property {?Dollars} USD - Mean BTC/USD spot price over the bucket's blocks (the price, not the rewards in USD); null before the
 *   first price (block 74,641, August 2010)
 */
/**
 * What each of a block's transactions sent, in columns: each list has an entry for each transaction, in block order. The
 * coinbase, the miner's own, has none
 *
 * @typedef {Object} BlockSent
 * @property {Height} height
 * @property {Timestamp} time - The block's header time, in Unix seconds
 * @property {?Dollars} price - USD price at the block, null before the first price (block 74,641, August 2010)
 * @property {Sats} reward - Sats its miner got: new coins and fees
 * @property {TxIndex} firstTxIndex - The coinbase's number in the whole chain, as in the series `first_tx_index`: the first entry's is the next one, and
 *   `GET /api/tx-index/{index}` gives a number's ID
 * @property {Sats[]} fee - Sats paid as fee
 * @property {VSize[]} vsize - Virtual size, rounded up
 * @property {number[]} inputs - How many outputs it spends
 * @property {boolean[]} opReturn - Whether it has an `OP_RETURN` output, one that only holds data
 * @property {SentTo[]} to - Who got what it sent
 * @property {Sats[]} sent - Sats it sent to others: all its outputs but those to an address it spent from and `OP_RETURN` ones. An upper limit,
 *   as change to a new address counts
 * @property {number[]} sender - The address of its first input, as a number that means something only inside this answer: 0 for the first seen in the
 *   block, 1 for the next.
 *   Its other inputs aren't compared, so two entries with different numbers can still have spent from the same address.
 *   An output without an address has a number of its own
 */
/**
 * One time bucket of blocks.
 *
 * @typedef {Object} BlockSizeEntry
 * @property {Height} avgHeight - Average block height in this bucket
 * @property {Timestamp} timestamp - Average block timestamp in this bucket
 * @property {number} avgSize - Mean block size in this bucket, rounded half up (bytes)
 */
/**
 * @typedef {Object} BlockSizesWeights
 * @property {BlockSizeEntry[]} sizes
 * @property {BlockWeightEntry[]} weights
 */
/**
 * @typedef {Object} BlockStatus
 * @property {boolean} inBestChain
 * @property {?Height} height - Block height (null unless in the best chain)
 * @property {?BlockHash} nextBest - Hash of the next block in the best chain (null if tip)
 */
/**
 * The next block's template in BIP 22/23 form, as Bitcoin Core's `getblocktemplate` answers
 * (`rules: ["segwit"]`): what pools and mining software read. Complete once a miner adds a
 * coinbase paying `coinbasevalue` and carrying `default_witness_commitment`. Returned by
 * `GET /api/block-template`.
 *
 * @typedef {Object} BlockTemplate
 * @property {number} version - The block version: BIP 9 version bits, no deployment signaled.
 * @property {string[]} rules - The rules the template follows: `!` marks one a client must understand.
 * @property {{ [key: string]: number }} vbavailable - BIP 9 deployments the client may signal: none.
 * @property {number} vbrequired - Version bits the client must set: none.
 * @property {BlockHash} previousblockhash
 * @property {BlockTemplateTransaction[]} transactions - The transactions, every parent before its children.
 * @property {{ [key: string]: string }} coinbaseaux - Data to put in the coinbase's script: none.
 * @property {Sats} coinbasevalue - What the coinbase may pay: the subsidy at `height` plus every transaction's fee (sats).
 * @property {string} target - The proof-of-work target, as 64 hex digits.
 * @property {Timestamp} mintime - The earliest valid `curtime`: the median time past plus one second.
 * @property {string[]} mutable - What the client may change: the time, the transactions, the previous block.
 * @property {string} noncerange
 * @property {number} sigoplimit - Consensus limits for the whole block, coinbase included.
 * @property {number} sizelimit
 * @property {number} weightlimit
 * @property {Timestamp} curtime - The block time to use: now, or `mintime` if later.
 * @property {string} bits - The compact target, as 8 hex digits.
 * @property {Height} height
 * @property {string} defaultWitnessCommitment - The coinbase output committing to the transactions' witnesses (BIP 141), as script hex.
 */
/**
 * One transaction of a [`BlockTemplate`].
 *
 * @typedef {Object} BlockTemplateTransaction
 * @property {string} data - The transaction serialized with its witness, as hex.
 * @property {Txid} txid
 * @property {string} hash - The witness transaction id.
 * @property {number[]} depends - The 1-based positions in `transactions` of the ones it spends.
 * @property {Sats} fee - Its fee (sats).
 * @property {SigOps} sigops - Its signature-operation cost.
 * @property {Weight} weight
 */
/**
 * Block information returned for timestamp queries
 *
 * @typedef {Object} BlockTimestamp
 * @property {Height} height
 * @property {BlockHash} hash
 * @property {string} timestamp - Block timestamp in ISO 8601 format
 */
/**
 * Position of a transaction within a single block (0 = coinbase).
 * Distinct from `TxIndex`, which is the chain-wide global tx index.
 *
 * @typedef {number} BlockTxIndex
 */
/**
 * One transaction of a block in mempool.space's block summary shape.
 *
 * @typedef {Object} BlockTxSummary
 * @property {Txid} txid
 * @property {Sats} fee - Fee in sats, the coinbase 0
 * @property {number} vsize - Weight / 4, unrounded
 * @property {Sats} value - Sum of its outputs, in sats
 * @property {number} rate - Effective feerate in sat/vB, unrounded: fee * 4 / weight, or that of its chunk when
 *   relatives in the block change it
 * @property {number} flags - mempool.space's transaction flag bits (its `TransactionFlags`)
 */
/**
 * One time bucket of blocks.
 *
 * @typedef {Object} BlockWeightEntry
 * @property {Height} avgHeight - Average block height in this bucket
 * @property {Timestamp} timestamp - Average block timestamp in this bucket
 * @property {Weight} avgWeight - Mean block weight in this bucket, rounded half up (weight units)
 */
/**
 * Yes or no.
 *
 * @typedef {boolean} Boolean
 */
/**
 * A size in bytes.
 *
 * @typedef {number} Bytes
 */
/**
 * A mean size in bytes.
 *
 * @typedef {number} BytesFract
 */
/**
 * The Catalog's front: every series Bitview has, on a few sheets.
 *
 * @typedef {Object} Catalog
 * @property {number} count - How many series there are in all
 * @property {CatalogCover[]} sheets - In the order they are shown
 */
/**
 * One thing to choose, such as over what time or whose coins.
 *
 * @typedef {Object} CatalogChoice
 * @property {string} name
 * @property {string[]} words
 */
/**
 * A sheet as the front shows it, closed.
 *
 * @typedef {Object} CatalogCover
 * @property {string} name - Its name; `/api/catalog/{sheet}` takes it in lower case
 * @property {number} count - How many series are on it
 * @property {string} face - The id of the series that stands for it
 */
/**
 * Series that measure the same thing, and differ only by what they are a choice of. Its id is its first series': the
 * plainest one, of the whole where there is one.
 *
 * @typedef {Object} CatalogFigure
 * @property {string} name
 * @property {string} description - What it is, in a sentence
 * @property {boolean} dated - Whether its first series has values by date
 * @property {number[]=} shared - The words all its series share
 * @property {[string, number[]][]} series - Each series' id and the words of its own, the plainest first
 */
/**
 * Figures that stand together under a few words.
 *
 * @typedef {Object} CatalogGroup
 * @property {string} name - Empty for the figures a sheet begins with
 * @property {CatalogFigure[]} figures - The ones people ask for most first, as of the release
 */
/**
 * A sheet of the Catalog: its series, gathered into figures.
 *
 * @typedef {Object} CatalogSheet
 * @property {string} name
 * @property {CatalogChoice[]} choices - What the series of a figure differ by, one list of words each. Figures and series name a word by its place in all
 *   these lists laid end to end, counted from 0
 * @property {CatalogGroup[]} groups
 */
/**
 * The last block of a chain the node knows (bitcoind's `getchaintips`): the best chain's tip,
 * or a fork's.
 *
 * @typedef {Object} ChainTip
 * @property {Height} height
 * @property {BlockHash} hash
 * @property {number} branchlen - Length of the branch off the best chain, in blocks: 0 for the best chain's tip
 * @property {ChainTipStatus} status
 */
/**
 * How far the node got with a chain (bitcoind's `getchaintips` statuses).
 *
 * @typedef {(("invalid")|("headers-only")|("valid-headers")|("valid-fork")|("active")|("unknown"))} ChainTipStatus
 */
/**
 * Bitcoin multiplied by the blocks it was held.
 *
 * @typedef {number} CoinBlocks
 */
/**
 * Bitcoin multiplied by the days it was held.
 *
 * @typedef {number} CoinDays
 */
/**
 * Up to the first 100 bytes of a coinbase transaction's first-input
 * `scriptSig`. Bytes are preserved for storage and exposed as a string by
 * mapping each byte to the same-valued Unicode code point. Pool attribution
 * may search this raw value, but the value itself is not a normalized pool
 * label.
 *
 * Stored as a fixed 101-byte record (1 byte length + 100 bytes data).
 * Uses `[u8; 101]` internally so that `size_of::<CoinbaseTag>()` matches
 * the serialized `Bytes::Array` size (vecdb requires this for alignment).
 *
 * Bitcoin consensus limits coinbase scriptSig to 2-100 bytes.
 *
 * @typedef {string} CoinbaseTag
 */
/**
 * The coins unspent after a block that match a rule, added up. Dollar values are null before the
 * first price (block 74,641, August 2010) and on a chain without prices.
 *
 * @typedef {Object} Coins
 * @property {string} where - The rule, as asked.
 * @property {Height} height - The block the rule was asked at.
 * @property {BlockHash} hash
 * @property {Date} date - UTC date of the block's monotonic timestamp (the running maximum of block times).
 * @property {?Dollars=} price - Dollar price of a bitcoin at the block.
 * @property {Bitcoin} btc - BTC the matching coins hold.
 * @property {?number=} shareOfAllBitcoinPct - Their part of all unspent bitcoin, in percent.
 * @property {?Dollars=} averagePaid - Dollar price when they last moved, averaged by the BTC they hold. Null when none match.
 * @property {?Dollars=} costUsd - Their value in dollars when each last moved.
 * @property {?Dollars=} worthUsd - Their value in dollars at the block.
 * @property {?Dollars=} profitUsd - `worth_usd - cost_usd`: negative for a loss.
 * @property {number} outputs - Number of matching unspent outputs.
 * @property {Bitcoin} undecidedBtc - BTC the rule has no answer for, such as where it divides by a price of 0: in none of the sums.
 */
/**
 * CPFP of a confirmed transaction with relatives in its block: its package there.
 *
 * @typedef {Object} ConfirmedCpfp
 * @property {CpfpEntry[]} ancestors
 * @property {CpfpEntry[]} descendants
 * @property {number} effectiveFeePerVsize - Feerate of the chunk holding the transaction when its block's relatives are linearized
 *   (sat/vB), unrounded.
 * @property {CpfpCluster} cluster - The transaction's relatives in its block.
 */
/**
 * A number of things.
 *
 * @typedef {number} Count
 */
/**
 * A number of things that fits 32 bits, such as outputs per block.
 *
 * @typedef {number} Count32
 */
/**
 * A mean number of things.
 *
 * @typedef {number} CountFract
 */
/**
 * A change in a number of things.
 *
 * @typedef {number} CountSigned
 */
/**
 * A transaction's CPFP (Child Pays For Parent) answer, in mempool.space's shapes, told apart by
 * their fields (untagged on the wire): a mempool transaction's package, a confirmed transaction's
 * package among its block's transactions, or `{"ancestors":[]}` for an unknown transaction or a
 * confirmed one without relatives in its block.
 *
 * @typedef {(CpfpInfo|ConfirmedCpfp|EmptyCpfp)} Cpfp
 */
/**
 * CPFP cluster: the connected component the seed belongs to, plus its
 * linearization.
 *
 * @typedef {Object} CpfpCluster
 * @property {CpfpClusterTx[]} txs - All txs in the cluster, in topological order (parents before children).
 * @property {CpfpClusterChunk[]} chunks - Chunks ordered by descending feerate.
 * @property {number} chunkIndex - Index into `chunks` of the chunk containing the seed tx.
 */
/**
 * One linearized chunk inside a `CpfpCluster`. `txs` follows `CpfpCluster.txs` order (topological);
 * `feerate` is the chunk's in sat/vB, unrounded: what its transactions pay over their weight / 4.
 *
 * @typedef {Object} CpfpClusterChunk
 * @property {CpfpClusterTxIndex[]} txs
 * @property {number} feerate
 */
/**
 * @typedef {Object} CpfpClusterTx
 * @property {Txid} txid
 * @property {Weight} weight
 * @property {Sats} fee
 * @property {CpfpClusterTxIndex[]} parents - In-cluster parents of this tx.
 */
/**
 * Position of a transaction inside a `CpfpCluster.txs` array. Cluster-local,
 * has no meaning outside the enclosing cluster.
 *
 * @typedef {number} CpfpClusterTxIndex
 */
/**
 * A transaction in a CPFP relationship.
 *
 * @typedef {Object} CpfpEntry
 * @property {Txid} txid
 * @property {Weight} weight
 * @property {Sats} fee
 */
/**
 * CPFP (Child Pays For Parent) information for a mempool transaction.
 *
 * @typedef {Object} CpfpInfo
 * @property {CpfpEntry[]} ancestors
 * @property {?CpfpEntry} bestDescendant - Best (highest fee rate) descendant, if any.
 * @property {CpfpEntry[]} descendants
 * @property {number} effectiveFeePerVsize - Effective fee rate considering CPFP relationships (sat/vB), unrounded.
 *   This is the seed's chunk feerate after lift-merging, i.e. the
 *   rate Core/mempool.space would surface for this tx.
 * @property {Sats} feeShortfall - What to add for this transaction to pay `fastestFee` of `/api/v1/fees/precise` with its
 *   unconfirmed ancestors (sats), 0 when it does: enough for its sender's replacement, which
 *   also pays for the descendants it evicts, or on top of its own size's fee for a child
 *   spending it. Not in mempool.space's answer.
 * @property {SigOps} sigops - BIP-141 sigop cost for the seed tx (witness sigops count as 1,
 *   legacy and P2SH-redeem sigops count as 4), counted from its body:
 *   at most a block's sigop budget.
 * @property {Sats} fee - Transaction fee (sats).
 * @property {VSize} vsize - Virtual size of the seed tx (vbytes).
 * @property {VSize} adjustedVsize - Policy-adjusted virtual size: `max(vsize, sigops * 5)`.
 * @property {?CpfpCluster=} cluster - Cluster the seed belongs to; omitted when the seed has no ancestors and no descendants
 *   (matches mempool.space).
 */
/**
 * A quote currency prices are served in: USD only.
 *
 * @typedef {("USD")} Currency
 */
/**
 * Calendar date in YYYY-MM-DD format.
 *
 * @typedef {string} Date
 */
/**
 * Index of a day.
 *
 * @typedef {number} Day1
 */
/**
 * Index of a 3-day period.
 *
 * @typedef {number} Day3
 */
/**
 * One of a day's largest transactions
 *
 * @typedef {Object} DayTx
 * @property {TxIndex} txIndex - Its number in the whole chain: `GET /api/tx-index/{index}` gives its ID
 * @property {DayTxKind} kind
 * @property {Timestamp} time - Its block's header time, in Unix seconds: it can fall in the day before
 * @property {Sats} sent - Sats it sent at most: change to a new address counts too
 * @property {Sats} sentLeast - A careful low figure for the bitcoin this payment sent to other addresses. What went back to an
 *   address it came from is left out, and so is anything locked in a message (`OP_RETURN`), which
 *   nobody receives. If at most a hundredth of what addresses received came back and two or more
 *   others got something, the largest share is left out too, as it may be the sender's change. It
 *   isn't a guarantee: the chain doesn't say who owns an address, so some of the rest may be the
 *   sender's own. In sats
 * @property {boolean} allToOneAddress - Whether one address got everything that didn't come back to one it spent from, and at most a
 *   hundredth of what addresses received did. `sent_least` is then all of `sent`, and the sender may
 *   be moving their own. An output without an address (bare multisig, an unknown script) counts as
 *   one here
 * @property {number} addresses - How many different addresses it sent them to, a new one for its change among them. An output
 *   without an address (bare multisig, an unknown script) counts in `sent` and not here, so this
 *   can be 0 beside it
 * @property {Sats} inputValue - Sats in all it spent: the sum of its inputs
 * @property {DayTxSpend[]} spends - The others of `largest` it spends outputs of, directly. That can be change the other sent back
 *   to itself. Empty for most
 */
/**
 * What a transaction is, the first of these that fits. `token`: one of its `OP_RETURN` outputs is
 * Runes, Omni, Open Assets, Colu or CoinSpark. `inscription`: it carries an Ordinals inscription.
 * `op_return`: it has an `OP_RETURN` output of another protocol. `plain`: none of these, as
 * `plain_tx_count` counts them.
 * Planned for January 2027: `inscription` splits into `inscription_token` (an inscription that is
 * text with the keys `p` and `tick`, as BRC-20's are) and `inscription_other`, and `inscription`
 * goes away.
 *
 * @typedef {("token"|"inscription"|"op_return"|"plain")} DayTxKind
 */
/**
 * A day's transactions of one kind
 *
 * @typedef {Object} DayTxKindTotal
 * @property {DayTxKind} kind
 * @property {number} count - How many
 * @property {Sats} sent - Sats they sent at most: change to a new address counts too
 */
/**
 * Transactions in columns: each list has an entry for each, in the chain's order
 *
 * @typedef {Object} DayTxSample
 * @property {TxIndex[]} txIndex - Its number in the whole chain: `GET /api/tx-index/{index}` gives its ID
 * @property {DayTxKind[]} kind
 * @property {Timestamp[]} time - Its block's header time, in Unix seconds: it can fall in the day before, or be earlier than
 *   the entry before it
 * @property {Sats[]} sent - Sats it sent at most: change to a new address counts too
 * @property {number[]} addresses - How many different addresses it sent them to, a new one for its change among them. An output
 *   without an address (bare multisig, an unknown script) counts in `sent` and not here, so this
 *   can be 0 beside it
 */
/**
 * What a transaction spends of another
 *
 * @typedef {Object} DayTxSpend
 * @property {TxIndex} txIndex - The other's number
 * @property {Sats} value - Sats spent of its outputs
 */
/**
 * A UTC day's transactions: totals, a sample and the largest. The coinbases, the miners' own, are
 * in none of it
 *
 * @typedef {Object} DayTxs
 * @property {Height} first - The day's first block
 * @property {Height} last - Its last block: for a day not over, the latest
 * @property {number} count - How many transactions
 * @property {Sats} sent - Sats they sent at most: all outputs but those to an address the transaction spent from and
 *   `OP_RETURN` ones. Change to a new address counts too, as the chain doesn't tell it from a
 *   payment
 * @property {DayTxKindTotal[]} kinds - The same by kind: all four, `token` first, adding up to the day
 * @property {number} every - The sample holds one transaction in this many
 * @property {DayTxSample} sample - The `every`-th transaction of the day in the chain's order, the one `every` further on, and
 *   so on. `every` grows with a day that isn't over, so only a closed day keeps its rows
 * @property {DayTx[]} largest - The 150 whose `sent_least` is largest, largest first, of equals the earlier. Those that sent
 *   all to one address are among them: `all_to_one_address` tells them
 */
/**
 * Which of a day's values are compared.
 *
 * @typedef {(("first_block")|("last_block")|("high")|("low")|("total")|("whole_day")|("high_and_low"))} DayValue
 */
/**
 * A duration in days.
 *
 * @typedef {number} Days
 */
/**
 * What the days before were like: of their values in order, the one a tenth of the way up, the middle one and the one a
 * tenth from the top. Eight days in ten were between `p10` and `p90`.
 *
 * @typedef {Object} DaysBefore
 * @property {number} p10
 * @property {number} median
 * @property {number} p90
 */
/**
 * A soft-fork deployment that miners signalled for in block versions, with the parameters its
 * deployment published.
 *
 * @typedef {Object} Deployment
 * @property {string} id - Its deployment name: Bitcoin Core's where Core deployed it, else its BIP's.
 * @property {string} name - What it changed, with its BIPs.
 * @property {VersionSignal} signal - What a block sets in its version to signal for it.
 * @property {number} window - The blocks a count covers: for a version number, the `window` blocks before each block; for
 *   a bit, each run of `window` blocks from a height that is a multiple of `window`.
 * @property {number} threshold - The signalling blocks in a window that lock it in (for a version number: that activate it
 *   by rejecting blocks of a lower version).
 * @property {?number} startTime - Median time past, in Unix seconds, from which signalling counts; null for a version number.
 * @property {?number} timeout - Median time past, in Unix seconds, after which it fails if not locked in; null when it has
 *   none.
 * @property {?number} activationHeight - The first height its rules applied at, as its deployment or Bitcoin Core publishes it; null
 *   where none does.
 * @property {string} source - Where each value comes from.
 */
/**
 * How many series there are, in all and by group.
 *
 * @typedef {Object} DetailedSeriesCount
 * @property {number} distinct - Number of series: each current id once, earlier ids (aliases) left out
 * @property {number} total - Total number of series-index combinations across all timeframes
 * @property {number} lazy - Number of lazy (computed on-the-fly) series-index combinations
 * @property {number} stored - Number of series-index combinations with a table of their own on disk; the others are computed when read
 * @property {{ [key: string]: SeriesCount }} byDb - The same by group, the catalog's top level. A series several groups list counts as distinct in the first alone, so the groups' `distinct` add up to the total's
 */
/**
 * Proof-of-work difficulty.
 *
 * @typedef {number} Difficulty
 */
/**
 * @typedef {Object} DifficultyAdjustment
 * @property {number} progressPercent - Progress through current difficulty epoch (0-100%)
 * @property {number} difficultyChange - Estimated difficulty change at next retarget at the `adjustedTimeAvg` pace (%)
 * @property {number} estimatedRetargetDate - Estimated timestamp of next retarget (milliseconds): the tip block's time plus
 *   `remainingTime`, so it moves with blocks, not with the clock. It is early by the tip's
 *   age, and with a block or two left in the epoch it can be before now: for a date counted
 *   from now, as mempool.space gives, add `remainingTime` to your own clock
 * @property {number} remainingBlocks - Blocks remaining until retarget
 * @property {number} remainingTime - Estimated time until retarget at `adjustedTimeAvg` (milliseconds)
 * @property {number} previousRetarget - Previous difficulty adjustment (%)
 * @property {Timestamp} previousTime - Timestamp of most recent retarget (seconds)
 * @property {Height} nextRetargetHeight
 * @property {number} timeAvg - Average block time in current epoch (milliseconds)
 * @property {number} adjustedTimeAvg - Block time the projection uses (milliseconds): `timeAvg`, except in an epoch's first 503
 *   blocks, where it spans the last 503 blocks, those before the retarget scaled by it
 * @property {number} timeOffset - Testnet's offset for its 20-minute minimum-difficulty rule (milliseconds): always 0 on
 *   mainnet, as mempool.space
 * @property {number} expectedBlocks - Blocks expected at the 10-minute target between the epoch's first block and the tip block
 */
/**
 * A difficulty adjustment, written as an array (as mempool.space does): `[timestamp, height, difficulty, adjustment]`.
 *
 * @typedef {[Timestamp, Height, number, number]} DifficultyAdjustmentEntry
 */
/**
 * A single difficulty data point in the hashrate summary.
 *
 * @typedef {Object} DifficultyEntry
 * @property {Timestamp} time - Unix timestamp of the difficulty adjustment
 * @property {Height} height
 * @property {number} difficulty
 * @property {number} adjustment - Adjustment ratio (new/previous, e.g. 1.068 = +6.8%)
 */
/**
 * Index of a difficulty epoch on the active chain.
 *
 * @typedef {number} DifficultyEpoch
 */
/**
 * @typedef {Object} DiskUsage
 * @property {string} bitview - Human-readable Bitview data size (e.g., "48.8 GiB")
 * @property {number} bitviewBytes - Bitview data size in bytes: the indexer stores' table files plus the allocated bytes of the
 *   other files, the server's logs left out
 * @property {string} bitcoin - Human-readable size of the node's block and undo files
 * @property {number} bitcoinBytes - The node's own estimate of its block and undo files' bytes (`size_on_disk`)
 * @property {number} ratio - Ratio of Bitview bytes to Bitcoin bytes; zero when Bitcoin bytes are zero.
 * @property {string} brk - Deprecated, the same as `bitview`; answered until at least June 2027
 * @property {number} brkBytes - Deprecated, the same as `bitview_bytes`; answered until at least June 2027
 */
/**
 * US dollars multiplied by blocks: coinblocks valued at the spot price.
 *
 * @typedef {number} DollarBlocks
 */
/**
 * US dollars multiplied by days, per bitcoin: coin days valued at the spot price, per
 * bitcoin of supply.
 *
 * @typedef {number} DollarDaysPerCoin
 */
/**
 * An amount in US dollars.
 *
 * @typedef {number} Dollars
 */
/**
 * CPFP of a transaction without known relatives: `{"ancestors":[]}`.
 *
 * @typedef {Object} EmptyCpfp
 * @property {CpfpEntry[]} ancestors - Always empty.
 */
/**
 * Index of an output with an empty script.
 *
 * @typedef {TypeIndex} EmptyScriptOutputIndex
 */
/**
 * The JSON body of every API error (`application/problem+json`).
 *
 * @typedef {Object} ErrorBody
 * @property {ErrorDetail} error
 */
/** @typedef {("not_found"|"invalid_address"|"invalid_network"|"unsupported_type"|"no_series"|"series_unsupported_index"|"weight_exceeded"|"too_many_utxos"|"limit_exceeded"|"unknown_after_txid"|"unknown_address"|"unknown_txid"|"unknown_pool"|"out_of_range"|"unindexable_date"|"no_data"|"series_not_found"|"series_retired"|"mempool_not_available"|"state_updating"|"internal_error"|"bad_request"|"overloaded"|"timeout"|"method_not_allowed")} ErrorCode */
/**
 * @typedef {Object} ErrorDetail
 * @property {ErrorType} type - Error category, following the HTTP status
 * @property {ErrorCode} code - Machine-readable error code
 * @property {string} message - Human-readable description
 * @property {string} docUrl - Link to API documentation
 */
/**
 * Error category, following the HTTP status: `invalid_request` (4xx other than 404),
 * `not_found` (404), `unavailable` (503; `Retry-After` when transient), `timeout` (504), `internal`
 * (other 5xx).
 *
 * @typedef {("invalid_request"|"not_found"|"unavailable"|"timeout"|"internal")} ErrorType
 */
/**
 * Always empty: prices are quoted in USD only.
 *
 * @typedef {Object} ExchangeRates
 */
/**
 * A number of things expected from chance: a sum of probabilities.
 *
 * @typedef {number} ExpectedCount
 */
/**
 * Columnar balance bins from 1 satoshi to the 21M BTC cap, each 1/64 of a decade wide (3.7%):
 * bin edges are 10^(i/64) satoshis rounded, so every power of ten starts a bin.
 *
 * @typedef {Object} ExposedBalanceBins
 * @property {Bitcoin[]} min - The bin's lowest balance, in BTC.
 * @property {Bitcoin[]} max - The next bin's lowest balance, which this bin's balances stay under, in BTC.
 * @property {number[]} count - Number of exposed addresses in the bin.
 * @property {Bitcoin[]} supply - BTC they hold.
 */
/**
 * The exposed addresses after a block, by balance: those whose public key the chain shows (a
 * pay-to-key or Taproot address, or any address once it spent) and that hold more than zero.
 *
 * @typedef {Object} ExposedBalances
 * @property {Height} height
 * @property {BlockHash} hash
 * @property {Date} date - UTC date of the represented block's monotonic timestamp (the running maximum of block
 *   times).
 * @property {number} count - Number of exposed addresses holding more than zero.
 * @property {Bitcoin} supply - BTC they hold.
 * @property {ExposedBalanceBins} bins - The balance bins holding any of them, from the lowest balances.
 */
/**
 * Why an address's public key is on show, in the order the reasons are tried.
 *
 * @typedef {(("type")|("spent")|("pending")|("sibling"))} ExposedBy
 */
/**
 * Fee rates in sat/vB by the number of blocks a payment can wait: 1 to 25, 144, 504 and 1008 (`/api/fee-estimates`)
 *
 * @typedef {{ [key: string]: FeeRate }} FeeEstimates
 */
/**
 * A price for a place in a block in time, and how often it was enough lately. What a block took is
 * the rate its cheapest tenth paid at most (`tx_effective_fee_rate_p10`).
 *
 * @typedef {Object} FeePrice
 * @property {FeeRate} rate - sat/vB, rounded up to two digits, and never under the least the server's node takes
 * @property {?number=} inTime - How often it was enough: of the minutes counted, the share at which a block took as little
 *   as this price said then, in time (0.937 is 93.7%, rounded down). Null while `minutes_counted`
 *   is under 1,440, a day's worth.
 * @property {number} minutesCounted - Number of minutes counted: those of the last four weeks whose hour, or day, is over. For
 *   `within_hour`, only those this server followed the mempool in. Minutes close together share
 *   the same blocks: over a single day the share swings by some ten points.
 */
/**
 * A fee rate in satoshis per virtual byte (sat/vB).
 *
 * @typedef {number} FeeRate
 */
/**
 * What to pay now, and what a payment of 140 vbytes made now would get at each fee rate. A larger
 * one waits a little longer.
 *
 * @typedef {Object} FeesNow
 * @property {FeePrice} withinHour - What to pay to be in a block within the hour: just over the rate in the
 *   middle of the next block's room, and never under what half of the last 48 blocks took. While
 *   less than half a block waits, those 48 alone say it.
 * @property {FeePrice} withinDay - What to pay when a day is soon enough: just over what one in four of the last 48 blocks
 *   took. Never more than `within_hour`.
 * @property {RateNow[]} rates - A few dozen rates at most, the dearest first, closest together near the front of the queue. Between two,
 *   take the cheaper one's row: such a rate gets that or better. The last is the least the
 *   server's node takes.
 */
/**
 * Yes or no: 1 yes, 0 no; undefined (null) where the question doesn't apply yet.
 *
 * @typedef {number} Flag
 */
/**
 * A floating-point value without a specific unit.
 *
 * @typedef {number} Float
 */
/**
 * How the answer is written: `json` (the default) or `csv`.
 *
 * @typedef {("json"|"csv")} Format
 */
/**
 * A name a pool went by, up to a block.
 *
 * @typedef {Object} FormerPoolName
 * @property {string} name
 * @property {Height} lastHeight - The last block the pool signed as that, or the last before the day it `announced` its next name
 * @property {?PoolAnnouncement=} announced - The pool's announcement of its next name, where its blocks' own text doesn't date the change
 */
/**
 * BlindBit's transaction submission body.
 *
 * @typedef {Object} ForwardTx
 * @property {string} data - The raw transaction, hexadecimal.
 */
/**
 * Index of a subsidy halving epoch on the active chain.
 *
 * @typedef {number} HalvingEpoch
 */
/**
 * US dollars per PH/s of hash rate per day.
 *
 * @typedef {number} HashPrice
 */
/**
 * Satoshis per PH/s of hash rate per day.
 *
 * @typedef {number} HashValue
 */
/**
 * Hashes per second.
 *
 * @typedef {number} Hashrate
 */
/**
 * @typedef {Object} HashrateEntry
 * @property {Timestamp} timestamp - End of the day the hashrate covers (Unix timestamp), as mempool.space stamps it
 * @property {number} avgHashrate - Average hashrate (H/s)
 */
/**
 * @typedef {Object} HashrateSummary
 * @property {HashrateEntry[]} hashrates
 * @property {DifficultyEntry[]} difficulty
 * @property {number} currentHashrate - Current network hashrate over the trailing 7 days (H/s)
 * @property {number} currentDifficulty
 */
/**
 * @typedef {Object} Health
 * @property {HealthStatus} status
 * @property {("bitview")} service
 * @property {ServerVersion} version
 * @property {string} timestamp - Current server time (ISO 8601)
 * @property {string} startedAt - Server start time (ISO 8601)
 * @property {number} uptimeSeconds - Uptime in seconds
 * @property {Served} served
 * @property {Height} indexedHeight - Height of the last indexed block
 * @property {Height} computedHeight - Height of the last computed block (series)
 * @property {Height} tipHeight - Height of the Bitcoin node's chain tip, as the server last saw it
 * @property {Height} blocksBehind - Number of blocks behind the tip
 * @property {?string} nodeSilentSince - Since when the Bitcoin node answers none of the server's calls (ISO 8601): the time of the
 *   first, once it has waited 5 seconds. Null while it answers. Until it does again, `tip_height`
 *   and `blocks_behind` are as it last gave them
 * @property {?string} nodeAloneSince - Since when the Bitcoin node has had no connection to any other node (ISO 8601), so that no
 *   block reaches it from the network: when the server first found it so. Until it has one again,
 *   blocks may exist that `tip_height` doesn't count. Null while it has one, and if it refuses
 *   `getconnectioncount`. A test chain run on a single node is always without one
 * @property {string} lastIndexedAt - Human-readable timestamp of the last indexed block (ISO 8601)
 * @property {Timestamp} lastIndexedAtUnix - Unix timestamp of the last indexed block
 */
/**
 * The server's health: `healthy` whenever it answers.
 *
 * @typedef {("healthy")} HealthStatus
 */
/**
 * A block height: how many blocks came before it.
 *
 * @typedef {number} Height
 */
/**
 * A confirmed point of the chain: a block height (`840000`) or a UTC calendar day (`YYYY-MM-DD`).
 *
 * @typedef {(Height|Date)} HeightOrDate
 */
/**
 * Bytes as lowercase hexadecimal text, two characters a byte.
 *
 * @typedef {string} Hex
 */
/**
 * @typedef {Object} HistoricalPrice
 * @property {PricePoint[]} prices
 * @property {ExchangeRates} exchangeRates - Exchange rates (currently empty)
 */
/**
 * Which of an address's payments come first.
 *
 * @typedef {("newest"|"oldest")} HistoryOrder
 */
/**
 * Index of an hour.
 *
 * @typedef {number} Hour1
 */
/**
 * Index of a 12-hour period.
 *
 * @typedef {number} Hour12
 */
/**
 * Index of a 4-hour period.
 *
 * @typedef {number} Hour4
 */
/**
 * Aggregation dimension for querying series. Includes time-based (date, week, month, year), block-based (height, tx_index), and address/output type indexes.
 *
 * @typedef {("minute10"|"minute30"|"hour1"|"hour4"|"hour12"|"day1"|"day3"|"week1"|"month1"|"month3"|"month6"|"year1"|"year10"|"halving_epoch"|"difficulty_epoch"|"height"|"tx_index"|"txin_index"|"txout_index"|"empty_script_output_index"|"op_return_output_index"|"p2a_address_index"|"p2ms_output_index"|"p2pk33_address_index"|"p2pk65_address_index"|"p2pkh_address_index"|"p2sh_address_index"|"p2tr_address_index"|"p2wpkh_address_index"|"p2wsh_address_index"|"unknown_script_output_index")} Index
 */
/**
 * The code and message a request for this series alone would have failed with.
 *
 * @typedef {Object} ItemError
 * @property {ErrorCode} code
 * @property {string} message
 */
/**
 * A JSON Schema type: what a series' values are on the wire.
 *
 * @typedef {("null"|"boolean"|"integer"|"number"|"string"|"array"|"object")} JsonType
 */
/**
 * A range of one kind's transactions, numbered from the oldest
 *
 * @typedef {Object} KindTxs
 * @property {number} start - The first transaction's number, from 0
 * @property {number} end - The number after the last transaction's
 * @property {Transaction[]} txs - Oldest first
 */
/**
 * Minutes from now until a waiting payment is in a block.
 *
 * @typedef {Object} LandingMinutes
 * @property {number} early - The earliest that is likely: 0 when the next block can take it
 * @property {number} late - The latest that is likely: one in ten comes later, or never
 * @property {number} likely - The middle: about as likely sooner as later, but more often later at the lowest rates
 */
/**
 * One series' answer among several, in the order asked: the last time, or why there is none.
 *
 * @typedef {(SeriesLastTime|SeriesItemError)} LastTimeItem
 */
/**
 * A series and its newest value.
 *
 * @typedef {Object} LatestValue
 * @property {SeriesName} id
 * @property {Match} match - `full` when its name, its id or one sentence about it says every word of the question; `closest` when none does, or the
 *   question has a date or a "not": it may not be what was meant.
 * @property {number} met - How much of the question the series says, 0 to 1, a rare word counting for more than a common one.
 * @property {?string} summary - What the series is, the first paragraph of its description; `null` when it has none.
 * @property {*} value - As `GET /api/series/{series}/{index}/latest` writes it; `null` where the series has no value at that block.
 * @property {?string} unit - What the value measures; `null` when undocumented.
 * @property {Index} index - The kind of row the value is read at: a block (`height`) where the series has one, else a day (`day1`), else the
 *   first index it is served at.
 * @property {*} row - Which row: a block's height, a period's first day, or its number; `null` when that index has no row yet.
 * @property {?UnfinishedRow} unfinished - The row again when its period isn't over: its value can still change. `null` when only a reorganization can change it.
 */
/**
 * A day and its value.
 *
 * @typedef {Object} LikeDay
 * @property {Date} date
 * @property {number} value
 */
/**
 * Maximum number of results to return; each parameter states what omitting it means.
 *
 * @typedef {number} Limit
 */
/** @typedef {("error"|"warn"|"info"|"debug"|"trace")} LogLevel */
/**
 * One line of the server's log.
 *
 * @typedef {Object} LogLine
 * @property {number} seq - Its place in this process's log, from 0 with no gaps.
 * @property {number} unixMs - When it was logged, in Unix milliseconds.
 * @property {LogLevel} level
 * @property {string} text - What the log files show after the level: a request's status, method, path and duration, or a message and its fields.
 */
/**
 * The server's last log lines, oldest first.
 *
 * @typedef {Object} Logs
 * @property {number} startedUnixMs - When this server process began its log, in Unix milliseconds: another than the last answer's is another
 *   process, this server restarted or another server.
 * @property {LogLine[]} lines
 * @property {string} next - Where this answer ends: sent back as `after`, the lines since. `{started_unix_ms}-{seq}`, the process and the
 *   `seq` of the next line it will log; to pass back as it is, not to read.
 */
/**
 * Whether a series is what was asked for.
 *
 * @typedef {(("full")|("closest"))} Match
 */
/**
 * Block info in a mempool.space like format for fee estimation.
 *
 * @typedef {Object} MempoolBlock
 * @property {number} blockSize - Sum of the transactions' serialized sizes in bytes (witness + non-witness), without header
 *   or coinbase.
 * @property {number} blockVSize - The transactions' weight over 4, unrounded (mempool.space's): the block's virtual size
 * @property {number} nTx - Number of transactions in the projected block
 * @property {Sats} totalFees - Total fees in satoshis
 * @property {FeeRate} medianFee - Median fee rate in sat/vB
 * @property {FeeRate[]} feeRange - Vsize-weighted percentiles of the transactions' CPFP chunk fee rates, in sat/vB:
 *   [0, 10, 25, 50, 75, 90, 100] for the first block, [5, 10, 25, 50, 75, 90, 95] for the
 *   later projected ones
 */
/**
 * A projected mempool block with its transactions in block order: every block, block 0 the next,
 * packed much as Core's block assembler packs, ranked by signed modified fees within Core's default
 * budgets, with paid-fee statistics. Returned by `GET /api/mempool-blocks/{index}`.
 *
 * @typedef {Object} MempoolBlockContent
 * @property {MempoolBlockHash} hash - Pass as `since` to `GET /api/mempool-blocks/{index}/diff/{since}` to follow changes.
 * @property {MempoolBlock} stats
 * @property {MempoolTxSummary[]} transactions - The transactions in block order, each in its light shape: the whole body is at
 *   `GET /api/tx/{txid}`.
 */
/**
 * A projected mempool block's changes since a prior copy identified by `since`. Returned by
 * `GET /api/mempool-blocks/{index}/diff/{since}`.
 *
 * `order` alone is the new block, and a `New` entry replaces what was known of its txid (a
 * transaction whose body changed comes back as `New`, not in `removed`). `removed` lists the
 * txids that left the block since `since`: evict what was cached for them. When the server
 * doesn't hold the copy at `since` (aged out, another server's, or from before a restart), the
 * diff is from no copy: `since` is `"0"`, every entry is `New` and `removed` is empty, so replace
 * the copy and drop what was cached for txids not in `order`.
 *
 * @typedef {Object} MempoolBlockDiff
 * @property {MempoolBlockHash} hash - The block's current hash. Use as `since` on the next diff call.
 * @property {MempoolBlockHash} since - The prior hash the diff was computed against: the `since` asked for, or `"0"` when the
 *   server doesn't hold that copy (then `order` replaces it).
 * @property {MempoolBlock} stats - Stats of the new block; they can change while every transaction is retained.
 * @property {MempoolBlockDiffEntry[]} order - The new block in order. Each entry is either a run of the prior copy's transactions,
 *   `[start, count]`, or a transaction in its light shape.
 * @property {Txid[]} removed - Txids that left the projected block since `since` (confirmed, evicted, replaced, or moved
 *   to another block).
 */
/**
 * One stretch of the new block in a `MempoolBlockDiff`.
 *
 * Untagged on the wire so JSON type disambiguates the variants:
 * - `Retained(run)` serializes as `[start, count]`: the prior block's transactions
 *   `start..start + count` (which the client cached at `since`), kept in order.
 * - `New(tx)` serializes as a transaction in its light shape: one that was new or changed since
 *   the prior block and takes this position.
 *
 * @typedef {(RetainedRun|MempoolTxSummary)} MempoolBlockDiffEntry
 */
/**
 * Content hash of a projected mempool block, including its statistics and complete
 * transaction bodies. Opaque token, distinct from HTTP ETag formatting: pass back to
 * `GET /api/mempool-blocks/{index}/diff/{since}` to follow changes.
 * A decimal string, since JavaScript numbers can't hold every 64-bit value.
 *
 * @typedef {string} MempoolBlockHash
 */
/**
 * A projected mempool block's position, as `/api/v1/fees/mempool-blocks` lists them: 0 is the
 * next block.
 *
 * @typedef {number} MempoolBlockIndex
 */
/**
 * Mempool statistics with incrementally maintained fee histogram.
 *
 * @typedef {Object} MempoolInfo
 * @property {number} count - Number of transactions in the mempool
 * @property {VSize} vsize - Total virtual size of all transactions in the mempool (vbytes), sigop-adjusted as Bitcoin
 *   Core's `getmempoolinfo` `bytes` and every fee rate measure it
 * @property {Sats} totalFee - Total fees of all transactions in the mempool (satoshis)
 * @property {number[][]} feeHistogram - Fee histogram as Esplora bins it: `[[fee_rate, vsize], ...]` by descending fee rate, each
 *   entry the vsize of the transactions paying from its fee rate up to the previous entry's,
 *   a bin closing at the first fee rate change past 50,000 vB
 */
/**
 * Where a waiting transaction stands in the mempool's line, the order the projected blocks take
 * it in: exact in the projected blocks, by rank only past them. Transactions that pay for one
 * another (CPFP) and are mined together hold one place: what is ahead of one is ahead of them all.
 *
 * @typedef {Object} MempoolPosition
 * @property {number} block - Its projected block, 0 the next one, as `/api/v1/fees/mempool-blocks` lists them. That
 *   list's last entry can hold more than a block: the count goes on through it, one more for
 *   each block's worth of room ahead there, so it is an estimate from that entry on.
 * @property {VSize} vsizeAhead - Room taken ahead of it, from the front of the line (vbytes)
 * @property {number} countAhead - Number of transactions ahead of it
 */
/**
 * What is new in one of the next blocks: a column a fact, a value a payment. Then the people who signed, one after
 * another over all these payments, and a value for each who is new.
 *
 * @typedef {Object} MempoolQueueBlock
 * @property {VSize[]=} vsize - Weight over 4, rounded up.
 * @property {Sats[]=} fee - Sats.
 * @property {number[]=} rate - Sats for 1,000 vB, where the payment is packed by another rate than its own fee over its size, as one that spends
 *   from it pays for both. 0 where it isn't.
 * @property {number[]=} more - Behind the seventh block: how many more payments than one are in the pile.
 * @property {Sats[]=} sentLeast - The sats it sends to others at least. What goes back to an address it spends from doesn't count; and where at most a
 *   hundredth of all does and several addresses get something, the largest share doesn't either, as it may be change.
 * @property {number[]=} allToOneAddress - 1 where one address gets all that doesn't go back, else 0.
 * @property {number[]=} firstSeen - The minute this server's node first saw it (Unix time over 60), each as the step from the one before.
 * @property {number[]=} kind - The kind of address most of its coins come from, by number: 0 `1…`, 1 `3…`, 2 `bc1q…`, 3 a long `bc1q…`, 4 `bc1p…`,
 *   5 none of these, 6 keys without an address.
 * @property {number[]=} txKind - What the payment is, by number, the first of these that fits: 5 a token, as one of its `OP_RETURN` outputs is Runes,
 *   Omni, Open Assets, Colu or CoinSpark; 6 a token written as an inscription, as BRC-20's are, if any of its
 *   inscriptions is one; or else its first inscription, whose sender declares it 7 a picture, 8 text, 9 sound, 10 video,
 *   or 11 anything else, a page, a script, an unknown or a broken type; 4 other data in an `OP_RETURN` output; 3 a
 *   CoinJoin by its looks; 2 a consolidation, at least five times as many inputs as outputs; 1 a batch payout, the
 *   reverse; 0 none of these. An inscription or a CoinJoin isn't seen before the coins it spends are known. The type is
 *   what the sender declares, not what the inscription holds, and whether a token's own ledger accepts the payment isn't
 *   known here. Once it's in a block, `GET /api/txs/day/{date}` and the series go by the same rules, but neither tells
 *   one inscription from another, and the series count an inscription, an `OP_RETURN`, a consolidation or a batch payout
 *   whatever else the payment is.
 * @property {number[]=} taprootKeyOnly - 1 where somebody signed and all did by their address's Taproot key alone, no script told.
 * @property {string=} look - The last hex digit of its ID, all in one text.
 * @property {number[]=} signers - How many people signed it.
 * @property {number[]=} who - Each who signed: 0 somebody new, who gets the next number; 1 the same as the one before, in the block before too;
 *   else their number and 2. The numbers are those from before this step.
 * @property {string=} face - Of each somebody new, the last four hex digits of what their key's own address carries: its hash, or the key itself
 *   in a Taproot one. Of the first who signs for a script's address (`3…` or a long `bc1q…`), those of that address's
 *   hash instead. All in one text.
 * @property {number[]=} age - How old the oldest address is that they signed for at the payment they stand at: 0 in no block yet, then 1 for the
 *   last 6 blocks, 2 for 144, 3 for 4,320, 4 for 52,560, 5 for 262,800, 6 before. 4 for keys without an address. 7 if it
 *   can't be read: `coins` may be too few then.
 * @property {number[]=} coins - How many coins those addresses still hold once all that waits is through: 0 none, 1 up to 9, 2 up to 99, 3 more. An
 *   address counts for one person: the first who signed for it at the newest payment it pays for, if they stand there.
 */
/**
 * Who changed, and to what: two rows of the same length. The first has their numbers, each as the step from the one
 * before, the second what is now true of each.
 *
 * @typedef {[number[], number[]]} MempoolQueueChanges
 */
/**
 * A block found: its height; 1 if it took more than half of block 1, else 0; and how many payments it took that never
 * waited here.
 *
 * @typedef {[Height, number, number]} MempoolQueueFound
 */
/**
 * A payment of a version of the queue: its number and its ID. Returned by `GET /api/mempool/queue/{version}/{payment}`.
 *
 * @typedef {Object} MempoolQueuePayment
 * @property {number} number
 * @property {Txid} txid
 */
/**
 * One step of the queue: what happened since the one before to the payments waiting in the next seven blocks, and to
 * those who signed them. `GET /api/mempool/queue` answers with one, from nothing; `GET /api/mempool/queue/diff/{since}`
 * with all after yours.
 *
 * Hold two lists: the payments, block by block, and the people, each numbered from 0, in the order the payments first
 * name them. A person is a key that signed. The first who signs for a script's address (`3…` or a long `bc1q…`) is that
 * address instead: so two keys can be one person, and one key several. Take a step in this order:
 * 1. Without `from`, start with both lists empty.
 * 2. For each of `found` whose second number is 1, every payment outside block 1 moves up a block. Then `gone` leave and
 *    `moved` stand in another block, by the numbers you hold.
 * 3. Put the payments of each block in the order of the numbers you hold, those that moved there among them: one from a
 *    nearer block stands before those already there. Behind them add the new ones of each of `blocks`, and number both
 *    lists again: a person whom no payment names any more is gone.
 * 4. Set `rate`, `at`, `age` and `coins`, by the new numbers.
 *
 * A list with nothing in it is left out, and so is a column of zeros. Pass over names you don't know: more may come.
 *
 * All who wait behind the seventh block come in steps of the same kind, for whoever asks with `behind` as `since`. There
 * each payment of the lists is a pile: all by the same first signer, with the same `vsize`, `fee`, `kind`, `tx_kind` and
 * `look`, with how many `more` than one. `more` stands where `rate` does, in `sum` too, and nothing else is told of a
 * pile. Its one block is all that is behind the seventh.
 *
 * @typedef {Object} MempoolQueueStep
 * @property {?string=} from - The step this one follows. Left out: it starts from nothing and replaces all you hold.
 * @property {string=} to - This step's name: the next `since`, and the version its numbers are asked with.
 * @property {MempoolQueueFound[]=} found - The blocks found, oldest first.
 * @property {Height[]=} undone - Heights whose blocks count no more, as another branch replaced them. Their payments wait again, as new ones.
 * @property {MempoolQueueChanges=} gone - The payments that left: with the block of that height, or 0 for good (replaced, dropped, or changed and told anew),
 *   or -1 further back than the seventh block. Of piles, those with nothing left in them, all with 0.
 * @property {MempoolQueueChanges=} moved - The payments that stand in another block, and which, from 0.
 * @property {MempoolQueueChanges=} rate - The payments whose `rate` changed.
 * @property {MempoolQueueChanges=} more - The piles that grew or shrank, and how many more payments than one are now in each.
 * @property {MempoolQueueChanges=} at - The people who stand at another payment, by its number, than the last that named them: they stand at the newest
 *   they signed.
 * @property {MempoolQueueChanges=} age - The people whose `age` changed. After a block with more to look up than fits in 4 seconds, some stay as they were for
 *   a step or more, and their `coins` too.
 * @property {MempoolQueueChanges=} coins - The people whose `coins` changed.
 * @property {[number, VSize]=} rest - How many payments wait behind the seventh block in all, and their virtual size.
 * @property {number=} sum - One number over both lists as they now are, to check yours by: start at 1, and for each number `n` below, in turn,
 *   `h = (h ^ n) * 0x9e3779b1`, then `h ^= h >>> 15`, in 32 bits. For each payment: its block, `vsize`, `fee`, the fee
 *   over 2^32, `rate`, `sent_least`, the same over 2^32, `all_to_one_address`, `first_seen`, `kind`,
 *   `taproot_key_only`, `look`, how many signed it, and each one's number. Then for each person: `face`, `age`, `coins`
 *   and the number of the payment they stand at. `tx_kind` isn't in it.
 * @property {MempoolQueueBlock[]=} blocks - What is new in each of the next blocks, the next one first.
 */
/**
 * An unconfirmed transaction in esplora's light shape, as `/api/mempool/recent` and the projected
 * mempool blocks list them: the whole body is at `GET /api/tx/{txid}`.
 *
 * @typedef {Object} MempoolTxSummary
 * @property {Txid} txid
 * @property {Sats} fee - Transaction fee (sats)
 * @property {VSize} vsize - Virtual size (vbytes)
 * @property {Sats} value - Total value (sats): of the inputs (outputs plus `fee`) in `/api/mempool/recent`, of the
 *   outputs in projected mempool blocks, as mempool.space lists each
 * @property {?Sats=} valueReturned - The part of `value` (sats) that goes back to an address the transaction was spent from:
 *   most likely change, or somebody paying themselves. Change sent to a fresh address can't be
 *   told apart and counts as sent. Scripts are compared, so an output without an address counts
 *   too. In projected mempool blocks only, and left out while an output the transaction spends
 *   isn't known yet
 */
/**
 * A merkle tree node: a double-SHA256 hash, hex-encoded in Bitcoin's display byte order.
 *
 * @typedef {string} MerkleNode
 */
/**
 * Merkle inclusion proof for a transaction
 *
 * @typedef {Object} MerkleProof
 * @property {Height} blockHeight
 * @property {MerkleNode[]} merkle - Merkle proof path, from the transaction's sibling up
 * @property {number} pos - Transaction position in the block (0-indexed)
 */
/**
 * Index of a 10-minute period.
 *
 * @typedef {number} Minute10
 */
/**
 * Index of a 30-minute period.
 *
 * @typedef {number} Minute30
 */
/**
 * Index of a month.
 *
 * @typedef {number} Month1
 */
/**
 * Index of a quarter (3 months).
 *
 * @typedef {number} Month3
 */
/**
 * Index of a half-year (6 months).
 *
 * @typedef {number} Month6
 */
/**
 * A Pendulum mood: 0 Optimism, 1 Calm, 2 Anxiety, 3 Hope, 4 Doubt, 5 Worry, 6 Relief, 7 Apathy,
 * 8 Fear; undefined (null) before the Pendulum has its inputs.
 *
 * @typedef {number} Mood
 */
/**
 * A multiple: one value over another of its kind, 1 at parity (MVRV, SOPR, a price over its
 * average).
 *
 * @typedef {number} Multiple
 */
/**
 * A number of things that fits 31 bits; undefined (null) where it doesn't apply yet, such as
 * a count over a history that hasn't started.
 *
 * @typedef {number} NullableCount
 */
/**
 * A payment of the queue, by its number there or its transaction ID.
 *
 * @typedef {(number|Txid)} NumberOrTxid
 */
/**
 * Open, high, low and close prices in US dollars per bitcoin: [open, high, low, close].
 *
 * @typedef {Dollars[]} OHLCDollars
 */
/**
 * The coins that moved in some blocks after staying still for at least an age, by the block each
 * had last moved in
 *
 * @typedef {Object} OldCoins
 * @property {Height} first - The first block read
 * @property {Height} last - The last block read: for a day not over, the latest
 * @property {Sats} value - Sats moved, those of every origin
 * @property {number} coins - How many coins (transaction outputs) that was, those of every origin
 * @property {number} origins - How many blocks the coins had come in with: above 100, `longest` leaves some out
 * @property {OldCoinsOrigin[]} longest - The blocks the coins had come in with, each with those of its coins that moved: oldest
 *   first, 100 at most
 * @property {OldCoinsOrigin[]} largestByMonth - The one that the most bitcoin moved from, of each month there is any from (the older of
 *   two equals): oldest month first
 */
/**
 * The coins that had come in with one block, and moved in the blocks read after staying still for
 * at least the age asked, in whichever payments
 *
 * @typedef {Object} OldCoinsOrigin
 * @property {Height} lastMovedHeight - The block they had last moved in, or were mined in
 * @property {Timestamp} lastMovedTime - That block's header time, in Unix seconds
 * @property {Sats} value - Sats moved
 * @property {number} coins - How many coins (transaction outputs) that was
 * @property {Sats} mined - Sats of `value` that had never moved since they were mined: coins straight from that
 *   block's coinbase transaction
 * @property {number} worthThen - US dollars they were worth when they had last moved; null before the first price
 * @property {number} worth - US dollars they were worth on moving, each at the price of the block it moved in; null when
 *   one moved before the first price
 */
/**
 * The oldest coin that moved on each UTC day, in columns with an entry a day from 1 January 2009
 * on, as the series at `day1` have them; null on a day that moved none
 *
 * @typedef {Object} OldestCoins
 * @property {(?Height)[]} height - The block it moved in
 * @property {(?Height)[]} lastMovedHeight - The block it had last moved in, or was mined in
 * @property {(?Timestamp)[]} lastMovedTime - That block's header time, in Unix seconds
 * @property {(?Sats)[]} value - Sats it held
 * @property {(?Sats)[]} mined - Sats of `value` that had never moved since they were mined: all of it or 0
 */
/**
 * Protocol or format detected in an OP_RETURN output.
 *
 * @typedef {("runes"|"witness_commitment"|"veriblock"|"omni"|"stacks"|"blockstack"|"colu"|"open_assets"|"komodo"|"coinspark"|"poet"|"docproof"|"factom"|"eternity_wall"|"bitproof"|"ascribe"|"stampery"|"bip47"|"bare_hash"|"text"|"empty"|"unknown")} OpReturnKind
 */
/**
 * Index of an OP_RETURN output.
 *
 * @typedef {TypeIndex} OpReturnOutputIndex
 */
/**
 * One of the stencil's round-dollar amounts.
 *
 * @typedef {Object} OracleAmount
 * @property {number} dollars - The amount, in dollars.
 * @property {number} offset - Its bin minus $100's: `round(log10(dollars / 100) * 200)`.
 */
/**
 * The oracle at one block: what it counted (`histogram`, `outputs`), where it looked (`first_bin`,
 * `scores`), what it found (`bin`, `price`) and how well its stencil fits around that (`fit`,
 * `stencil`).
 *
 * Bins are the oracle's log scale of amounts in sats, 200 a decade: amount `sats` is in bin
 * `round(log10(sats) * 200)`, bin 0 at 1 sat to bin 2399 just under 10^12. Read as where $100
 * lands, a bin is a price: `10^(10 - bin / 200)` dollars, higher bins lower prices.
 *
 * @typedef {Object} OracleBlock
 * @property {Height} height - The block's height; live with the mempool, the next block's.
 * @property {BlockHash} hash - The confirmed block it was read at: this block's hash; live with the mempool, the tip's
 *   (block `height - 1`), the one the mempool is blended onto.
 * @property {boolean} mempool - Whether it's the live reading with the mempool blended in as the next block (`outputs` the
 *   mempool's), rather than a confirmed block's.
 * @property {Dollars} price - The price it found, in dollars: `bin` as a price, to the cent.
 * @property {number} bin - The bin it picked, refined between bins by a parabola through its score and its neighbours'
 *   when it's their local maximum.
 * @property {number} firstBin - The search window's first candidate bin: 12 below the block before's answer, rounded, 24
 *   candidates in all.
 * @property {number[]} scores - Each candidate's score, from `first_bin` on, unitless: for each of the 19 round-dollar
 *   amounts ($1, 2, 3, 5, 10, 15, 20, 25, 30, 50, 100, 150, 200, 300, 500, 1k, 2k, 5k, 10k),
 *   the histogram's count where that amount lands if $100 is at the candidate, over that
 *   amount's peak in the window, summed. The pick is the highest of the candidates with counts on
 *   at least two amounts; without one, or with all zero (no payments in the window), the oracle
 *   kept the block before's answer.
 * @property {number[]} histogram - The smoothed histogram it scored, 2,400 bins: the block's payments and the 11 blocks'
 *   before it (live, the mempool's as the next block's), each block's counts weighted
 *   `(2/7) * (5/7)^age`, the newest at age 0.
 * @property {OracleOutputs} outputs - The block's own outputs (live, the mempool's) as the oracle's filter judged them.
 * @property {OracleFit} fit - How well the stencil fits around the answer: every bin within 120 of `bin` (rounded),
 *   scored as `scores` scores a candidate, with each amount's peak taken over this wider
 *   window. It peaks at the price and echoes where other amounts pass for $100, as at double
 *   and half.
 * @property {OracleAmount[]} stencil - The stencil it scores with: each round-dollar amount and where it lands from $100's bin.
 */
/**
 * One block's payments read as round dollars, over the oracle's search window for it.
 *
 * @typedef {Object} OracleBlockPayments
 * @property {Height} height
 * @property {number} firstBucket - The first bucket's index: the window's first bin's lower edge (half a bin under it) over
 *   `step`.
 * @property {number[]} counts - The readings in each bucket from `first_bucket` on: bucket `first_bucket + k` at index `k`.
 */
/**
 * Scores over a run of bins.
 *
 * @typedef {Object} OracleFit
 * @property {number} firstBin - The first bin scored.
 * @property {number[]} scores - Each bin's score, from `first_bin` on, unitless.
 */
/**
 * A block's outputs as the oracle's filter judged them: each skipped one under the first rule
 * that skips it, in the filter's order, and the payments it kept. They add up to the block's
 * outputs.
 *
 * @typedef {Object} OracleOutputs
 * @property {number} coinbase - The coinbase's: new coins, not payments.
 * @property {number} fanOut - Those of transactions with more outputs than the fan-out cap (250; 100 before height
 *   630,000): batch payouts.
 * @property {number} opReturn - Those of transactions carrying an OP_RETURN output: data, not payments.
 * @property {number} taproot - Taproot outputs: mostly protocol traffic.
 * @property {number} dust - Under 1,000 sats.
 * @property {number} roundBtc - Round amounts in bitcoin (within 0.1% of 1, 2, 3, 5 or 6 times a power of ten sats).
 * @property {number} payments - The rest: the payments it counted.
 */
/**
 * 144 blocks' payments, each read as each of the oracle's 19 round-dollar amounts ($1 to
 * $10,000) at its exact amount in sats, counted by the price each reading implies in buckets a
 * tenth of the oracle's bins.
 *
 * A reading of `sats` as `amount` dollars implies $100 lands at bin
 * `(log10(sats) + 2 - log10(amount)) * 200`; bucket `b` holds the readings in bins
 * `[b * step, (b + 1) * step)`, prices from `10^(10 - (b + 1) * step / 200)` up to
 * `10^(10 - b * step / 200)` dollars.
 *
 * @typedef {Object} OraclePayments
 * @property {BlockHash} hash - The last block's hash: it commits to every block before it.
 * @property {number} step - A bucket's width in oracle bins: 0.1, a price range of 0.115%.
 * @property {OracleBlockPayments[]} blocks - Each block's, in order.
 */
/**
 * The output a transaction input spends: its transaction index and output position, written as
 * `{"tx_index": N, "vout": M}` (coinbase inputs: `{"tx_index": 4294967295, "vout": 4294967295}`).
 *
 * @typedef {Object} OutPoint
 * @property {TxIndex} txIndex
 * @property {Vout} vout
 */
/**
 * An output's script type (P2PKH, P2WPKH, P2SH, P2TR…).
 *
 * @typedef {("p2pk65"|"p2pk33"|"p2pkh"|"p2ms"|"p2sh"|"op_return"|"p2wpkh"|"p2wsh"|"p2tr"|"p2a"|"empty_script"|"unknown_script")} OutputType
 */
/**
 * Output type names used by Esplora and mempool.space.
 *
 * @typedef {("p2pk"|"p2pkh"|"multisig"|"p2sh"|"op_return"|"v0_p2wpkh"|"v0_p2wsh"|"v1_p2tr"|"anchor"|"empty"|"unknown")} OutputTypeNormalized
 */
/**
 * Index of a P2A (pay-to-anchor) address.
 *
 * @typedef {TypeIndex} P2AAddressIndex
 */
/**
 * The 2-byte witness program of a P2A (pay-to-anchor) output.
 *
 * @typedef {string} P2ABytes
 */
/**
 * Index of a P2MS (bare multisig) output.
 *
 * @typedef {TypeIndex} P2MSOutputIndex
 */
/**
 * Index of a P2PK address with a compressed (33-byte) public key.
 *
 * @typedef {TypeIndex} P2PK33AddressIndex
 */
/**
 * A compressed (33-byte) public key.
 *
 * @typedef {string} P2PK33Bytes
 */
/**
 * Index of a P2PK address with an uncompressed (65-byte) public key.
 *
 * @typedef {TypeIndex} P2PK65AddressIndex
 */
/**
 * An uncompressed (65-byte) public key.
 *
 * @typedef {string} P2PK65Bytes
 */
/**
 * Index of a P2PKH address.
 *
 * @typedef {TypeIndex} P2PKHAddressIndex
 */
/**
 * The 20-byte public key hash of a P2PKH output.
 *
 * @typedef {string} P2PKHBytes
 */
/**
 * Index of a P2SH address.
 *
 * @typedef {TypeIndex} P2SHAddressIndex
 */
/**
 * The 20-byte script hash of a P2SH output.
 *
 * @typedef {string} P2SHBytes
 */
/**
 * Index of a P2TR (taproot) address.
 *
 * @typedef {TypeIndex} P2TRAddressIndex
 */
/**
 * The 32-byte output key of a P2TR output.
 *
 * @typedef {string} P2TRBytes
 */
/**
 * Index of a P2WPKH address.
 *
 * @typedef {TypeIndex} P2WPKHAddressIndex
 */
/**
 * The 20-byte public key hash of a P2WPKH output.
 *
 * @typedef {string} P2WPKHBytes
 */
/**
 * Index of a P2WSH address.
 *
 * @typedef {TypeIndex} P2WSHAddressIndex
 */
/**
 * The 32-byte script hash of a P2WSH output.
 *
 * @typedef {string} P2WSHBytes
 */
/**
 * A paginated list of available series names (up to 1,000 per page)
 *
 * @typedef {Object} PaginatedSeries
 * @property {number} currentPage - Current page number (0-indexed)
 * @property {number} maxPage - Maximum valid page index (0-indexed)
 * @property {number} totalCount
 * @property {number} perPage
 * @property {boolean} hasMore
 * @property {SeriesName[]} series
 */
/**
 * Bitcoin paid into outputs of each type.
 *
 * @typedef {Object} PaidByType
 * @property {Bitcoin} p2pk - Uses pay-to-public-key outputs, with a 33- or 65-byte key.
 * @property {Bitcoin} p2pkh - Uses pay-to-public-key-hash outputs.
 * @property {Bitcoin} p2ms - Uses bare pay-to-multisig outputs.
 * @property {Bitcoin} p2sh - Uses pay-to-script-hash outputs.
 * @property {Bitcoin} p2wpkh - Uses version-0 pay-to-witness-public-key-hash outputs.
 * @property {Bitcoin} p2wsh - Uses version-0 pay-to-witness-script-hash outputs.
 * @property {Bitcoin} p2tr - Uses pay-to-Taproot outputs.
 * @property {Bitcoin} p2a - Uses pay-to-Anchor outputs.
 * @property {Bitcoin} emptyScript - Uses outputs with an empty locking script.
 * @property {Bitcoin} unknownScript - Uses outputs that do not match another recognized locking-script type.
 * @property {Bitcoin} opReturn - Paid into `OP_RETURN` outputs, which nobody can spend.
 */
/**
 * The blocks `is_patoshi` marks, likely mined by Satoshi, and which of their coins have moved
 *
 * @typedef {Object} PatoshiBlocks
 * @property {string} about - What the list claims and what it doesn't, in a sentence
 * @property {Sats} unmoved - Sats these blocks mined that have never moved: `patoshi_supply` at the latest block
 * @property {Sats} value - Sats each block mined, except those in `other_values`
 * @property {PatoshiValue[]} otherValues - The blocks that mined another amount: those with fees, and block 0 at 0, whose 50 BTC can
 *   never be spent
 * @property {PatoshiDay[]} days - The blocks by UTC day, oldest first; a day without any is left out
 * @property {PatoshiMove[]} moved - The blocks whose coins have moved, by height
 * @property {number} unmarkedBlocks - The other blocks up to the last marked one, nearly all other miners'
 * @property {number} unmarkedUnmovedBlocks - How many of those mined coins that have never moved. About 1,100 of them are likely the
 *   pattern's own, which `is_patoshi` leaves out: other miners' are nearer 3,800
 */
/**
 * One day's blocks
 *
 * @typedef {Object} PatoshiDay
 * @property {Date} date - UTC day, on the running maximum of block times, as the series by day have it
 * @property {Height[]} heights - The day's blocks
 */
/**
 * A block whose coins have moved
 *
 * @typedef {Object} PatoshiMove
 * @property {Height} height
 * @property {Sats} value - Sats
 * @property {Height} movedHeight - The block that spent them
 * @property {Timestamp} movedTime - That block's header time, in Unix seconds
 */
/**
 * What one block mined
 *
 * @typedef {Object} PatoshiValue
 * @property {Height} height
 * @property {Sats} value - Sats
 */
/**
 * A fraction per day.
 *
 * @typedef {number} PerDay
 */
/**
 * Events per second.
 *
 * @typedef {number} PerSecond
 */
/**
 * A percentage: a ratio times 100.
 *
 * @typedef {number} Percent
 */
/**
 * A step of Stack's smart plan: 0 waiting, 1 on the floors, 2 all in, 3 keep buying; undefined
 * (null) before the plan has its inputs.
 *
 * @typedef {number} PlanStep
 */
/**
 * Where a pool announced its new name.
 *
 * @typedef {Object} PoolAnnouncement
 * @property {Date} date - The day it did, in UTC
 * @property {string} source
 */
/**
 * Block counts for different time periods
 *
 * - `all`: Total blocks mined (all time)
 * - `24h`: Blocks mined in last 24 hours
 * - `1w`: Blocks mined in last week
 * @typedef {{ all: number, "24h": number, "1w": number }} PoolBlockCounts
 */
/**
 * Pool's share of total blocks for different time periods
 *
 * - `all`: Share of all blocks (0.0 - 1.0)
 * - `24h`: Share of blocks in last 24 hours (0.0 - 1.0)
 * - `1w`: Share of blocks in last week (0.0 - 1.0)
 * @typedef {{ all: number, "24h": number, "1w": number }} PoolBlockShares
 */
/**
 * @typedef {Object} PoolDetail
 * @property {PoolDetailInfo} pool
 * @property {PoolBlockCounts} blockCount
 * @property {PoolBlockShares} blockShare
 * @property {number} estimatedHashrate - Estimated hashrate over the last 24 hours, from the blocks mined (H/s)
 * @property {?number} reportedHashrate - Self-reported hashrate (if available, H/s)
 * @property {?number} avgBlockHealth - Mean match rate (percent) of all the pool's blocks this server holds an audit of; null when
 *   it holds none. Blocks without one are left out: audits start when the server first ran with
 *   them.
 * @property {string} totalReward - Total reward earned by this pool: coinbase output value of every block it mined (sats),
 *   as a decimal string
 */
/**
 * @typedef {Object} PoolDetailInfo
 * @property {number} id - One-based pool ID, matching mempool.space's `id`
 * @property {string} name
 * @property {string} link - Pool website URL
 * @property {Address[]} addresses - Known payout addresses
 * @property {string[]} regexes - Coinbase tags, matched as case-insensitive substrings
 * @property {PoolSlug} slug - URL-friendly pool identifier
 * @property {number} uniqueId - Zero-based pool ID, matching mempool.space's `unique_id`
 */
/**
 * @typedef {Object} PoolHashrateEntry
 * @property {Timestamp} timestamp - Unix timestamp
 * @property {number} avgHashrate - Average hashrate (H/s)
 * @property {number} share - Pool's share of total network hashrate (0.0 - 1.0)
 * @property {string} poolName
 */
/**
 * @typedef {Object} PoolInfo
 * @property {string} name
 * @property {PoolSlug} slug - URL-friendly pool identifier
 * @property {number} uniqueId - Zero-based pool ID, matching mempool.space's `unique_id`
 * @property {FormerPoolName[]} formerNames - The names it had before, oldest first: a block up to `last_height` is that name's
 */
/**
 * A mining pool's slug, as written in URLs: `GET /api/v1/mining/pools` lists them.
 *
 * @typedef {("unknown"|"blockfills"|"ultimuspool"|"terrapool"|"luxor"|"1thash"|"cloverpool"|"bitfarms"|"huobipool"|"wayicn"|"canoepool"|"btctop"|"bitcoincom"|"175btc"|"gbminers"|"axbt"|"asicminer"|"bitminter"|"bitcoinrussia"|"btcserv"|"simplecoinus"|"btcguild"|"eligius"|"ozcoin"|"eclipsemc"|"maxbtc"|"triplemining"|"coinlab"|"50btc"|"ghashio"|"stminingcorp"|"bitparking"|"mmpool"|"polmine"|"kncminer"|"bitalo"|"f2pool"|"hhtt"|"megabigpower"|"mtred"|"nmcbit"|"yourbtcnet"|"givemecoins"|"braiinspool"|"antpool"|"multicoinco"|"bcpoolio"|"cointerra"|"kanopool"|"solock"|"ckpool"|"nicehash"|"bitclub"|"bitcoinaffiliatenetwork"|"btcc"|"bwpool"|"exxbw"|"bitsolo"|"bitfury"|"21inc"|"digitalbtc"|"8baochi"|"mybtccoinpool"|"tbdice"|"hashpool"|"nexious"|"bravomining"|"hotpool"|"okexpool"|"bcmonster"|"1hash"|"bixin"|"tatmaspool"|"viabtc"|"connectbtc"|"batpool"|"waterhole"|"dcexploration"|"dcex"|"btpool"|"58coin"|"bitcoinindia"|"shawnp0wers"|"phashio"|"rigpool"|"haozhuzhu"|"7pool"|"miningkings"|"hashbx"|"dpool"|"rawpool"|"haominer"|"helix"|"bitcoinukraine"|"poolin"|"secretsuperstar"|"tigerpoolnet"|"sigmapoolcom"|"okpooltop"|"hummerpool"|"tangpool"|"bytepool"|"spiderpool"|"novablock"|"miningcity"|"binancepool"|"minerium"|"lubiancom"|"okkong"|"aaopool"|"emcdpool"|"foundryusa"|"sbicrypto"|"arkpool"|"purebtccom"|"marapool"|"kucoinpool"|"entrustcharitypool"|"okminer"|"titan"|"pegapool"|"btcnuggets"|"cloudhashing"|"digitalxmintsy"|"telco214"|"btcpoolparty"|"multipool"|"transactioncoinmining"|"btcdig"|"trickysbtcpool"|"btcmp"|"eobot"|"unomp"|"patels"|"gogreenlight"|"bitcoinindiapool"|"ekanembtc"|"canoe"|"tiger"|"1m1x"|"zulupool"|"secpool"|"ocean"|"whitepool"|"wiz"|"wk057"|"futurebitapollosolo"|"carbonnegative"|"portlandhodl"|"phoenix"|"neopool"|"maxipool"|"bitfufupool"|"gdpool"|"miningdutch"|"publicpool"|"miningsquared"|"innopolistech"|"btclab"|"parasite"|"redrockpool"|"est3lar"|"braiinssolo"|"solopoolcom"|"noderunners"|"dmnd"|"trustpool"|"2miners")} PoolSlug
 */
/**
 * Mining pool with block statistics for a time period
 *
 * @typedef {Object} PoolStats
 * @property {number} poolId - One-based pool ID, matching mempool.space's `id`
 * @property {string} name
 * @property {string} link - Pool website URL
 * @property {number} blockCount
 * @property {number} rank - Pool ranking by block count (1 = most blocks)
 * @property {number} emptyBlocks - Number of empty (coinbase-only) blocks mined in the time period
 * @property {PoolSlug} slug - URL-friendly pool identifier
 * @property {?number} avgMatchRate - Mean match rate (percent) of the pool's blocks in the period that this server holds an audit
 *   of; null when it holds none. Blocks without one are left out: audits start when the server
 *   first ran with them, so a period reaching further back averages only the audited part.
 * @property {?string} avgFeeDelta - Mean of `(fees - expectedFees) / expectedFees` over the same audited blocks (those expecting
 *   fees), a decimal string as mempool.space writes it; null when there are none.
 * @property {number} auditedBlocks - How many of the pool's blocks in the period this server holds an audit of. Not in
 *   mempool.space's answer, nor are the count and the two sums over them.
 * @property {number} auditedBlocksMissingTxs - How many of the audited blocks left out at least one payment expected in them: `missingTxs` in
 *   a block's audit. It is what one server saw, as the pool may never have received that payment.
 * @property {Sats} auditedFees - What the audited blocks held in fees, in sats. Set against `auditedExpectedFees` it says what
 *   share of the money was missed; `avgFeeDelta` counts a block with few fees as much as one with
 *   many.
 * @property {Sats} auditedExpectedFees - What this server's node expected the audited blocks to hold in fees when each was found, in sats
 * @property {number} poolUniqueId - Zero-based pool ID, matching mempool.space's `unique_id`
 * @property {number} share - Pool's share of total blocks (0.0 - 1.0)
 */
/**
 * @typedef {Object} PoolsSummary
 * @property {PoolStats[]} pools - List of pools sorted by block count descending
 * @property {number} blockCount - Total blocks in the time period
 * @property {number} lastEstimatedHashrate - Estimated network hashrate over the last 24 hours (H/s)
 * @property {number} lastEstimatedHashrate3d - Estimated network hashrate over last 3 days (H/s)
 * @property {number} lastEstimatedHashrate1w - Estimated network hashrate over last 1 week (H/s)
 */
/**
 * Recommended fee rates in sat/vB, to the thousandth (`/api/v1/fees/precise`)
 *
 * @typedef {Object} PreciseRecommendedFees
 * @property {FeeRate} fastestFee - Fee rate for fastest confirmation (next block)
 * @property {FeeRate} halfHourFee - Fee rate for confirmation within ~30 minutes (second projected block)
 * @property {FeeRate} hourFee - Worked out from the middle rates of the next three projected blocks, lower when they aren't full: often enough for
 *   a block within the hour, no promise of it
 * @property {FeeRate} economyFee - Smoothed, fullness-adjusted third-block fee estimate, bounded by `minimumFee` and twice
 *   it; `minimumFee` when no third projected block exists
 * @property {FeeRate} minimumFee - The node's current mempool minimum fee rate, rounded up to 0.001 sat/vB (at least 0.001)
 */
/**
 * A BTC/USD price at a time: the current price (`/api/v1/prices`) or one historical close
 *
 * @typedef {Object} PricePoint
 * @property {Timestamp} time - Unix timestamp: a historical close's, or for the current price when it was derived (the
 *   mempool publication counted in it, else the tip block's time)
 * @property {?Dollars} USD - BTC/USD price
 */
/**
 * A range bound: a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no UTC offset).
 *
 * @typedef {(number|string|string)} RangeIndex
 */
/**
 * A row and its place among those ranked.
 *
 * @typedef {Object} RankedRow
 * @property {number} rank - 1 for the first. Rows of the same value share the rank of the first of them.
 * @property {*} row - Which row: a block's height, a period's first day, or its number.
 * @property {?string} time - A block's time, or an epoch's first block's, UTC, as its miner wrote it; `null` where `row` is a date or a time, or a transaction.
 * @property {number} value
 * @property {?Txid} txid - The transaction behind the row: the row itself where rows are transactions, or, for a block's highest or lowest of
 *   something each transaction has (`tx_fee_max` of `tx_fee`), the block's first with that value, the coinbase only if
 *   no other has it.
 *   `null` for any other row, and for a fee of 0 in a block that has its coinbase alone.
 */
/**
 * Which end of a series' values comes first.
 *
 * @typedef {("highest"|"lowest")} RankingOrder
 */
/**
 * Where a fee rate stands now, behind every payment that pays as much or more.
 *
 * @typedef {Object} RateNow
 * @property {FeeRate} rate - sat/vB
 * @property {number} block - The projected block it would stand in, 0 the next one, counted as `position.block` of
 *   `/api/tx/{txid}/progress`
 * @property {VSize} vsizeAhead - Room taken ahead of it, from the front of the line (vbytes)
 * @property {number} countAhead - Number of transactions ahead of it
 * @property {?LandingMinutes=} minutes - When it should be in a block, counted from now, in the next three blocks (`block` 0 to 2).
 *   Null further back, and when `early` and `late` would be over 6 hours apart: every cheaper
 *   rate's is null then too. Null from the first row on while no time can be told: until this
 *   server has followed the mempool for an hour without a gap of 5 minutes.
 */
/**
 * A dimensionless ratio: a quotient or share, read as a plain number.
 *
 * @typedef {number} Ratio
 */
/**
 * Transaction locktime. Values below 500,000,000 are interpreted as block heights; values at or above are Unix timestamps.
 *
 * @typedef {number} RawLockTime
 */
/**
 * Response body for `GET /api/v1/tx/{txid}/rbf`. Both fields are null
 * when the tx has no known RBF history within the mempool monitor's
 * graveyard retention window.
 *
 * @typedef {Object} RbfResponse
 * @property {?ReplacementNode} replacements
 * @property {?Txid[]} replaces
 */
/**
 * Transaction summary carried inside an RBF replacement node. Shape
 * matches mempool.space's `/api/v1/tx/:txid/rbf` and
 * `/api/v1/replacements` responses.
 *
 * @typedef {Object} RbfTx
 * @property {Txid} txid
 * @property {Sats} fee
 * @property {VSize} vsize
 * @property {Sats} value - Sum of output amounts.
 * @property {FeeRate} rate - Effective fee rate in sat/vB, rounded up to a thousandth: `GET /api/v1/cpfp/{txid}` gives it unrounded
 * @property {Timestamp} time
 * @property {boolean} rbf - BIP-125 signaling: at least one input has sequence < 0xffffffff-1.
 * @property {?boolean=} fullRbf - On a transaction that replaced others: whether one it directly replaced didn't signal
 *   (mempool.space's `tx.fullRbf`). Absent on one that replaced none.
 * @property {?boolean=} mined - `true` when this transaction is confirmed; absent otherwise.
 */
/**
 * Recommended fee rates in whole sat/vB (`/api/v1/fees/recommended`)
 *
 * @typedef {Object} RecommendedFees
 * @property {number} fastestFee - Fee rate for fastest confirmation (next block)
 * @property {number} halfHourFee - Fee rate for confirmation within ~30 minutes (second projected block)
 * @property {number} hourFee - Worked out from the middle rates of the next three projected blocks, lower when they aren't full: often enough for
 *   a block within the hour, no promise of it
 * @property {number} economyFee - Smoothed, fullness-adjusted third-block fee estimate, bounded by `minimumFee` and twice
 *   it; `minimumFee` when no third projected block exists
 * @property {number} minimumFee - The node's current mempool minimum fee rate, rounded up to a whole sat/vB (at least 1)
 */
/**
 * One node in an RBF replacement tree. The node's `tx` replaced each
 * entry in `replaces`, recursively.
 *
 * @typedef {Object} ReplacementNode
 * @property {RbfTx} tx
 * @property {Timestamp} time - First-seen timestamp, duplicated here to match mempool.space's
 *   on-the-wire shape.
 * @property {boolean} fullRbf - Any predecessor in this subtree was non-signaling.
 * @property {?number=} interval - Seconds between this node's `time` and the successor that
 *   replaced it. Omitted on the root of an RBF response.
 * @property {?boolean=} mined - On a tree's root: `true` when a transaction anywhere in the tree is confirmed
 *   (mempool.space's tree `mined`; the confirmed one is marked in its `tx`); absent otherwise.
 * @property {?boolean=} truncated - On a tree's root: `true` when the tree was cut to its bounds (the newest 63 versions, at
 *   most 4,096 transactions; its `fullRbf` flags then describe what it holds); absent
 *   otherwise. mempool.space serves trees whole.
 * @property {ReplacementNode[]} replaces
 */
/**
 * Consecutive transactions kept from the prior block, `[start, count]`: its positions
 * `start..start + count`, in order.
 *
 * @typedef {[number, number]} RetainedRun
 */
/**
 * Block reward statistics over a range of blocks
 *
 * @typedef {Object} RewardStats
 * @property {Height} startBlock - First block in the range
 * @property {Height} endBlock - Last block in the range
 * @property {string} totalReward - Total coinbase rewards (subsidy + fees) in sats
 * @property {string} totalFee - Total transaction fees in sats
 * @property {string} totalTx - Total transactions, coinbase included
 */
/**
 * An amount in satoshis (100,000,000 to a bitcoin).
 *
 * @typedef {number} Sats
 */
/**
 * A mean amount in sats.
 *
 * @typedef {number} SatsFract
 */
/**
 * A signed amount in satoshis.
 *
 * @typedef {number} SatsSigned
 */
/**
 * A signed model score; undefined (null) where the model has no calibration yet.
 *
 * @typedef {number} Score
 */
/**
 * JSON response of `GET /api/series/search/latest`: the series found, best match first, each with its value at one block.
 *
 * @typedef {Object} SearchLatest
 * @property {Height} height - The last block every value counts.
 * @property {string} time - That block's time, UTC, as its miner wrote it.
 * @property {?string=} searchedFor - The words searched for, where one that no series says was read as another: a typing error, or a word cut short.
 *   `null` when they are those asked.
 * @property {LatestValue[]} series
 */
/**
 * A duration in seconds (at most about 136 years).
 *
 * @typedef {number} Seconds
 */
/**
 * A mean duration in seconds.
 *
 * @typedef {number} SecondsFract
 */
/**
 * Who got what a transaction sent, sats burned in an `OP_RETURN` output aside. `others`: some of it went to an address it
 * didn't spend from, which can be its sender's own new one. `itself`: all went back to addresses it spent from. `nobody`:
 * there was nothing but the fee
 *
 * @typedef {("others"|"itself"|"nobody")} SentTo
 */
/**
 * @typedef {Object} SeriesCount
 * @property {number} distinct - Number of series: each current id once, earlier ids (aliases) left out
 * @property {number} total - Total number of series-index combinations across all timeframes
 * @property {number} lazy - Number of lazy (computed on-the-fly) series-index combinations
 * @property {number} stored - Number of series-index combinations with a table of their own on disk; the others are computed when read
 */
/**
 * @typedef {Object} SeriesInfo
 * @property {?string=} description - Human-readable metric definition, when documented
 * @property {Index[]} indexes
 * @property {Index[]} nullable - Indexes whose values can be null: a missing value (e.g. a period before the first block) or an
 *   undefined one (e.g. NaN)
 * @property {string} type - Value type (e.g. "Ratio", "Sats", "Cents")
 * @property {?string=} unit - What the values measure, when documented: the series' own unit, else its value type's
 *   (e.g. "A duration in days.")
 * @property {Accumulation} accumulation - How values combine over time: a `flow` sums over a window, a `level` is read at a point, and a `cumulative` series is already a running total, its flow the difference.
 * @property {SeriesName[]=} aliases - The series' earlier ids, from renames: each answers as this id does (the same series, so the same meaning and unit)
 */
/**
 * A series that couldn't be answered while others were.
 *
 * @typedef {Object} SeriesItemError
 * @property {SeriesName} series - The name asked for.
 * @property {ItemError} error
 */
/**
 * The last time a series was as high and as low as on a day, or as a given figure.
 *
 * @typedef {Object} SeriesLastTime
 * @property {SeriesName} series
 * @property {Date} at - The day looked back from.
 * @property {Height} height - The last block that day's value holds data of.
 * @property {number} value - That day's value, or the figure asked for.
 * @property {DayValue} compares
 * @property {?LikeDay} lastAsHigh - The last day before `at` as high as `value` or higher; `at` itself counts for a figure asked for. `null` is never,
 *   since `since`.
 * @property {?LikeDay} lastAsLow - The last day before `at` as low as `value` or lower, in the same way.
 * @property {Date} since - The first day with a value other than 0: how far back the search goes.
 * @property {number} days - How many days have a value from `since` to `at`, `at` itself among them.
 * @property {number} daysHigher - How many of those days were higher than `value`: with 9, it is the 10th highest.
 * @property {number} daysLower - How many of those days were lower than `value`: with 9, it is the 10th lowest.
 * @property {?UnfinishedRow} unfinished - The day `at` again when it isn't over: its next block can change its value. `null` when only a reorganization can.
 * @property {?DaysBefore} last_90Days - The 90 days before `at`; `null` when fewer than 45 of them have a value.
 * @property {string} text - The answer in words, then what the series measures and, for one made with Bitview's own price, how far off that
 *   can be. It names the last day as high or as low when that is further back than `last_90_days`; else it says how the
 *   value stands among those.
 */
/**
 * Series leaf with JSON Schema for client generation.
 *
 * @typedef {Object} SeriesLeafWithSchema
 * @property {SeriesName} name
 * @property {string} kind - The value type, by its schema's name (e.g., "Sats", "Ratio").
 * @property {Index[]} indexes
 * @property {Index[]} nullable - Indexes whose values can be null: a missing value (e.g. a period before the first block) or an
 *   undefined one (e.g. NaN).
 * @property {?string=} description - Human-readable metric definition, when documented.
 * @property {Accumulation} accumulation - How its values combine over time: summed over a window, read at a point, or differenced
 *   across one.
 * @property {?string=} unit - What its values measure, when that isn't its value type's unit (e.g. dollars that are a
 *   price per bitcoin, not an amount). Without one here, the series' own page can still say more: over how many
 *   blocks, and which figure of them.
 * @property {JsonType} type - What the values are on the wire.
 */
/**
 * Comma-separated list of series names
 *
 * Deserialization permits at most `bulk_series` names, each exact, and `bulk_name_bytes`
 * decoded input string bytes (both in `x-limits` of `/openapi.json`). Array members must all
 * be strings and share the byte budget.
 *
 * @typedef {string} SeriesList
 */
/**
 * A series' id, such as `price_close`; `GET /api/series/search` finds them.
 *
 * @typedef {string} SeriesName
 */
/**
 * JSON response of `GET /api/series/{series}/{index}/ranking`: a series' highest or lowest rows.
 *
 * @typedef {Object} SeriesRanking
 * @property {SeriesName} series
 * @property {Index} index
 * @property {RankingOrder} order
 * @property {string} unit - What a value measures, and how a period's blocks make one.
 * @property {number} ranked - How many rows were ranked: those with a value.
 * @property {RankedRow[]} rows - The first of them, the earlier first where values are the same.
 * @property {?RankedRow} at - The row asked for with `at`; `null` without it.
 * @property {?UnfinishedRow} unfinished - The last row ranked, when its period isn't over: its next block can change its value. `null` when none is.
 * @property {?string} note - How far off exchanges' prices a series made with Bitview's own price can be, and where it has no price yet; `null`
 *   when neither applies.
 */
/**
 * JSON response of `GET /api/series/{series}/{index}/table`: rows that can be read alone.
 *
 * @typedef {Object} SeriesTable
 * @property {string[]} columns - The name of each cell of a row: what names the row (`date`, `time`, `height`, `epoch`, or the index's own name),
 *   its `time` beside a height or an epoch, then each series as it was asked, but for `date`, `timestamp` or the
 *   row's own number, which are there already.
 * @property {*[][]} rows - One row per period, epoch, block or entity, oldest first, its cells in the order of `columns`. `null` is no
 *   value.
 * @property {{ [key: string]: string }} unit - What each column holds, by its name: how long a row is; what the values measure, over which blocks, and how a
 *   period's blocks make one.
 * @property {?UnfinishedRow} unfinished - The last row, when its period isn't over: its values can still change, and a total is not to be compared with a
 *   whole period's. `null` when no row is a period still running.
 * @property {?string=} note - How far off exchanges' prices the columns made with Bitview's own price can be, and where they have no price yet.
 *   Or, with no rows, that the range starts after the latest block. Absent when none applies.
 */
/**
 * The answers the server gave since it started, counted in its memory alone. Between two readings with the same
 * `started_at`, the difference is what it answered meanwhile.
 *
 * @typedef {Object} Served
 * @property {number} answers - Answers to requests of any kind, pages and errors included. Of an assistant's calls through `/mcp`, the requests they
 *   make are counted, not the calls.
 * @property {number} failed - Those of them that failed, with a status of 500 or more
 */
/**
 * The server's version: a release's, `v` and its SemVer (`v0.12.2`; a pre-release,
 * `v0.13.0-beta.1`); built from a commit of the repository (`cargo install --git`, next's), that
 * commit, short (`a1b2c3d`).
 *
 * @typedef {string} ServerVersion
 */
/**
 * BIP-141 signature-operation cost: legacy and P2SH-redeem sigops count four and witness sigops
 * one. Sums over many transactions or blocks use the full 64 bits.
 *
 * @typedef {number} SigOps
 */
/**
 * @typedef {Object} SpendableType
 * @property {TypeFlows} p2pk - Uses pay-to-public-key outputs, with a 33- or 65-byte key.
 * @property {TypeFlows} p2pkh - Uses pay-to-public-key-hash outputs.
 * @property {TypeFlows} p2ms - Uses bare pay-to-multisig outputs.
 * @property {TypeFlows} p2sh - Uses pay-to-script-hash outputs.
 * @property {TypeFlows} p2wpkh - Uses version-0 pay-to-witness-public-key-hash outputs.
 * @property {TypeFlows} p2wsh - Uses version-0 pay-to-witness-script-hash outputs.
 * @property {TypeFlows} p2tr - Uses pay-to-Taproot outputs.
 * @property {TypeFlows} p2a - Uses pay-to-Anchor outputs.
 * @property {TypeFlows} emptyScript - Uses outputs with an empty locking script.
 * @property {TypeFlows} unknownScript - Uses outputs that do not match another recognized locking-script type.
 */
/**
 * A spend of a Taproot output as BlindBit's light clients test for it: the first 8 bytes of
 * `sha256(txid ‖ vout ‖ block hash)`, the txid and the spending block's hash in internal
 * byte order, the vout little-endian.
 *
 * @typedef {string} SpentOutputHash
 */
/**
 * @typedef {Object} SyncStatus
 * @property {Height} indexedHeight - Height of the last indexed block
 * @property {Height} computedHeight - Height of the last computed block (series)
 * @property {Height} tipHeight - Height of the Bitcoin node's chain tip, as the server last saw it
 * @property {Height} blocksBehind - Number of blocks behind the tip
 * @property {?string} nodeSilentSince - Since when the Bitcoin node answers none of the server's calls (ISO 8601): the time of the
 *   first, once it has waited 5 seconds. Null while it answers. Until it does again, `tip_height`
 *   and `blocks_behind` are as it last gave them
 * @property {?string} nodeAloneSince - Since when the Bitcoin node has had no connection to any other node (ISO 8601), so that no
 *   block reaches it from the network: when the server first found it so. Until it has one again,
 *   blocks may exist that `tip_height` doesn't count. Null while it has one, and if it refuses
 *   `getconnectioncount`. A test chain run on a single node is always without one
 * @property {string} lastIndexedAt - Human-readable timestamp of the last indexed block (ISO 8601)
 * @property {Timestamp} lastIndexedAtUnix - Unix timestamp of the last indexed block
 */
/**
 * Lookback window for mining statistics.
 *
 * @typedef {("24h"|"3d"|"1w"|"1m"|"3m"|"6m"|"1y"|"2y"|"3y"|"4y"|"all")} TimePeriod
 */
/**
 * A Unix timestamp, in seconds.
 *
 * @typedef {number} Timestamp
 */
/**
 * Transaction information compatible with mempool.space API format
 *
 * @typedef {Object} Transaction
 * @property {?TxIndex} index - Internal transaction index (Bitview's own, not in mempool.space)
 * @property {Txid} txid
 * @property {TxVersionRaw} version - Transaction version (the protocol's 32 bits read unsigned, as Esplora reports them; may contain non-standard values in coinbase txs)
 * @property {RawLockTime} locktime
 * @property {TxIn[]} vin - Transaction inputs
 * @property {TxOut[]} vout - Transaction outputs
 * @property {number} size - Transaction size in bytes
 * @property {Weight} weight
 * @property {SigOps} sigops - BIP-141 signature-operation cost
 * @property {Sats} fee - Transaction fee in satoshis
 * @property {TxStatus} status
 */
/** @typedef {({ [key: string]: TreeNode }|SeriesLeafWithSchema)} TreeNode */
/**
 * A BIP352 silent payments tweak, `input_hash·A`: the compressed point a wallet multiplies by
 * its scan key for the secret it shares with the transaction.
 *
 * @typedef {string} Tweak
 */
/**
 * @typedef {Object} TxAudit
 * @property {boolean} seen
 * @property {boolean} expected
 * @property {boolean} added
 * @property {boolean} prioritized
 * @property {boolean} conflict
 * @property {boolean} accelerated
 */
/**
 * The block that holds a transaction.
 *
 * @typedef {Object} TxBlock
 * @property {Height} height
 * @property {BlockHash} hash
 * @property {Timestamp} time - Its header's time
 */
/**
 * What a new version of a waiting payment would have to pay, in all (sats, not a rate), spending
 * the same coins and as big as this one, give or take what signing anew changes (2% allowed for it).
 *
 * @typedef {Object} TxBump
 * @property {Sats} least - The least this server's node would take it for in place of this one (sats): more than this
 *   one and every payment that spends from it pay together, since all of them go. Other nodes
 *   can ask for more.
 * @property {?Sats=} nextBlock - What would put it three tenths of a block from the front of the line as the mempool stands
 *   now (sats). That is no promise of the next block: of the payments that stood that far
 *   forward, about 7 in 10 got it, since dearer ones keep coming until it is found. It pays for
 *   parents that wait and pay too little, and is never under `least`. Null when it is that far
 *   forward already.
 */
/**
 * @typedef {Object} TxIn
 * @property {Txid} txid - Transaction ID of the output being spent
 * @property {Vout} vout - Output index being spent (coinbase: 4294967295)
 * @property {?TxOut} prevout - The output being spent
 * @property {Hex} scriptsig - Signature script in hex (empty for native SegWit inputs)
 * @property {string} scriptsigAsm - Signature script in assembly format
 * @property {Hex[]=} witness - Witness data (stack items, present for SegWit inputs; hex-encoded on the wire)
 * @property {boolean} isCoinbase
 * @property {number} sequence
 * @property {string=} innerRedeemscriptAsm - Inner redeemscript in assembly (P2SH inputs)
 * @property {string=} innerWitnessscriptAsm - Inner witnessscript in assembly (P2WSH and P2SH-P2WSH: the witness script; P2TR script path: the leaf script)
 */
/**
 * Index of a transaction input.
 *
 * @typedef {number} TxInIndex
 */
/**
 * Chain-wide transaction index (0 = the genesis coinbase).
 *
 * @typedef {number} TxIndex
 */
/**
 * @typedef {Object} TxOut
 * @property {Hex} scriptpubkey - Script pubkey (locking script), encoded as hexadecimal.
 * @property {string} scriptpubkeyAsm - Script pubkey in assembly format.
 * @property {OutputTypeNormalized} scriptpubkeyType - Script type, in the words of Esplora and mempool.space, by Bitcoin Core's rules: a multisig or public key output with
 *   other data where a key goes is `unknown`. Any script that opens with OP_RETURN is `op_return`.
 * @property {Address=} scriptpubkeyAddress - Bitcoin address, omitted for scripts without an address (P2PK included, as Esplora).
 * @property {Sats} value - Value of the output in satoshis.
 */
/**
 * Index of a transaction output.
 *
 * @typedef {number} TxOutIndex
 */
/**
 * @typedef {Object} TxOutspend
 * @property {boolean} spent
 * @property {?Txid=} txid - Transaction ID of the spending transaction (only present if spent)
 * @property {?Vin=} vin - Input index in the spending transaction (only present if spent)
 * @property {?TxStatus=} status - Status of the spending transaction (only present if spent)
 */
/**
 * Where a payment stands. Every field is always there, null where it says nothing of the state or
 * can't be told.
 *
 * @typedef {Object} TxProgress
 * @property {TxState} state
 * @property {?Timestamp=} firstSeen - When this server's node first saw it waiting: null once that is no longer remembered.
 * @property {?MempoolPosition=} position - Its place in the line, while it waits. Null for the moment between a new block and the
 *   mempool following it, and so are `minutes`, `fee`, `vsize` and `bump`.
 * @property {?LandingMinutes=} minutes - When it should be in a block, counted from now, while it waits in the next three blocks'
 *   worth of the line (`position.block` 0 to 2). Null further back, where a time is wrong too
 *   often, and when `early` and `late` would be over 6 hours apart: it may take hours or days.
 *   Null once ten blocks have passed it over, taking payments as cheap or cheaper since it came
 *   (or since the last one it is mined with did): a time told then was wrong more often than
 *   right. Null too until this server has followed the mempool for an hour without a gap of 5
 *   minutes, and once its node hasn't answered for that long.
 * @property {?Sats=} fee - What it pays now, in all, while it waits (sats, not a rate)
 * @property {?VSize=} vsize - Its size as fee rates count it, while it waits (vbytes): an amount in sats over it is a rate in sat/vB. Larger than its weight / 4 where it holds many signature operations
 * @property {?TxBump=} bump - What a new version of it would have to pay in place of `fee`, while it waits. Only whoever
 *   sent it can make one, not whoever is to receive it. Null when that can't be told: the
 *   server's operator ranks it, or one it waits with, by other than its fee.
 * @property {?TxBlock=} block - The block that holds it, once mined.
 * @property {?TxReplacement=} replacedBy - What took its place, once replaced: the last version, when that one was replaced too.
 */
/**
 * What took a payment's place, and where that one stands.
 *
 * @typedef {Object} TxReplacement
 * @property {Txid} txid
 * @property {TxState} state
 */
/**
 * `waiting`: in the mempool. `mined`: in a block of the chain. `replaced`: another payment spent
 * the same coins, or those of a payment this one spent from, and took its place in the mempool;
 * until that one is in a block, this one can still be mined instead. `dropped`: this server saw it
 * leave the mempool with neither a replacement nor a block; it may still wait on other nodes.
 * `unknown`: not seen here yet, or no longer remembered.
 *
 * @typedef {("waiting"|"mined"|"replaced"|"dropped"|"unknown")} TxState
 */
/**
 * @typedef {Object} TxStatus
 * @property {boolean} confirmed
 * @property {?Height=} blockHeight - Block height (only present if confirmed)
 * @property {?BlockHash=} blockHash - Block hash (only present if confirmed)
 * @property {?Timestamp=} blockTime - Block timestamp (only present if confirmed)
 */
/**
 * Compact indexed transaction-version category. Values 1, 2, and 3 preserve
 * those exact signed 32-bit Bitcoin transaction versions; 255 represents every
 * other version.
 *
 * @typedef {number} TxVersion
 */
/**
 * Raw transaction version: the protocol's 32 bits read unsigned, as Esplora reports them.
 * Unlike TxVersion (u8, indexed), this preserves non-standard values
 * used in coinbase txs for miner signaling/branding.
 *
 * @typedef {number} TxVersionRaw
 */
/**
 * A transaction ID: its hash.
 *
 * @typedef {string} Txid
 */
/**
 * Where the coins of one type went: `spent` is `returned`, `fees` and all of `to` together.
 *
 * @typedef {Object} TypeFlows
 * @property {Bitcoin} spent - All that was spent of the type: its `*_transfer_volume`.
 * @property {Bitcoin} returned - What went back to an address it was spent from, in the same payment. Change to a new address can't be told from a
 *   payment, so it is in `to`.
 * @property {Bitcoin} fees - What was paid to miners as fees.
 * @property {PaidByType} to - The rest, by the type it was paid to, the same one included.
 */
/**
 * An index within its type (0 for the first P2WPKH address).
 *
 * @typedef {number} TypeIndex
 */
/**
 * A place an address's public key could be on show that Bitview doesn't look in.
 *
 * @typedef {(("addresses")|("outputs")|("scripts")|("taproot")|("mempool")|("offchain"))} Unchecked
 */
/**
 * A row whose period isn't over: its values can still change, and a total is not to be compared with a whole period's.
 *
 * @typedef {Object} UnfinishedRow
 * @property {*} row - What names the row.
 * @property {string} until - The time of the last block counted in it, UTC.
 * @property {Height} height - The height of that block.
 */
/**
 * Index of an output with an unrecognized script.
 *
 * @typedef {TypeIndex} UnknownScriptOutputIndex
 */
/**
 * UTXO Realized Price Distribution for a cohort at a specific block.
 *
 * Supply is grouped by the price at the block in which each UTXO was last moved; each bucket
 * holds its supply, realized cap and unrealized P&L. The same block header as `UtxoSet`
 * (`height`, `hash`, `date`), then its own fields and its buckets as an object of columns.
 *
 * @typedef {Object} Urpd
 * @property {Height} height - Exact published block represented by this distribution.
 * @property {BlockHash} hash - Hash of block `height`.
 * @property {Date} date - UTC date of the represented block's monotonic timestamp.
 * @property {UrpdCohort} cohort
 * @property {UrpdWeight} weight
 * @property {UrpdAggregation} aggregation
 * @property {Dollars} close - Price at `height`, in USD. Anchor for `unrealized_pnl`.
 * @property {Bitcoin} supply - Sum of `buckets.supply`, in BTC. Under a `weight`, up to a satoshi less for each rounded
 *   price than both sides together, floored there.
 * @property {UrpdSide} inProfit - The coins created at or below `close`: the same with any `agg`.
 * @property {UrpdSide} inLoss - The coins created above `close`: the same with any `agg`.
 * @property {UrpdBuckets} buckets
 */
/**
 * Aggregation strategy for URPD buckets.
 * Options: raw (no aggregation), lin200/lin500/lin1000 (linear $200/$500/$1000),
 * log10/log50/log100/log200/log500/log1000/log2000 (logarithmic, that many buckets per decade).
 *
 * @typedef {("raw"|"lin200"|"lin500"|"lin1000"|"log10"|"log50"|"log100"|"log200"|"log500"|"log1000"|"log2000")} UrpdAggregation
 */
/**
 * Columnar buckets in ascending price order: entry `i` of each column is bucket `i`.
 *
 * @typedef {Object} UrpdBuckets
 * @property {Dollars[]} price - Each bucket's price, in USD: its lower bound when aggregated, and for `raw` the price its
 *   coins' creation prices round to (four significant digits of the price in cents).
 * @property {Bitcoin[]} supply - Supply held with a last-move price inside each bucket, in BTC. With a `wakefulness` or
 *   `mobility` weight, the weighted supply, floored to whole satoshis at each grid price.
 * @property {Dollars[]} realizedCap - Realized cap contribution in USD: `price * supply` summed over the coins in each bucket,
 *   each coin's creation price taken on the price grid (the `raw` bucket price, within 0.05%
 *   of the exact price), rounded to the cent: a bucket worth under half a cent shows 0. The
 *   buckets therefore need not sum to the cohort's realized cap series.
 * @property {Dollars[]} unrealizedPnl - Unrealized P&L in USD at the represented block: `close * supply` minus each bucket's grid
 *   capital, rounded to the cent once. Can be negative.
 */
/**
 * A URPD cohort, by its series' prefix: an age aggregate (`all`, `sth`, `lth`, `age_under_4m`, ...) or an age band (`age_under_1h`, `age_1h_to_1d`, ...).
 *
 * @typedef {("all"|"sth"|"lth"|"age_under_4m"|"age_under_6m"|"age_over_4m"|"age_over_6m"|"age_under_1h"|"age_1h_to_1d"|"age_1d_to_1w"|"age_1w_to_1m"|"age_1m_to_2m"|"age_2m_to_3m"|"age_3m_to_4m"|"age_4m_to_5m"|"age_5m_to_6m"|"age_6m_to_9m"|"age_9m_to_1y"|"age_1y_to_18m"|"age_18m_to_2y"|"age_2y_to_3y"|"age_3y_to_4y"|"age_4y_to_5y"|"age_5y_to_6y"|"age_6y_to_7y"|"age_7y_to_8y"|"age_8y_to_10y"|"age_10y_to_12y"|"age_12y_to_15y"|"age_over_15y")} UrpdCohort
 */
/**
 * The coins of a URPD on one side of `close`, in profit or in loss. Each coin counts at its exact
 * creation price, as in the series: the buckets' prices are rounded, so a split made from them
 * puts coins created near `close` on the wrong side.
 *
 * @typedef {Object} UrpdSide
 * @property {Bitcoin} supply - Their supply, in BTC, the weighted one under a `weight`.
 * @property {Dollars} realizedCap - Their realized cap in USD: what they were worth when each last moved.
 * @property {Dollars} unrealizedPnl - Their unrealized P&L in USD at `close`: zero or more in profit, zero or less in loss.
 */
/**
 * The weight applied to a URPD's age bands: `none` (every satoshi counts once), or an estimate of how
 * much each band takes part in the economy at the time: `wakefulness` (Cointime's, the share of the
 * band's coin days already consumed; the distribution behind the `*_awake_*` series) or `mobility`
 * (Coinflow's, estimated from how often coins of the band's age have been spent; behind `*_mobile_*`).
 *
 * @typedef {("none"|"wakefulness"|"mobility")} UrpdWeight
 */
/**
 * When blocks have usually been cheaper to get into, by hour of the day and by day, in UTC. Each
 * rate is the median, over the blocks found then, of a block's low estimate
 * (`tx_effective_fee_rate_low_estimate`): about the least it took, in sat/vB, which ranks the
 * hours but isn't a rate to pay. Null where no block had a payment.
 *
 * @typedef {Object} UsualFees
 * @property {Date} firstDay - First day counted
 * @property {Date} lastDay - Last day counted: the day before the tip's
 * @property {(?FeeRate)[]} hours - By hour of the day: entry 0 is 00:00 to 00:59 UTC, entry 23 is 23:00 to 23:59
 * @property {?FeeRate=} sunday - Sunday
 * @property {?FeeRate=} otherDays - Monday to Saturday
 */
/**
 * Unspent transaction output
 *
 * @typedef {Object} Utxo
 * @property {Txid} txid
 * @property {Vout} vout
 * @property {TxStatus} status
 * @property {Sats} value - Output value in satoshis
 */
/**
 * Columnar counts and supplies by creation height.
 *
 * @typedef {Object} UtxoChanges
 * @property {Height[]} height - Creation height of each row.
 * @property {number[]} count - Number of outputs in each row.
 * @property {Bitcoin[]} supply - BTC held by the outputs in each row.
 */
/**
 * Columnar unspent amounts by creation height, or by creation period.
 *
 * @typedef {Object} UtxoOrigins
 * @property {?Date[]=} date - First day of each creation period, UTC, as the series at that index are dated. Read at an `index` of a day or
 *   longer alone: an epoch is its place in the lists, from 0, and so is a block; a shorter period starts its place
 *   times its length after 2009-01-01T00:00:00Z.
 * @property {number[]} count - Number of unspent outputs per creation height or period.
 * @property {Bitcoin[]} supply - BTC held by the unspent outputs per creation height or period.
 */
/**
 * The UTXO set after a block, grouped by the height of the block that created each output, or by
 * that block's period when read at an `index`.
 *
 * The set excludes `OP_RETURN` outputs and the genesis coinbase, which are unspendable, and the
 * coinbases of blocks 91812 and 91722 once duplicates at 91842 and 91880 overwrite them; it
 * includes zero-value outputs. The set after block `first - 1` plus a diff's `created` minus its
 * `spent` gives the set after block `last`; rounding each supply to 8 decimals keeps it exact.
 *
 * @typedef {Object} UtxoSet
 * @property {Height} height
 * @property {BlockHash} hash
 * @property {Date} date - UTC date of the represented block's monotonic timestamp (the running maximum of block
 *   times).
 * @property {number} count - Number of unspent outputs.
 * @property {Bitcoin} supply - BTC held by the unspent outputs.
 * @property {UtxoOrigins} origins - Unspent outputs by creation height: entry `i` is what remains of block `i`'s outputs. Read
 *   at an `index`, by creation period: entry `i` is what remains of period `i`'s.
 */
/**
 * What blocks `first` through `last` changed in the UTXO set.
 *
 * @typedef {Object} UtxoSetDiff
 * @property {Height} first - First block of the diff; it applies to the set after block `first - 1` (the empty set for
 *   block 0).
 * @property {Height} last - Last block of the diff, described by `hash` and `date`.
 * @property {BlockHash} hash - Hash of block `last`.
 * @property {Date} date - UTC date of block `last`'s monotonic timestamp.
 * @property {UtxoChanges} created - Outputs created, one row per block, including those spent again within the range (which
 *   `spent` lists too).
 * @property {UtxoChanges} spent - Outputs removed, one row per creation height in ascending order: spent outputs, plus the
 *   coinbase outputs of blocks 91812 and 91722, which duplicates at 91842 and 91880 overwrote.
 */
/**
 * Where the coins spent in blocks `first` through `last` went: which types of output they were spent from and which they were paid to, the same type included, in BTC.
 *
 * A payment of several types of input doesn't say which of them paid which output: what each type gives is shared among
 * all that the payment pays, in proportion.
 *
 * @typedef {Object} UtxoSetFlows
 * @property {Height} first
 * @property {Height} last - Last block, described by `hash` and `date`.
 * @property {BlockHash} hash
 * @property {Date} date - UTC date of block `last`'s monotonic timestamp.
 * @property {SpendableType} from - By the type spent.
 * @property {PaidByType} coinbase - What miners were paid, new coins and fees, by the type they took it in.
 */
/**
 * Virtual size in vbytes (weight / 4, rounded up). Max block vsize is ~1,000,000 vB.
 *
 * @typedef {number} VSize
 */
/**
 * Schema or computation version of a stored vector: when it changes, the data is reset and
 * recomputed.
 *
 * @typedef {number} Version
 */
/**
 * What a block sets in its version to signal for a deployment.
 *
 * @typedef {(Object|Object)} VersionSignal
 */
/**
 * Input index in the spending transaction
 *
 * @typedef {number} Vin
 */
/**
 * Index of the output being spent in the previous transaction (coinbase inputs: 4294967295)
 *
 * @typedef {number} Vout
 */
/**
 * Index of a week.
 *
 * @typedef {number} Week1
 */
/**
 * Weight in weight units (WU): non-witness bytes count four and witness bytes one. A block holds
 * at most 4,000,000 WU; sums over many blocks use the full 64 bits.
 *
 * @typedef {number} Weight
 */
/**
 * A mean weight in weight units.
 *
 * @typedef {number} WeightFract
 */
/**
 * Proof of work, in the hashes expected to find it.
 *
 * @typedef {number} Work
 */
/**
 * Index of a year.
 *
 * @typedef {number} Year1
 */
/**
 * Index of a decade.
 *
 * @typedef {number} Year10
 */

/** @typedef {'minute10'|'minute30'|'hour1'|'hour4'|'hour12'|'day1'|'day3'|'week1'|'month1'|'month3'|'month6'|'year1'|'year10'} DateIndex */

/**
 * @typedef {Object} BitviewClientOptions
 * @property {string} baseUrl
 * @property {number} [timeout] - Each try's time limit in milliseconds, the download included: a GET that runs out is tried again (see `get`), so a whole call can take longer. Default: 30000
 * @property {string|boolean} [browserCache] - Enable browser Cache API with default name (true), custom name (string), or disable (false). No effect in Node.js. Default: true
 * @property {number|boolean} [memCache] - LRU capacity of the in-memory parsed-response cache, which lets 304 responses skip the JSON parse: true/undefined → 1000, false/0 → disabled. Callers of a URL with the same body reader and JSON key-preservation schema share the value it holds, frozen deeply (bytes, a Uint8Array, can't be frozen: don't change them): copy it before changing it, or disable the cache to own every value
 */

/**
 * A JSON value as the memory cache shares it, frozen deeply (`_deepFreeze`): readonly all the way
 * down, `any` and `unknown` left as they are. Plain data only (a series, with its methods, types its
 * own data so).
 * @template T
 * @typedef {unknown extends T ? T : FrozenObject<T>} Frozen
 */

/**
 * `Frozen`'s readonly mapping of a known type (a primitive maps to itself).
 * @template T
 * @typedef {{ readonly [K in keyof T]: Frozen<T[K]> }} FrozenObject
 */

/**
 * @template T
 * @typedef {Object} SeriesDataBase
 * @property {number} version
 * @property {Index} index
 * @property {string} type - Value type (e.g. "Ratio", "Sats", "Cents")
 * @property {number} start - Start index (inclusive)
 * @property {number} end - End index (exclusive)
 * @property {readonly Frozen<T>[]} data - The series data (`null` where a value is missing or undefined), frozen when the memory cache shares it
 * @property {ItemError} [error] - Of a series a bulk answer couldn't give, why: reading any other property here but `series` throws it
 * @property {boolean} isDateBased
 * @property {() => number[]} indexes
 * @property {() => number[]} keys - Alias for indexes
 * @property {() => Array<[number, Frozen<T>]>} entries - Get [index, value] pairs
 * @property {() => Map<number, Frozen<T>>} toMap - Convert to Map<index, value>
 */

/** @template T @typedef {SeriesDataBase<T> & Iterable<[number, Frozen<T>]>} SeriesData */

/**
 * @template T
 * @typedef {Object} DateSeriesDataExtras
 * @property {() => globalThis.Date[]} dates - Get dates for each data point
 * @property {() => Array<[globalThis.Date, Frozen<T>]>} dateEntries
 * @property {() => Map<globalThis.Date, Frozen<T>>} toDateMap
 */

/** @template T @typedef {SeriesData<T> & DateSeriesDataExtras<T>} DateSeriesData */
/** @typedef {SeriesData<any>} AnySeriesData */

/** @template T @typedef {PromiseLike<SeriesData<T>>['then']} Thenable */
/** @template T @typedef {PromiseLike<DateSeriesData<T>>['then']} DateThenable */

/**
 * @template T
 * @typedef {Object} SeriesEndpoint
 * @property {(index: number) => RangeBuilder<T>} get
 * @property {(start?: number | globalThis.Date, end?: number | globalThis.Date) => RangeBuilder<T>} slice - Rows from start up to, not including, end: positions or, on `height` and the epochs, dates
 * @property {(n: number) => RangeBuilder<T>} first
 * @property {(n: number) => RangeBuilder<T>} last
 * @property {(n: number) => SkippedBuilder<T>} skip - Skip first n items, chain with take()
 * @property {(arg?: SeriesFetchArg<T>, options?: ClientFetchOptions<SeriesData<T>>) => Promise<SeriesData<T>>} fetch - Fetch all data
 * @property {(options?: ClientFetchOptions<string>) => Promise<string>} fetchCsv - Fetch all data as CSV
 * @property {() => Promise<number>} len - Get total number of data points
 * @property {() => Promise<Version>} version
 * @property {Thenable<T>} then - Thenable (await endpoint)
 * @property {string} path
 */

/**
 * @template T
 * @typedef {Object} DateSeriesEndpoint
 * @property {(index: number | globalThis.Date) => DateRangeBuilder<T>} get
 * @property {(start?: number | globalThis.Date, end?: number | globalThis.Date) => DateRangeBuilder<T>} slice - Rows from start up to, not including, end: positions or dates
 * @property {(n: number) => DateRangeBuilder<T>} first
 * @property {(n: number) => DateRangeBuilder<T>} last
 * @property {(n: number) => DateSkippedBuilder<T>} skip - Skip first n items, chain with take()
 * @property {(arg?: DateSeriesFetchArg<T>, options?: ClientFetchOptions<DateSeriesData<T>>) => Promise<DateSeriesData<T>>} fetch - Fetch all data
 * @property {(options?: ClientFetchOptions<string>) => Promise<string>} fetchCsv - Fetch all data as CSV
 * @property {() => Promise<number>} len - Get total number of data points
 * @property {() => Promise<Version>} version
 * @property {DateThenable<T>} then - Thenable (await endpoint)
 * @property {string} path
 */

/** @typedef {SeriesEndpoint<any>} AnySeriesEndpoint */

/**
 * @template T
 * @typedef {Object} ClientFetchOptions
 * @property {AbortSignal} [signal] - Abort this request
 * @property {boolean} [cache] - Use HTTP/browser/client caches. Set false for a no-store network fetch.
 * @property {boolean} [memCache] - Use the parsed in-memory response cache, whose values are shared and frozen deeply (bytes can't be frozen: don't change them). Set false for large one-shot reads, or a value of your own to change.
 * @property {(value: T) => void} [onValue] - Receive stale/fresh values as they arrive
 */

/** @template T @typedef {ClientFetchOptions<SeriesData<T>> | ((value: SeriesData<T>) => void)} SeriesFetchArg */
/** @template T @typedef {ClientFetchOptions<DateSeriesData<T>> | ((value: DateSeriesData<T>) => void)} DateSeriesFetchArg */

/** @template T @typedef {Object} SkippedBuilder
 * @property {(n: number) => RangeBuilder<T>} take - Take n items after skipped position
 * @property {(arg?: SeriesFetchArg<T>, options?: ClientFetchOptions<SeriesData<T>>) => Promise<SeriesData<T>>} fetch - Fetch from skipped position to end
 * @property {(options?: ClientFetchOptions<string>) => Promise<string>} fetchCsv
 * @property {Thenable<T>} then
 */

/** @template T @typedef {Object} DateSkippedBuilder
 * @property {(n: number) => DateRangeBuilder<T>} take - Take n items after skipped position
 * @property {(arg?: DateSeriesFetchArg<T>, options?: ClientFetchOptions<DateSeriesData<T>>) => Promise<DateSeriesData<T>>} fetch - Fetch from skipped position to end
 * @property {(options?: ClientFetchOptions<string>) => Promise<string>} fetchCsv
 * @property {DateThenable<T>} then
 */

/** @template T @typedef {Object} RangeBuilder
 * @property {(arg?: SeriesFetchArg<T>, options?: ClientFetchOptions<SeriesData<T>>) => Promise<SeriesData<T>>} fetch - Fetch the selection (one item or a range)
 * @property {(options?: ClientFetchOptions<string>) => Promise<string>} fetchCsv
 * @property {Thenable<T>} then
 */

/** @template T @typedef {Object} DateRangeBuilder
 * @property {(arg?: DateSeriesFetchArg<T>, options?: ClientFetchOptions<DateSeriesData<T>>) => Promise<DateSeriesData<T>>} fetch - Fetch the selection (one item or a range)
 * @property {(options?: ClientFetchOptions<string>) => Promise<string>} fetchCsv
 * @property {DateThenable<T>} then
 */

/**
 * @template T
 * @typedef {Object} SeriesPattern
 * @property {string} name
 * @property {Readonly<Partial<Record<Index, SeriesEndpoint<T>>>>} by - Index endpoints as lazy getters
 * @property {() => readonly Index[]} indexes
 * @property {(index: Index) => SeriesEndpoint<T>|undefined} get
 */

/** @typedef {SeriesPattern<any>} AnySeriesPattern */

/** @template T @typedef {{ etag: string | null, value: T }} _MemEntry */

import { BitviewClientBase, BitviewError, _endpoint, _lazy, _validateAddressPayloadForType, _wrapSeriesData, addressPayloadHashPrefix, dateToIndex, indexToDate } from './core.js';

/**
 * An item of a bulk answer. One the server couldn't give holds its `error`, and throws it when its data is read in any way.
 * @param {any} raw
 * @returns {AnySeriesData}
 */
function _wrapSeriesItem(raw) {
  const { error } = raw;
  if (!error) return _wrapSeriesData(raw);
  const get = () => {
    throw new BitviewError(error.message, undefined, error.code);
  };
  const item = { ...raw };
  for (const key of Reflect.ownKeys(_wrapSeriesData(/** @type {any} */ ({ version: 0, index: '', type: '', start: 0, end: 0, data: [] })))) Object.defineProperty(item, key, { get });
  return item;
}

const _i1 = /** @type {const} */ (["minute10", "minute30", "hour1", "hour4", "hour12", "day1", "day3", "week1", "month1", "month3", "month6", "year1", "year10", "halving_epoch", "difficulty_epoch", "height"]);
const _i2 = /** @type {const} */ (["minute10", "minute30", "hour1", "hour4", "hour12", "day1", "day3", "week1", "month1", "month3", "month6", "year1", "year10", "halving_epoch", "difficulty_epoch", "height"]);
const _i3 = /** @type {const} */ (["minute10", "minute30", "hour1", "hour4", "hour12", "day1", "day3", "week1", "month1", "month3", "month6", "year1", "year10", "halving_epoch", "difficulty_epoch", "height"]);
const _i4 = /** @type {const} */ (["minute10", "minute30", "hour1", "hour4", "hour12", "day1", "day3", "week1", "month1", "month3", "month6", "year1", "year10", "halving_epoch", "difficulty_epoch"]);
const _i5 = /** @type {const} */ (["minute10", "minute30", "hour1", "hour4", "hour12", "day1", "day3", "week1", "month1", "month3", "month6", "year1", "year10", "halving_epoch", "difficulty_epoch"]);
const _i6 = /** @type {const} */ (["minute10", "minute30", "hour1", "hour4", "hour12", "day1", "day3", "week1", "month1", "month3", "month6", "year1", "year10", "halving_epoch", "difficulty_epoch"]);
const _i7 = /** @type {const} */ (["minute10", "minute30", "hour1", "hour4", "hour12", "day1", "day3", "week1", "month1", "month3", "month6", "year1", "year10", "halving_epoch", "difficulty_epoch"]);
const _i8 = /** @type {const} */ (["day1", "week1", "month1", "year1", "height"]);
const _i9 = /** @type {const} */ (["day1", "height"]);
const _i10 = /** @type {const} */ (["minute10"]);
const _i11 = /** @type {const} */ (["minute30"]);
const _i12 = /** @type {const} */ (["hour1"]);
const _i13 = /** @type {const} */ (["hour4"]);
const _i14 = /** @type {const} */ (["hour12"]);
const _i15 = /** @type {const} */ (["day1"]);
const _i16 = /** @type {const} */ (["day3"]);
const _i17 = /** @type {const} */ (["week1"]);
const _i18 = /** @type {const} */ (["month1"]);
const _i19 = /** @type {const} */ (["month3"]);
const _i20 = /** @type {const} */ (["month6"]);
const _i21 = /** @type {const} */ (["year1"]);
const _i22 = /** @type {const} */ (["year10"]);
const _i23 = /** @type {const} */ (["halving_epoch"]);
const _i24 = /** @type {const} */ (["difficulty_epoch"]);
const _i25 = /** @type {const} */ (["height"]);
const _i26 = /** @type {const} */ (["height"]);
const _i27 = /** @type {const} */ (["tx_index"]);
const _i28 = /** @type {const} */ (["txin_index"]);
const _i29 = /** @type {const} */ (["txin_index"]);
const _i30 = /** @type {const} */ (["txout_index"]);
const _i31 = /** @type {const} */ (["txout_index"]);
const _i32 = /** @type {const} */ (["empty_script_output_index"]);
const _i33 = /** @type {const} */ (["op_return_output_index"]);
const _i34 = /** @type {const} */ (["p2a_address_index"]);
const _i35 = /** @type {const} */ (["p2ms_output_index"]);
const _i36 = /** @type {const} */ (["p2pk33_address_index"]);
const _i37 = /** @type {const} */ (["p2pk65_address_index"]);
const _i38 = /** @type {const} */ (["p2pkh_address_index"]);
const _i39 = /** @type {const} */ (["p2sh_address_index"]);
const _i40 = /** @type {const} */ (["p2tr_address_index"]);
const _i41 = /** @type {const} */ (["p2wpkh_address_index"]);
const _i42 = /** @type {const} */ (["p2wsh_address_index"]);
const _i43 = /** @type {const} */ (["unknown_script_output_index"]);

/**
 * @template T
 * @param {BitviewClient} client
 * @param {string} name
 * @param {readonly Index[]} indexes
 */
function _seriesPattern(client, name, indexes) {
  return {
    name,
    /** Each index's endpoint: made when first read, as the tree's nodes are (its thousands of series are walked, few read). */
    get by() {
      const by = {};
      for (const idx of indexes) {
        Object.defineProperty(by, idx, {
          get() { return _endpoint(client, name, idx); },
          enumerable: true,
          configurable: true
        });
      }
      return _lazy(this, 'by', () => by);
    },
    /** @returns {readonly Index[]} */
    indexes() { return indexes; },
    /** @param {Index} index @returns {SeriesEndpoint<T>|undefined} */
    get(index) { return indexes.includes(index) ? _endpoint(client, name, index) : undefined; }
  };
}

/** @template T @typedef {{ name: string, by: { readonly minute10: DateSeriesEndpoint<T | null>, readonly minute30: DateSeriesEndpoint<T | null>, readonly hour1: DateSeriesEndpoint<T | null>, readonly hour4: DateSeriesEndpoint<T | null>, readonly hour12: DateSeriesEndpoint<T | null>, readonly day1: DateSeriesEndpoint<T | null>, readonly day3: DateSeriesEndpoint<T | null>, readonly week1: DateSeriesEndpoint<T | null>, readonly month1: DateSeriesEndpoint<T | null>, readonly month3: DateSeriesEndpoint<T | null>, readonly month6: DateSeriesEndpoint<T | null>, readonly year1: DateSeriesEndpoint<T | null>, readonly year10: DateSeriesEndpoint<T | null>, readonly halving_epoch: SeriesEndpoint<T>, readonly difficulty_epoch: SeriesEndpoint<T>, readonly height: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T | null>|undefined }} SeriesPattern1 */
/** @template T @typedef {{ name: string, by: { readonly minute10: DateSeriesEndpoint<T | null>, readonly minute30: DateSeriesEndpoint<T | null>, readonly hour1: DateSeriesEndpoint<T | null>, readonly hour4: DateSeriesEndpoint<T | null>, readonly hour12: DateSeriesEndpoint<T | null>, readonly day1: DateSeriesEndpoint<T | null>, readonly day3: DateSeriesEndpoint<T | null>, readonly week1: DateSeriesEndpoint<T | null>, readonly month1: DateSeriesEndpoint<T | null>, readonly month3: DateSeriesEndpoint<T | null>, readonly month6: DateSeriesEndpoint<T | null>, readonly year1: DateSeriesEndpoint<T | null>, readonly year10: DateSeriesEndpoint<T | null>, readonly halving_epoch: SeriesEndpoint<T | null>, readonly difficulty_epoch: SeriesEndpoint<T | null>, readonly height: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T | null>|undefined }} SeriesPattern2 */
/** @template T @typedef {{ name: string, by: { readonly minute10: DateSeriesEndpoint<T | null>, readonly minute30: DateSeriesEndpoint<T | null>, readonly hour1: DateSeriesEndpoint<T | null>, readonly hour4: DateSeriesEndpoint<T | null>, readonly hour12: DateSeriesEndpoint<T | null>, readonly day1: DateSeriesEndpoint<T | null>, readonly day3: DateSeriesEndpoint<T | null>, readonly week1: DateSeriesEndpoint<T | null>, readonly month1: DateSeriesEndpoint<T | null>, readonly month3: DateSeriesEndpoint<T | null>, readonly month6: DateSeriesEndpoint<T | null>, readonly year1: DateSeriesEndpoint<T | null>, readonly year10: DateSeriesEndpoint<T | null>, readonly halving_epoch: SeriesEndpoint<T | null>, readonly difficulty_epoch: SeriesEndpoint<T | null>, readonly height: SeriesEndpoint<T | null> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T | null>|undefined }} SeriesPattern3 */
/** @template T @typedef {{ name: string, by: { readonly minute10: DateSeriesEndpoint<T>, readonly minute30: DateSeriesEndpoint<T>, readonly hour1: DateSeriesEndpoint<T>, readonly hour4: DateSeriesEndpoint<T>, readonly hour12: DateSeriesEndpoint<T>, readonly day1: DateSeriesEndpoint<T>, readonly day3: DateSeriesEndpoint<T>, readonly week1: DateSeriesEndpoint<T>, readonly month1: DateSeriesEndpoint<T>, readonly month3: DateSeriesEndpoint<T>, readonly month6: DateSeriesEndpoint<T>, readonly year1: DateSeriesEndpoint<T>, readonly year10: DateSeriesEndpoint<T>, readonly halving_epoch: SeriesEndpoint<T>, readonly difficulty_epoch: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern4 */
/** @template T @typedef {{ name: string, by: { readonly minute10: DateSeriesEndpoint<T | null>, readonly minute30: DateSeriesEndpoint<T | null>, readonly hour1: DateSeriesEndpoint<T | null>, readonly hour4: DateSeriesEndpoint<T | null>, readonly hour12: DateSeriesEndpoint<T | null>, readonly day1: DateSeriesEndpoint<T | null>, readonly day3: DateSeriesEndpoint<T | null>, readonly week1: DateSeriesEndpoint<T | null>, readonly month1: DateSeriesEndpoint<T | null>, readonly month3: DateSeriesEndpoint<T | null>, readonly month6: DateSeriesEndpoint<T | null>, readonly year1: DateSeriesEndpoint<T | null>, readonly year10: DateSeriesEndpoint<T | null>, readonly halving_epoch: SeriesEndpoint<T>, readonly difficulty_epoch: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T | null>|undefined }} SeriesPattern5 */
/** @template T @typedef {{ name: string, by: { readonly minute10: DateSeriesEndpoint<T | null>, readonly minute30: DateSeriesEndpoint<T | null>, readonly hour1: DateSeriesEndpoint<T | null>, readonly hour4: DateSeriesEndpoint<T | null>, readonly hour12: DateSeriesEndpoint<T | null>, readonly day1: DateSeriesEndpoint<T | null>, readonly day3: DateSeriesEndpoint<T | null>, readonly week1: DateSeriesEndpoint<T | null>, readonly month1: DateSeriesEndpoint<T | null>, readonly month3: DateSeriesEndpoint<T | null>, readonly month6: DateSeriesEndpoint<T | null>, readonly year1: DateSeriesEndpoint<T | null>, readonly year10: DateSeriesEndpoint<T | null>, readonly halving_epoch: SeriesEndpoint<T>, readonly difficulty_epoch: SeriesEndpoint<T | null> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T | null>|undefined }} SeriesPattern6 */
/** @template T @typedef {{ name: string, by: { readonly minute10: DateSeriesEndpoint<T | null>, readonly minute30: DateSeriesEndpoint<T | null>, readonly hour1: DateSeriesEndpoint<T | null>, readonly hour4: DateSeriesEndpoint<T | null>, readonly hour12: DateSeriesEndpoint<T | null>, readonly day1: DateSeriesEndpoint<T | null>, readonly day3: DateSeriesEndpoint<T | null>, readonly week1: DateSeriesEndpoint<T | null>, readonly month1: DateSeriesEndpoint<T | null>, readonly month3: DateSeriesEndpoint<T | null>, readonly month6: DateSeriesEndpoint<T | null>, readonly year1: DateSeriesEndpoint<T | null>, readonly year10: DateSeriesEndpoint<T | null>, readonly halving_epoch: SeriesEndpoint<T | null>, readonly difficulty_epoch: SeriesEndpoint<T | null> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T | null>|undefined }} SeriesPattern7 */
/** @template T @typedef {{ name: string, by: { readonly day1: DateSeriesEndpoint<T>, readonly week1: DateSeriesEndpoint<T>, readonly month1: DateSeriesEndpoint<T>, readonly year1: DateSeriesEndpoint<T>, readonly height: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern8 */
/** @template T @typedef {{ name: string, by: { readonly day1: DateSeriesEndpoint<T>, readonly height: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern9 */
/** @template T @typedef {{ name: string, by: { readonly minute10: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern10 */
/** @template T @typedef {{ name: string, by: { readonly minute30: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern11 */
/** @template T @typedef {{ name: string, by: { readonly hour1: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern12 */
/** @template T @typedef {{ name: string, by: { readonly hour4: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern13 */
/** @template T @typedef {{ name: string, by: { readonly hour12: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern14 */
/** @template T @typedef {{ name: string, by: { readonly day1: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern15 */
/** @template T @typedef {{ name: string, by: { readonly day3: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern16 */
/** @template T @typedef {{ name: string, by: { readonly week1: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern17 */
/** @template T @typedef {{ name: string, by: { readonly month1: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern18 */
/** @template T @typedef {{ name: string, by: { readonly month3: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern19 */
/** @template T @typedef {{ name: string, by: { readonly month6: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern20 */
/** @template T @typedef {{ name: string, by: { readonly year1: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern21 */
/** @template T @typedef {{ name: string, by: { readonly year10: DateSeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern22 */
/** @template T @typedef {{ name: string, by: { readonly halving_epoch: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern23 */
/** @template T @typedef {{ name: string, by: { readonly difficulty_epoch: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern24 */
/** @template T @typedef {{ name: string, by: { readonly height: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern25 */
/** @template T @typedef {{ name: string, by: { readonly height: SeriesEndpoint<T | null> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T | null>|undefined }} SeriesPattern26 */
/** @template T @typedef {{ name: string, by: { readonly tx_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern27 */
/** @template T @typedef {{ name: string, by: { readonly txin_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern28 */
/** @template T @typedef {{ name: string, by: { readonly txin_index: SeriesEndpoint<T | null> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T | null>|undefined }} SeriesPattern29 */
/** @template T @typedef {{ name: string, by: { readonly txout_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern30 */
/** @template T @typedef {{ name: string, by: { readonly txout_index: SeriesEndpoint<T | null> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T | null>|undefined }} SeriesPattern31 */
/** @template T @typedef {{ name: string, by: { readonly empty_script_output_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern32 */
/** @template T @typedef {{ name: string, by: { readonly op_return_output_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern33 */
/** @template T @typedef {{ name: string, by: { readonly p2a_address_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern34 */
/** @template T @typedef {{ name: string, by: { readonly p2ms_output_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern35 */
/** @template T @typedef {{ name: string, by: { readonly p2pk33_address_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern36 */
/** @template T @typedef {{ name: string, by: { readonly p2pk65_address_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern37 */
/** @template T @typedef {{ name: string, by: { readonly p2pkh_address_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern38 */
/** @template T @typedef {{ name: string, by: { readonly p2sh_address_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern39 */
/** @template T @typedef {{ name: string, by: { readonly p2tr_address_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern40 */
/** @template T @typedef {{ name: string, by: { readonly p2wpkh_address_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern41 */
/** @template T @typedef {{ name: string, by: { readonly p2wsh_address_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern42 */
/** @template T @typedef {{ name: string, by: { readonly unknown_script_output_index: SeriesEndpoint<T> }, indexes: () => readonly Index[], get: (index: Index) => SeriesEndpoint<T>|undefined }} SeriesPattern43 */

/**
 * Builds a series-tree node, or a leaf, from its base or series name.
 * @typedef {(c: BitviewClient, b: string, ...f: _Make[]) => any} _Make
 */

/**
 * A series-tree node over base `b`. Each child is `[make, template]`: its series name (a leaf, made
 * from its index list) or base (a node, made by its builder) is the template with `*` replaced by
 * `b`, dropping the joining `_` when `b` is empty. Children materialize on first access. One marked
 * `true`, kept at its released place, answers by name and is never listed, as on the server.
 * @param {BitviewClient} c
 * @param {string} b
 * @param {Record<string, [_Make | readonly Index[], string, boolean?]>} children
 * @returns {any}
 */
function _n(c, b, children) {
  const node = {};
  // (By index, nothing destructured: no iterator stepped for each child, thousands of nodes on an engine without a JIT.)
  const keys = Object.keys(children);
  for (let i = 0; i < keys.length; i++) {
    const key = keys[i], child = children[key], make = child[0], template = child[1], enumerable = !child[2];
    Object.defineProperty(node, key, {
      get() {
        const name = template.replace(b ? '*' : /^\*_|_?\*/, b);
        return _lazy(this, key, () => typeof make === 'function' ? make(c, name) : _seriesPattern(c, name, make), enumerable);
      },
      enumerable,
      configurable: true,
    });
  }
  return node;
}

/**
 * The builder of a node whose children are fixed.
 * @param {Record<string, [_Make | readonly Index[], string, boolean?]>} children
 * @returns {_Make}
 */
const _s = (children) => (c, b) => _n(c, b, children);

/**
 * @typedef {{
 *   index: SeriesPattern15<?Float>,
 *   shortTermCloudPosition: SeriesPattern15<?Float>,
 *   longTermCloudPosition: SeriesPattern15<?Float>,
 *   mood: SeriesPattern15<?Mood>,
 *   extreme: SeriesPattern15<?Flag>,
 *   moodDays: SeriesPattern15<?Days>,
 * }} Awake
 */
const _Awake = _s({
  index: [_i15, '*_index'],
  shortTermCloudPosition: [_i15, '*_short_term_cloud_position'],
  longTermCloudPosition: [_i15, '*_long_term_cloud_position'],
  mood: [_i15, '*_mood'],
  extreme: [_i15, '*_extreme'],
  moodDays: [_i15, '*_mood_days'],
});

/**
 * @typedef {{
 *   index: SeriesPattern15<?Float>,
 *   indexAtExtremeLow: SeriesPattern15<?Float>,
 *   indexAtExtremeHigh: SeriesPattern15<?Float>,
 *   shortTermCloudPosition: SeriesPattern15<?Float>,
 *   longTermCloudPosition: SeriesPattern15<?Float>,
 *   shortTermCloudLowPrice: SeriesPattern15<?Dollars>,
 *   shortTermCloudHighPrice: SeriesPattern15<?Dollars>,
 *   longTermCloudLowPrice: SeriesPattern15<?Dollars>,
 *   longTermCloudHighPrice: SeriesPattern15<?Dollars>,
 *   extremeLowPrice: SeriesPattern15<?Dollars>,
 *   extremeHighPrice: SeriesPattern15<?Dollars>,
 *   mood: SeriesPattern15<?Mood>,
 *   moodDays: SeriesPattern15<?Days>,
 *   extreme: SeriesPattern15<?Flag>,
 * }} PendulumSeries
 */
const _PendulumSeries = _s({
  index: [_i15, '*_index'],
  indexAtExtremeLow: [_i15, '*_index_at_extreme_low'],
  indexAtExtremeHigh: [_i15, '*_index_at_extreme_high'],
  shortTermCloudPosition: [_i15, '*_short_term_cloud_position'],
  longTermCloudPosition: [_i15, '*_long_term_cloud_position'],
  shortTermCloudLowPrice: [_i15, '*_short_term_cloud_low_price'],
  shortTermCloudHighPrice: [_i15, '*_short_term_cloud_high_price'],
  longTermCloudLowPrice: [_i15, '*_long_term_cloud_low_price'],
  longTermCloudHighPrice: [_i15, '*_long_term_cloud_high_price'],
  extremeLowPrice: [_i15, '*_extreme_low_price'],
  extremeHighPrice: [_i15, '*_extreme_high_price'],
  mood: [_i15, '*_mood'],
  moodDays: [_i15, '*_mood_days'],
  extreme: [_i15, '*_extreme'],
});

/**
 * @template A
 * @typedef {{
 *   mobile: A,
 *   awake: A,
 * }} Pendulum
 */
/** @type {_Make} */
const _Pendulum = (c, b, f0) => _n(c, b, {
  mobile: [f0, 'mobile_*'],
  awake: [f0, 'awake_*'],
});

/**
 * @typedef {{
 *   p0_1: SeriesPattern1<?Dollars>,
 *   p0_5: SeriesPattern1<?Dollars>,
 *   p1: SeriesPattern1<?Dollars>,
 *   p2: SeriesPattern1<?Dollars>,
 *   p5: SeriesPattern1<?Dollars>,
 *   p10: SeriesPattern1<?Dollars>,
 *   p20: SeriesPattern1<?Dollars>,
 *   p30: SeriesPattern1<?Dollars>,
 *   p40: SeriesPattern1<?Dollars>,
 *   median: SeriesPattern1<?Dollars>,
 *   p60: SeriesPattern1<?Dollars>,
 *   p70: SeriesPattern1<?Dollars>,
 *   p80: SeriesPattern1<?Dollars>,
 *   p90: SeriesPattern1<?Dollars>,
 *   p95: SeriesPattern1<?Dollars>,
 *   p98: SeriesPattern1<?Dollars>,
 *   p99: SeriesPattern1<?Dollars>,
 *   p99_5: SeriesPattern1<?Dollars>,
 *   p99_9: SeriesPattern1<?Dollars>,
 *   level: SeriesPattern1<?Score>,
 *   score: SeriesPattern1<?Score>,
 * }} Meter
 */
const _Meter = _s({
  p0_1: [_i1, '*_p0_1'],
  p0_5: [_i1, '*_p0_5'],
  p1: [_i1, '*_p1'],
  p2: [_i1, '*_p2'],
  p5: [_i1, '*_p5'],
  p10: [_i1, '*_interpolated_p10'],
  p20: [_i1, '*_interpolated_p20'],
  p30: [_i1, '*_interpolated_p30'],
  p40: [_i1, '*_interpolated_p40'],
  median: [_i1, '*_interpolated_midpoint'],
  p60: [_i1, '*_interpolated_p60'],
  p70: [_i1, '*_interpolated_p70'],
  p80: [_i1, '*_interpolated_p80'],
  p90: [_i1, '*_interpolated_p90'],
  p95: [_i1, '*_p95'],
  p98: [_i1, '*_p98'],
  p99: [_i1, '*_p99'],
  p99_5: [_i1, '*_p99_5'],
  p99_9: [_i1, '*_p99_9'],
  level: [_i1, '*_level'],
  score: [_i1, '*_score'],
});

/**
 * @template A
 * @typedef {{
 *   value: SeriesPattern1<A>,
 *   p0_1: SeriesPattern1<A>,
 *   p0_5: SeriesPattern1<A>,
 *   p1: SeriesPattern1<A>,
 *   p2: SeriesPattern1<A>,
 *   p5: SeriesPattern1<A>,
 *   p10: SeriesPattern1<A>,
 *   p20: SeriesPattern1<A>,
 *   p30: SeriesPattern1<A>,
 *   p40: SeriesPattern1<A>,
 *   median: SeriesPattern1<A>,
 *   p60: SeriesPattern1<A>,
 *   p70: SeriesPattern1<A>,
 *   p80: SeriesPattern1<A>,
 *   p90: SeriesPattern1<A>,
 *   p95: SeriesPattern1<A>,
 *   p98: SeriesPattern1<A>,
 *   p99: SeriesPattern1<A>,
 *   p99_5: SeriesPattern1<A>,
 *   p99_9: SeriesPattern1<A>,
 * }} Extreme
 */
const _Extreme = _s({
  value: [_i1, '*'],
  p0_1: [_i1, '*_rarity_p0_1'],
  p0_5: [_i1, '*_rarity_p0_5'],
  p1: [_i1, '*_rarity_p1'],
  p2: [_i1, '*_rarity_p2'],
  p5: [_i1, '*_rarity_p5'],
  p10: [_i1, '*_rarity_p10'],
  p20: [_i1, '*_rarity_p20'],
  p30: [_i1, '*_rarity_p30'],
  p40: [_i1, '*_rarity_p40'],
  median: [_i1, '*_rarity_median'],
  p60: [_i1, '*_rarity_p60'],
  p70: [_i1, '*_rarity_p70'],
  p80: [_i1, '*_rarity_p80'],
  p90: [_i1, '*_rarity_p90'],
  p95: [_i1, '*_rarity_p95'],
  p98: [_i1, '*_rarity_p98'],
  p99: [_i1, '*_rarity_p99'],
  p99_5: [_i1, '*_rarity_p99_5'],
  p99_9: [_i1, '*_rarity_p99_9'],
});

/**
 * @typedef {{
 *   supplyInLoss: Extreme<?Bitcoin>,
 *   realizedProfitSum24h: Extreme<?Dollars>,
 *   realizedLossSum24h: Extreme<?Dollars>,
 *   realizedPeakRegretSum24h: Extreme<?Dollars>,
 *   sellSideRiskRatio24h: Extreme<?Ratio>,
 * }} Extremes
 */
const _Extremes = _s({
  supplyInLoss: [_Extreme, 'supply_in_loss'],
  realizedProfitSum24h: [_Extreme, 'realized_profit_sum_*'],
  realizedLossSum24h: [_Extreme, 'realized_loss_sum_*'],
  realizedPeakRegretSum24h: [_Extreme, 'realized_peak_regret_sum_*'],
  sellSideRiskRatio24h: [_Extreme, 'sell_side_risk_ratio_*'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P99_9
 */
const _P99_9 = _s({
  ratio: [_i1, '*_ratio_rarity_p99_9'],
  band: [_i1, '*_rarity_p99_9'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P99_5
 */
const _P99_5 = _s({
  ratio: [_i1, '*_ratio_rarity_p99_5'],
  band: [_i1, '*_rarity_p99_5'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P99
 */
const _P99 = _s({
  ratio: [_i1, '*_ratio_rarity_p99'],
  band: [_i1, '*_rarity_p99'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P98
 */
const _P98 = _s({
  ratio: [_i1, '*_ratio_rarity_p98'],
  band: [_i1, '*_rarity_p98'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P95
 */
const _P95 = _s({
  ratio: [_i1, '*_ratio_rarity_p95'],
  band: [_i1, '*_rarity_p95'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P90
 */
const _P90 = _s({
  ratio: [_i1, '*_ratio_rarity_p90'],
  band: [_i1, '*_rarity_p90'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P80
 */
const _P80 = _s({
  ratio: [_i1, '*_ratio_rarity_p80'],
  band: [_i1, '*_rarity_p80'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P70
 */
const _P70 = _s({
  ratio: [_i1, '*_ratio_rarity_p70'],
  band: [_i1, '*_rarity_p70'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P60
 */
const _P60 = _s({
  ratio: [_i1, '*_ratio_rarity_p60'],
  band: [_i1, '*_rarity_p60'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} Median
 */
const _Median = _s({
  ratio: [_i1, '*_ratio_rarity_median'],
  band: [_i1, '*_rarity_median'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P40
 */
const _P40 = _s({
  ratio: [_i1, '*_ratio_rarity_p40'],
  band: [_i1, '*_rarity_p40'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P30
 */
const _P30 = _s({
  ratio: [_i1, '*_ratio_rarity_p30'],
  band: [_i1, '*_rarity_p30'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P20
 */
const _P20 = _s({
  ratio: [_i1, '*_ratio_rarity_p20'],
  band: [_i1, '*_rarity_p20'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P10
 */
const _P10 = _s({
  ratio: [_i1, '*_ratio_rarity_p10'],
  band: [_i1, '*_rarity_p10'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P5
 */
const _P5 = _s({
  ratio: [_i1, '*_ratio_rarity_p5'],
  band: [_i1, '*_rarity_p5'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P2
 */
const _P2 = _s({
  ratio: [_i1, '*_ratio_rarity_p2'],
  band: [_i1, '*_rarity_p2'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P1
 */
const _P1 = _s({
  ratio: [_i1, '*_ratio_rarity_p1'],
  band: [_i1, '*_rarity_p1'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P0_5
 */
const _P0_5 = _s({
  ratio: [_i1, '*_ratio_rarity_p0_5'],
  band: [_i1, '*_rarity_p0_5'],
});

/**
 * @typedef {{
 *   ratio: SeriesPattern1<?Multiple>,
 *   band: SeriesPattern1<?Dollars>,
 * }} P0_1
 */
const _P0_1 = _s({
  ratio: [_i1, '*_ratio_rarity_p0_1'],
  band: [_i1, '*_rarity_p0_1'],
});

/**
 * @typedef {{
 *   value: SeriesPattern1<?Dollars>,
 *   ratio: SeriesPattern1<?Multiple>,
 *   p0_1: P0_1,
 *   p0_5: P0_5,
 *   p1: P1,
 *   p2: P2,
 *   p5: P5,
 *   p10: P10,
 *   p20: P20,
 *   p30: P30,
 *   p40: P40,
 *   median: Median,
 *   p60: P60,
 *   p70: P70,
 *   p80: P80,
 *   p90: P90,
 *   p95: P95,
 *   p98: P98,
 *   p99: P99,
 *   p99_5: P99_5,
 *   p99_9: P99_9,
 * }} LazyComponent
 */
const _LazyComponent = _s({
  value: [_i1, '*'],
  ratio: [_i1, '*_ratio'],
  p0_1: [_P0_1, '*'],
  p0_5: [_P0_5, '*'],
  p1: [_P1, '*'],
  p2: [_P2, '*'],
  p5: [_P5, '*'],
  p10: [_P10, '*'],
  p20: [_P20, '*'],
  p30: [_P30, '*'],
  p40: [_P40, '*'],
  median: [_Median, '*'],
  p60: [_P60, '*'],
  p70: [_P70, '*'],
  p80: [_P80, '*'],
  p90: [_P90, '*'],
  p95: [_P95, '*'],
  p98: [_P98, '*'],
  p99: [_P99, '*'],
  p99_5: [_P99_5, '*'],
  p99_9: [_P99_9, '*'],
});

/**
 * @typedef {{
 *   p0_1: P0_1,
 *   p0_5: P0_5,
 *   p1: P1,
 *   p2: P2,
 *   p5: P5,
 *   p10: P10,
 *   p20: P20,
 *   p30: P30,
 *   p40: P40,
 *   median: Median,
 *   p60: P60,
 *   p70: P70,
 *   p80: P80,
 *   p90: P90,
 *   p95: P95,
 *   p98: P98,
 *   p99: P99,
 *   p99_5: P99_5,
 *   p99_9: P99_9,
 * }} RarityPercentiles
 */
const _RarityPercentiles = _s({
  p0_1: [_P0_1, '*'],
  p0_5: [_P0_5, '*'],
  p1: [_P1, '*'],
  p2: [_P2, '*'],
  p5: [_P5, '*'],
  p10: [_P10, '*'],
  p20: [_P20, '*'],
  p30: [_P30, '*'],
  p40: [_P40, '*'],
  median: [_Median, '*'],
  p60: [_P60, '*'],
  p70: [_P70, '*'],
  p80: [_P80, '*'],
  p90: [_P90, '*'],
  p95: [_P95, '*'],
  p98: [_P98, '*'],
  p99: [_P99, '*'],
  p99_5: [_P99_5, '*'],
  p99_9: [_P99_9, '*'],
});

/**
 * @typedef {{
 *   realizedPrice: RarityPercentiles,
 *   capitalizedPrice: RarityPercentiles,
 *   medianRealizedPrice: LazyComponent,
 *   medianCapitalizedPrice: LazyComponent,
 * }} CohortComponents
 */
const _CohortComponents = _s({
  realizedPrice: [_RarityPercentiles, '*_realized_price'],
  capitalizedPrice: [_RarityPercentiles, '*_capitalized_price'],
  medianRealizedPrice: [_LazyComponent, '*_median_realized_price'],
  medianCapitalizedPrice: [_LazyComponent, '*_median_capitalized_price'],
});

/**
 * @typedef {{
 *   realizedPrice: RarityPercentiles,
 *   capitalizedPrice: RarityPercentiles,
 *   medianRealizedPrice: LazyComponent,
 *   medianCapitalizedPrice: LazyComponent,
 *   awake: CohortComponents,
 *   mobile: CohortComponents,
 * }} BySupply
 */
const _BySupply = _s({
  realizedPrice: [_RarityPercentiles, '*_realized_price'],
  capitalizedPrice: [_RarityPercentiles, '*_capitalized_price'],
  medianRealizedPrice: [_LazyComponent, '*_median_realized_price'],
  medianCapitalizedPrice: [_LazyComponent, '*_median_capitalized_price'],
  awake: [_CohortComponents, '*_awake'],
  mobile: [_CohortComponents, '*_mobile'],
});

/**
 * @typedef {{
 *   realizedPrice: RarityPercentiles,
 *   capitalizedPrice: RarityPercentiles,
 *   medianRealizedPrice: LazyComponent,
 *   medianCapitalizedPrice: LazyComponent,
 *   awake: CohortComponents,
 *   mobile: CohortComponents,
 *   vaultedPrice: RarityPercentiles,
 *   trueMarketMean: RarityPercentiles,
 *   cointimePrice: RarityPercentiles,
 *   activePrice: RarityPercentiles,
 *   cvdd: LazyComponent,
 *   balancedPrice: LazyComponent,
 *   deltaPrice: LazyComponent,
 * }} AllComponents
 */
const _AllComponents = _s({
  realizedPrice: [_RarityPercentiles, 'realized_*'],
  capitalizedPrice: [_RarityPercentiles, 'capitalized_*'],
  medianRealizedPrice: [_LazyComponent, 'median_realized_*'],
  medianCapitalizedPrice: [_LazyComponent, 'median_capitalized_*'],
  awake: [_CohortComponents, 'awake'],
  mobile: [_CohortComponents, 'mobile'],
  vaultedPrice: [_RarityPercentiles, 'vaulted_*'],
  trueMarketMean: [_RarityPercentiles, 'true_market_mean'],
  cointimePrice: [_RarityPercentiles, 'cointime_*'],
  activePrice: [_RarityPercentiles, 'active_*'],
  cvdd: [_LazyComponent, 'cvdd'],
  balancedPrice: [_LazyComponent, 'balanced_*'],
  deltaPrice: [_LazyComponent, 'delta_*'],
});

/**
 * @typedef {{
 *   all: AllComponents,
 *   sth: BySupply,
 *   lth: BySupply,
 *   under4m: BySupply,
 *   under6m: BySupply,
 *   over4m: BySupply,
 *   over6m: BySupply,
 * }} RarityMeterAgeAggregate
 */
const _RarityMeterAgeAggregate = _s({
  all: [_AllComponents, 'price'],
  sth: [_BySupply, 'sth'],
  lth: [_BySupply, 'lth'],
  under4m: [_BySupply, '*_under_4m'],
  under6m: [_BySupply, '*_under_6m'],
  over4m: [_BySupply, '*_over_4m'],
  over6m: [_BySupply, '*_over_6m'],
});

/**
 */
class _RarityMeterReleased {
  /** @deprecated Use `pendulum`: the same series, by their current ids. @type {Pendulum<Awake>} */
  compass = /** @type {any} */ (undefined);
}
/**
 * @typedef {{
 *   components: RarityMeterAgeAggregate,
 *   extremes: Extremes,
 *   full: Meter,
 *   local: Meter,
 *   cycle: Meter,
 *   pendulum: Pendulum<PendulumSeries>,
 *   trend: SeriesPattern15<?Dollars>,
 *   low: SeriesPattern15<?Dollars>,
 *   high: SeriesPattern15<?Dollars>,
 * } & _RarityMeterReleased} RarityMeter
 */
const _RarityMeter = _s({
  components: [_RarityMeterAgeAggregate, 'age'],
  extremes: [_Extremes, '24h'],
  full: [_Meter, '*_meter'],
  local: [_Meter, 'local_*_meter'],
  cycle: [_Meter, 'cycle_*_meter'],
  pendulum: [(c, b) => _Pendulum(c, b, _PendulumSeries), 'pendulum'],
  trend: [_i15, 'active_price_*_p5_power_law'],
  low: [_i15, 'active_price_*_p5_power_law_low'],
  high: [_i15, 'active_price_*_p5_power_law_high'],
  compass: [(c, b) => _Pendulum(c, b, _Awake), 'compass', true],
});

/**
 * @typedef {{
 *   _2018: SeriesPattern15<?Dollars>,
 *   _2022: SeriesPattern15<?Dollars>,
 *   _2026: SeriesPattern15<?Dollars>,
 * }} Bears
 */
const _Bears = _s({
  _2018: [_i15, '*_2018'],
  _2022: [_i15, '*_2022'],
  _2026: [_i15, '*_2026'],
});

/**
 * @typedef {{
 *   supply: Bears,
 *   capital: Bears,
 * }} BedrockMode
 */
const _BedrockMode = _s({
  supply: [_Bears, '*_supply_bottom'],
  capital: [_Bears, '*_capital_bottom'],
});

/**
 * @typedef {{
 *   mobile: BedrockMode,
 *   awake: BedrockMode,
 * }} Bottoms
 */
const _Bottoms = _s({
  mobile: [_BedrockMode, '*_mobile'],
  awake: [_BedrockMode, '*_awake'],
});

/**
 * @typedef {{
 *   step: SeriesPattern15<?PlanStep>,
 *   spendShare: SeriesPattern15<?Percent>,
 *   closeAth: SeriesPattern15<?Dollars>,
 * }} Plan
 */
const _Plan = _s({
  step: [_i15, '*_step'],
  spendShare: [_i15, '*_spend_share'],
  closeAth: [_i15, 'price_close_ath'],
});

/**
 * @typedef {{
 *   btc: SeriesPattern1<?Bitcoin>,
 *   usd: SeriesPattern1<?Dollars>,
 *   marketCap: SeriesPattern1<?Dollars>,
 * }} UnweightedEntrySupplyBetweenP95AndP98Floors
 */
const _UnweightedEntrySupplyBetweenP95AndP98Floors = _s({
  btc: [_i1, 'bedrock_unweighted_entry_supply_*'],
  usd: [_i1, 'bedrock_unweighted_entry_supply_*_usd'],
  marketCap: [_i1, 'bedrock_unweighted_entry_market_cap_*'],
});

/**
 * @typedef {{
 *   btc: SeriesPattern1<?Bitcoin>,
 *   usd: SeriesPattern1<?Dollars>,
 *   marketCap: SeriesPattern1<?Dollars>,
 * }} MobileEntrySupplyBetweenP95AndP98Floors
 */
const _MobileEntrySupplyBetweenP95AndP98Floors = _s({
  btc: [_i1, 'bedrock_mobile_entry_supply_*'],
  usd: [_i1, 'bedrock_mobile_entry_supply_*_usd'],
  marketCap: [_i1, 'bedrock_mobile_entry_market_cap_*'],
});

/**
 * @template A
 * @typedef {{
 *   p95: SeriesPattern1<A>,
 *   p98: SeriesPattern1<A>,
 *   p99: SeriesPattern1<A>,
 *   p99_5: SeriesPattern1<A>,
 *   p99_9: SeriesPattern1<A>,
 * }} Floor
 */
const _Floor = _s({
  p95: [_i1, '*_p95'],
  p98: [_i1, '*_p98'],
  p99: [_i1, '*_p99'],
  p99_5: [_i1, '*_p99_5'],
  p99_9: [_i1, '*_p99_9'],
});

/**
 * @typedef {{
 *   p5: SeriesPattern1<?Percent>,
 *   p2: SeriesPattern1<?Percent>,
 *   p1: SeriesPattern1<?Percent>,
 *   p0_5: SeriesPattern1<?Percent>,
 *   p0_1: SeriesPattern1<?Percent>,
 * }} SupplyInProfitShareThreshold
 */
const _SupplyInProfitShareThreshold = _s({
  p5: [_i1, '*_p5'],
  p2: [_i1, '*_p2'],
  p1: [_i1, '*_p1'],
  p0_5: [_i1, '*_p0_5'],
  p0_1: [_i1, '*_p0_1'],
});

/**
 */
class _AwakeEntryCapitalReleased {
  /** @deprecated Use `../supply.entryCapital.betweenP95AndP98Floors`: the same series, by their current ids. @type {SeriesPattern1<?Dollars>} */
  betweenP95AndP98Floors = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entryCapital.betweenP95AndP98Floors`: the same series, by their current ids. @type {SeriesPattern1<?Dollars>} */
  p95ToP98 = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entryCapital.betweenP98AndP99Floors`: the same series, by their current ids. @type {SeriesPattern1<?Dollars>} */
  betweenP98AndP99Floors = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entryCapital.betweenP98AndP99Floors`: the same series, by their current ids. @type {SeriesPattern1<?Dollars>} */
  p98ToP99 = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entryCapital.betweenP99AndP99_5Floors`: the same series, by their current ids. @type {SeriesPattern1<?Dollars>} */
  betweenP99AndP99_5Floors = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entryCapital.betweenP99AndP99_5Floors`: the same series, by their current ids. @type {SeriesPattern1<?Dollars>} */
  p99ToP99_5 = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entryCapital.betweenP99_5AndP99_9Floors`: the same series, by their current ids. @type {SeriesPattern1<?Dollars>} */
  betweenP99_5AndP99_9Floors = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entryCapital.betweenP99_5AndP99_9Floors`: the same series, by their current ids. @type {SeriesPattern1<?Dollars>} */
  p99_5ToP99_9 = /** @type {any} */ (undefined);
  /** @deprecated Use `belowP99_9Floor`: the same series, by their current ids. @type {SeriesPattern1<?Dollars>} */
  belowP99_9 = /** @type {any} */ (undefined);
}
/**
 * @typedef {{
 *   belowP99_9Floor: SeriesPattern1<?Dollars>,
 * } & _AwakeEntryCapitalReleased} AwakeEntryCapital
 */
const _AwakeEntryCapital = _s({
  belowP99_9Floor: [_i1, '*_below_p99_9_floor'],
  betweenP95AndP98Floors: [_i1, '*_between_p95_and_p98_floors', true],
  p95ToP98: [_i1, '*_p95_to_p98', true],
  betweenP98AndP99Floors: [_i1, '*_between_p98_and_p99_floors', true],
  p98ToP99: [_i1, '*_p98_to_p99', true],
  betweenP99AndP99_5Floors: [_i1, '*_between_p99_and_p99_5_floors', true],
  p99ToP99_5: [_i1, '*_p99_to_p99_5', true],
  betweenP99_5AndP99_9Floors: [_i1, '*_between_p99_5_and_p99_9_floors', true],
  p99_5ToP99_9: [_i1, '*_p99_5_to_p99_9', true],
  belowP99_9: [_i1, '*_below_p99_9', true],
});

/**
 * @typedef {{
 *   btc: SeriesPattern1<?Bitcoin>,
 *   usd: SeriesPattern1<?Dollars>,
 *   marketCap: SeriesPattern1<?Dollars>,
 * }} AwakeEntrySupplyBetweenP95AndP98Floors
 */
const _AwakeEntrySupplyBetweenP95AndP98Floors = _s({
  btc: [_i1, 'bedrock_awake_entry_supply_*'],
  usd: [_i1, 'bedrock_awake_entry_supply_*_usd'],
  marketCap: [_i1, 'bedrock_awake_entry_market_cap_*'],
});

/**
 */
class _BelowP99_9FloorReleased {
  /** @deprecated Use `usd`: the same series, by their current ids. @type {SeriesPattern1<?Dollars>} */
  marketCap = /** @type {any} */ (undefined);
}
/**
 * @typedef {{
 *   btc: SeriesPattern1<?Bitcoin>,
 *   usd: SeriesPattern1<?Dollars>,
 * } & _BelowP99_9FloorReleased} BelowP99_9Floor
 */
const _BelowP99_9Floor = _s({
  btc: [_i1, '*_supply_below_p99_9_floor'],
  usd: [_i1, '*_supply_below_p99_9_floor_usd'],
  marketCap: [_i1, '*_market_cap_below_p99_9_floor', true],
});

/**
 * @typedef {{
 *   costBasisAboveP95FloorAboveP90: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP80AndP90: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP70AndP80: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP60AndP70: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenMedianAndP60: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP40AndMedian: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP30AndP40: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP20AndP30: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP10AndP20: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBelowP10: SeriesPattern1<?Dollars>,
 *   betweenP95AndP98Floors: SeriesPattern1<?Dollars>,
 *   betweenP98AndP99Floors: SeriesPattern1<?Dollars>,
 *   betweenP99AndP99_5Floors: SeriesPattern1<?Dollars>,
 *   betweenP99_5AndP99_9Floors: SeriesPattern1<?Dollars>,
 *   betweenP99_9AndP99_99Floors: SeriesPattern1<?Dollars>,
 *   betweenP99_99AndP99_999Floors: SeriesPattern1<?Dollars>,
 *   belowP99_999Floor: SeriesPattern1<?Dollars>,
 *   beforeFloors: SeriesPattern1<?Dollars>,
 * }} EntryLayers
 */
const _EntryLayers = _s({
  costBasisAboveP95FloorAboveP90: [_i1, '*_cost_basis_above_p95_capital_floor_above_p90'],
  costBasisAboveP95FloorBetweenP80AndP90: [_i1, '*_cost_basis_above_p95_capital_floor_between_p80_and_p90'],
  costBasisAboveP95FloorBetweenP70AndP80: [_i1, '*_cost_basis_above_p95_capital_floor_between_p70_and_p80'],
  costBasisAboveP95FloorBetweenP60AndP70: [_i1, '*_cost_basis_above_p95_capital_floor_between_p60_and_p70'],
  costBasisAboveP95FloorBetweenMedianAndP60: [_i1, '*_cost_basis_above_p95_capital_floor_between_median_and_p60'],
  costBasisAboveP95FloorBetweenP40AndMedian: [_i1, '*_cost_basis_above_p95_capital_floor_between_p40_and_median'],
  costBasisAboveP95FloorBetweenP30AndP40: [_i1, '*_cost_basis_above_p95_capital_floor_between_p30_and_p40'],
  costBasisAboveP95FloorBetweenP20AndP30: [_i1, '*_cost_basis_above_p95_capital_floor_between_p20_and_p30'],
  costBasisAboveP95FloorBetweenP10AndP20: [_i1, '*_cost_basis_above_p95_capital_floor_between_p10_and_p20'],
  costBasisAboveP95FloorBelowP10: [_i1, '*_cost_basis_above_p95_capital_floor_below_p10'],
  betweenP95AndP98Floors: [_i1, '*_between_p95_and_p98_capital_floors'],
  betweenP98AndP99Floors: [_i1, '*_between_p98_and_p99_capital_floors'],
  betweenP99AndP99_5Floors: [_i1, '*_between_p99_and_p99_5_capital_floors'],
  betweenP99_5AndP99_9Floors: [_i1, '*_between_p99_5_and_p99_9_capital_floors'],
  betweenP99_9AndP99_99Floors: [_i1, '*_between_p99_9_and_p99_99_capital_floors'],
  betweenP99_99AndP99_999Floors: [_i1, '*_between_p99_99_and_p99_999_capital_floors'],
  belowP99_999Floor: [_i1, '*_below_p99_999_capital_floor'],
  beforeFloors: [_i1, '*_before_capital_floors'],
});

/**
 * @typedef {{
 *   costBasisAboveP95FloorAboveP90: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP80AndP90: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP70AndP80: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP60AndP70: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenMedianAndP60: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP40AndMedian: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP30AndP40: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP20AndP30: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBetweenP10AndP20: SeriesPattern1<?Dollars>,
 *   costBasisAboveP95FloorBelowP10: SeriesPattern1<?Dollars>,
 *   betweenP95AndP98Floors: SeriesPattern1<?Dollars>,
 *   betweenP98AndP99Floors: SeriesPattern1<?Dollars>,
 *   betweenP99AndP99_5Floors: SeriesPattern1<?Dollars>,
 *   betweenP99_5AndP99_9Floors: SeriesPattern1<?Dollars>,
 *   betweenP99_9AndP99_99Floors: SeriesPattern1<?Dollars>,
 *   betweenP99_99AndP99_999Floors: SeriesPattern1<?Dollars>,
 *   belowP99_999Floor: SeriesPattern1<?Dollars>,
 *   beforeFloors: SeriesPattern1<?Dollars>,
 * }} SupplyEntryCapital
 */
const _SupplyEntryCapital = _s({
  costBasisAboveP95FloorAboveP90: [_i1, '*_cost_basis_above_p95_supply_floor_above_p90'],
  costBasisAboveP95FloorBetweenP80AndP90: [_i1, '*_cost_basis_above_p95_supply_floor_between_p80_and_p90'],
  costBasisAboveP95FloorBetweenP70AndP80: [_i1, '*_cost_basis_above_p95_supply_floor_between_p70_and_p80'],
  costBasisAboveP95FloorBetweenP60AndP70: [_i1, '*_cost_basis_above_p95_supply_floor_between_p60_and_p70'],
  costBasisAboveP95FloorBetweenMedianAndP60: [_i1, '*_cost_basis_above_p95_supply_floor_between_median_and_p60'],
  costBasisAboveP95FloorBetweenP40AndMedian: [_i1, '*_cost_basis_above_p95_supply_floor_between_p40_and_median'],
  costBasisAboveP95FloorBetweenP30AndP40: [_i1, '*_cost_basis_above_p95_supply_floor_between_p30_and_p40'],
  costBasisAboveP95FloorBetweenP20AndP30: [_i1, '*_cost_basis_above_p95_supply_floor_between_p20_and_p30'],
  costBasisAboveP95FloorBetweenP10AndP20: [_i1, '*_cost_basis_above_p95_supply_floor_between_p10_and_p20'],
  costBasisAboveP95FloorBelowP10: [_i1, '*_cost_basis_above_p95_supply_floor_below_p10'],
  betweenP95AndP98Floors: [_i1, '*_between_p95_and_p98_supply_floors'],
  betweenP98AndP99Floors: [_i1, '*_between_p98_and_p99_supply_floors'],
  betweenP99AndP99_5Floors: [_i1, '*_between_p99_and_p99_5_supply_floors'],
  betweenP99_5AndP99_9Floors: [_i1, '*_between_p99_5_and_p99_9_supply_floors'],
  betweenP99_9AndP99_99Floors: [_i1, '*_between_p99_9_and_p99_99_supply_floors'],
  betweenP99_99AndP99_999Floors: [_i1, '*_between_p99_99_and_p99_999_supply_floors'],
  belowP99_999Floor: [_i1, '*_below_p99_999_supply_floor'],
  beforeFloors: [_i1, '*_before_supply_floors'],
});

/**
 * @typedef {{
 *   p10: SeriesPattern1<?Dollars>,
 *   p20: SeriesPattern1<?Dollars>,
 *   p30: SeriesPattern1<?Dollars>,
 *   p40: SeriesPattern1<?Dollars>,
 *   median: SeriesPattern1<?Dollars>,
 *   p60: SeriesPattern1<?Dollars>,
 *   p70: SeriesPattern1<?Dollars>,
 *   p80: SeriesPattern1<?Dollars>,
 *   p90: SeriesPattern1<?Dollars>,
 * }} Levels
 */
const _Levels = _s({
  p10: [_i1, '*_p10'],
  p20: [_i1, '*_p20'],
  p30: [_i1, '*_p30'],
  p40: [_i1, '*_p40'],
  median: [_i1, '*_median'],
  p60: [_i1, '*_p60'],
  p70: [_i1, '*_p70'],
  p80: [_i1, '*_p80'],
  p90: [_i1, '*_p90'],
});

/**
 * @typedef {{
 *   p95: SeriesPattern1<?NullableCount>,
 *   p98: SeriesPattern1<?NullableCount>,
 *   p99: SeriesPattern1<?NullableCount>,
 *   p99_5: SeriesPattern1<?NullableCount>,
 *   p99_9: SeriesPattern1<?NullableCount>,
 *   p99_99: SeriesPattern1<?NullableCount>,
 *   p99_999: SeriesPattern1<?NullableCount>,
 * }} BedrockPercentiles
 */
const _BedrockPercentiles = _s({
  p95: [_i1, '*_p95_block_count'],
  p98: [_i1, '*_p98_block_count'],
  p99: [_i1, '*_p99_block_count'],
  p99_5: [_i1, '*_p99_5_block_count'],
  p99_9: [_i1, '*_p99_9_block_count'],
  p99_99: [_i1, '*_p99_99_block_count'],
  p99_999: [_i1, '*_p99_999_block_count'],
});

/**
 * @template A
 * @typedef {{
 *   p95: SeriesPattern1<A>,
 *   p98: SeriesPattern1<A>,
 *   p99: SeriesPattern1<A>,
 *   p99_5: SeriesPattern1<A>,
 *   p99_9: SeriesPattern1<A>,
 *   p99_99: SeriesPattern1<A>,
 *   p99_999: SeriesPattern1<A>,
 * }} Percentiles
 */
const _Percentiles = _s({
  p95: [_i1, '*_p95'],
  p98: [_i1, '*_p98'],
  p99: [_i1, '*_p99'],
  p99_5: [_i1, '*_p99_5'],
  p99_9: [_i1, '*_p99_9'],
  p99_99: [_i1, '*_p99_99'],
  p99_999: [_i1, '*_p99_999'],
});

/**
 * @typedef {{
 *   p5: SeriesPattern1<?Percent>,
 *   p2: SeriesPattern1<?Percent>,
 *   p1: SeriesPattern1<?Percent>,
 *   p0_5: SeriesPattern1<?Percent>,
 *   p0_1: SeriesPattern1<?Percent>,
 *   p0_01: SeriesPattern1<?Percent>,
 *   p0_001: SeriesPattern1<?Percent>,
 * }} ProfitPercentiles
 */
const _ProfitPercentiles = _s({
  p5: [_i1, '*_p5'],
  p2: [_i1, '*_p2'],
  p1: [_i1, '*_p1'],
  p0_5: [_i1, '*_p0_5'],
  p0_1: [_i1, '*_p0_1'],
  p0_01: [_i1, '*_p0_01'],
  p0_001: [_i1, '*_p0_001'],
});

/**
 * @typedef {{
 *   value: SeriesPattern1<?Dollars>,
 *   ratio: SeriesPattern1<?Multiple>,
 *   aviv: SeriesPattern1<?Multiple>,
 *   avivNupl: SeriesPattern1<?Ratio>,
 * }} CointimePriceWithRatio
 */
const _CointimePriceWithRatio = _s({
  value: [_i1, '*'],
  ratio: [_i1, '*_ratio'],
  aviv: [_i1, 'aviv'],
  avivNupl: [_i1, 'aviv_nupl'],
});

/**
 * @typedef {{
 *   value: SeriesPattern1<?Dollars>,
 *   ratio: SeriesPattern1<?Multiple>,
 *   mvrv: SeriesPattern1<?Multiple>,
 * }} CointimePriceWithMvrv
 */
const _CointimePriceWithMvrv = _s({
  value: [_i1, '*_price'],
  ratio: [_i1, '*_price_ratio'],
  mvrv: [_i1, '*_mvrv'],
});

/**
 * @typedef {{
 *   vaulted: CointimePriceWithMvrv,
 *   active: CointimePriceWithMvrv,
 *   trueMarketMean: CointimePriceWithRatio,
 *   cointime: CointimePriceWithMvrv,
 *   transferred: SeriesPattern1<?Dollars>,
 *   balanced: SeriesPattern1<?Dollars>,
 *   terminal: SeriesPattern1<?Dollars>,
 *   cvdd: SeriesPattern1<?Dollars>,
 *   delta: SeriesPattern1<?Dollars>,
 * }} Prices
 */
const _Prices = _s({
  vaulted: [_CointimePriceWithMvrv, 'vaulted'],
  active: [_CointimePriceWithMvrv, 'active'],
  trueMarketMean: [_CointimePriceWithRatio, 'true_market_mean'],
  cointime: [_CointimePriceWithMvrv, 'cointime'],
  transferred: [_i1, 'transferred_*'],
  balanced: [_i1, 'balanced_*'],
  terminal: [_i1, 'terminal_*'],
  cvdd: [_i1, 'cvdd'],
  delta: [_i1, 'delta_*'],
});

/**
 * @typedef {{
 *   thermo: SeriesPattern1<?Dollars>,
 *   investor: SeriesPattern1<?Dollars>,
 *   active: SeriesPattern1<?Dollars>,
 *   vaulted: SeriesPattern1<?Dollars>,
 *   cointime: SeriesPattern1<?Dollars>,
 *   investorness: SeriesPattern1<?Percent>,
 *   producerness: SeriesPattern1<?Percent>,
 * }} Caps
 */
const _Caps = _s({
  thermo: [_i1, 'thermo_*'],
  investor: [_i1, 'investor_*'],
  active: [_i1, 'active_*'],
  vaulted: [_i1, 'vaulted_*'],
  cointime: [_i1, 'cointime_*'],
  investorness: [_i1, 'investorness'],
  producerness: [_i1, 'producerness'],
});

/**
 * @typedef {{
 *   btc: SeriesPattern1<?Ratio>,
 *   usd: SeriesPattern1<?Ratio>,
 * }} Velocity
 */
const _Velocity = _s({
  btc: [_i1, '*_btc'],
  usd: [_i1, '*_usd'],
});

/**
 * @typedef {{
 *   inflationRate: SeriesPattern1<?Percent>,
 *   velocity: Velocity,
 * }} Adjusted
 */
const _Adjusted = _s({
  inflationRate: [_i1, '*_inflation_rate'],
  velocity: [_Velocity, '*_velocity'],
});

/**
 * @typedef {{
 *   total: SeriesPattern1<?Dollars>,
 *   realizedCap: SeriesPattern1<?Dollars>,
 *   share: SeriesPattern1<?Percent>,
 * }} BandCapital
 */
const _BandCapital = _s({
  total: [_i1, '*_capital'],
  realizedCap: [_i1, '*_realized_cap'],
  share: [_i1, '*_capital_share'],
});

/**
 * @typedef {{
 *   profit: SeriesPattern1<?Percent>,
 *   loss: SeriesPattern1<?Percent>,
 * }} RealizedToMarketCap
 */
const _RealizedToMarketCap = _s({
  profit: [_i1, 'realized_profit_*'],
  loss: [_i1, 'realized_loss_*'],
});

/**
 * @typedef {{
 *   total: SeriesPattern1<?Percent>,
 *   inProfit: SeriesPattern1<?Percent>,
 *   inLoss: SeriesPattern1<?Percent>,
 * }} Density
 */
const _Density = _s({
  total: [_i1, '*'],
  inProfit: [_i1, '*_in_profit'],
  inLoss: [_i1, '*_in_loss'],
});

/**
 * @typedef {{
 *   value: SeriesPattern1<?Dollars>,
 *   ratio: SeriesPattern1<?Multiple>,
 *   mvrv: SeriesPattern1<?Multiple>,
 * }} PriceWithMvrv
 */
const _PriceWithMvrv = _s({
  value: [_i1, '*_cost_basis_by_coin_avg'],
  ratio: [_i1, '*_cost_basis_by_coin_avg_ratio'],
  mvrv: [_i1, '*_mvrv'],
});

/**
 * @typedef {{
 *   avg: PriceWithMvrv,
 *   realizedPrice: SeriesPattern1<?Dollars>,
 *   p5: SeriesPattern1<?Dollars>,
 *   p10: SeriesPattern1<?Dollars>,
 *   p15: SeriesPattern1<?Dollars>,
 *   p20: SeriesPattern1<?Dollars>,
 *   p25: SeriesPattern1<?Dollars>,
 *   p30: SeriesPattern1<?Dollars>,
 *   p35: SeriesPattern1<?Dollars>,
 *   p40: SeriesPattern1<?Dollars>,
 *   p45: SeriesPattern1<?Dollars>,
 *   median: SeriesPattern1<?Dollars>,
 *   p55: SeriesPattern1<?Dollars>,
 *   p60: SeriesPattern1<?Dollars>,
 *   p65: SeriesPattern1<?Dollars>,
 *   p70: SeriesPattern1<?Dollars>,
 *   p75: SeriesPattern1<?Dollars>,
 *   p80: SeriesPattern1<?Dollars>,
 *   p85: SeriesPattern1<?Dollars>,
 *   p90: SeriesPattern1<?Dollars>,
 *   p95: SeriesPattern1<?Dollars>,
 *   medianRealizedPrice: SeriesPattern1<?Dollars>,
 * }} CostBasisByCoin
 */
const _CostBasisByCoin = _s({
  avg: [_PriceWithMvrv, '*'],
  realizedPrice: [_i1, '*_realized_price'],
  p5: [_i1, '*_cost_basis_by_coin_p5'],
  p10: [_i1, '*_cost_basis_by_coin_p10'],
  p15: [_i1, '*_cost_basis_by_coin_p15'],
  p20: [_i1, '*_cost_basis_by_coin_p20'],
  p25: [_i1, '*_cost_basis_by_coin_p25'],
  p30: [_i1, '*_cost_basis_by_coin_p30'],
  p35: [_i1, '*_cost_basis_by_coin_p35'],
  p40: [_i1, '*_cost_basis_by_coin_p40'],
  p45: [_i1, '*_cost_basis_by_coin_p45'],
  median: [_i1, '*_cost_basis_by_coin_median'],
  p55: [_i1, '*_cost_basis_by_coin_p55'],
  p60: [_i1, '*_cost_basis_by_coin_p60'],
  p65: [_i1, '*_cost_basis_by_coin_p65'],
  p70: [_i1, '*_cost_basis_by_coin_p70'],
  p75: [_i1, '*_cost_basis_by_coin_p75'],
  p80: [_i1, '*_cost_basis_by_coin_p80'],
  p85: [_i1, '*_cost_basis_by_coin_p85'],
  p90: [_i1, '*_cost_basis_by_coin_p90'],
  p95: [_i1, '*_cost_basis_by_coin_p95'],
  medianRealizedPrice: [_i1, '*_median_realized_price'],
});

/**
 * @typedef {{
 *   profit: SeriesPattern1<?Dollars>,
 *   loss: SeriesPattern1<?Dollars>,
 *   netPnl: SeriesPattern1<?Dollars>,
 *   grossPnl: SeriesPattern1<?Dollars>,
 *   nupl: SeriesPattern1<?Ratio>,
 * }} Unrealized
 */
const _Unrealized = _s({
  profit: [_i1, '*_unrealized_profit'],
  loss: [_i1, '*_unrealized_loss'],
  netPnl: [_i1, '*_net_unrealized_pnl'],
  grossPnl: [_i1, '*_gross_unrealized_pnl'],
  nupl: [_i1, '*_nupl'],
});

/**
 * @typedef {{
 *   value: SeriesPattern1<?Dollars>,
 *   share: SeriesPattern1<?Percent>,
 * }} Part
 */
const _Part = _s({
  value: [_i1, '*'],
  share: [_i1, '*_share'],
});

/**
 * @typedef {{
 *   btc: SeriesPattern1<?Bitcoin>,
 *   usd: SeriesPattern1<?Dollars>,
 *   marketCap: SeriesPattern1<?Dollars>,
 *   share: SeriesPattern1<?Percent>,
 * }} AllSupplyInLoss
 */
const _AllSupplyInLoss = _s({
  btc: [_i1, '*_supply_in_loss'],
  usd: [_i1, '*_supply_in_loss_usd'],
  marketCap: [_i1, '*_market_cap_in_loss'],
  share: [_i1, '*_supply_in_loss_share'],
});

/**
 * @typedef {{
 *   btc: SeriesPattern1<?Bitcoin>,
 *   usd: SeriesPattern1<?Dollars>,
 *   marketCap: SeriesPattern1<?Dollars>,
 *   share: SeriesPattern1<?Percent>,
 * }} SupplyInProfit
 */
const _SupplyInProfit = _s({
  btc: [_i1, '*_supply_in_profit'],
  usd: [_i1, '*_supply_in_profit_usd'],
  marketCap: [_i1, '*_market_cap_in_profit'],
  share: [_i1, '*_supply_in_profit_share'],
});

/**
 * @typedef {{
 *   btc: SeriesPattern1<?Bitcoin>,
 *   usd: SeriesPattern1<?Dollars>,
 *   marketCap: SeriesPattern1<?Dollars>,
 * }} HoldersSpotValue
 */
const _HoldersSpotValue = _s({
  btc: [_i1, '*'],
  usd: [_i1, '*_usd'],
  marketCap: [_i1, 'market_cap'],
});

/**
 * @typedef {{
 *   _1mSats: SeriesPattern1<Count>,
 *   _10mSats: SeriesPattern1<Count>,
 *   _1Btc: SeriesPattern1<Count>,
 *   _10Btc: SeriesPattern1<Count>,
 *   _100Btc: SeriesPattern1<Count>,
 *   _1kBtc: SeriesPattern1<Count>,
 *   _10kBtc: SeriesPattern1<Count>,
 * }} AddressesHolding
 */
const _AddressesHolding = _s({
  _1mSats: [_i1, '*_1m_sats_address_count'],
  _10mSats: [_i1, '*_10m_sats_address_count'],
  _1Btc: [_i1, '*_1_btc_address_count'],
  _10Btc: [_i1, '*_10_btc_address_count'],
  _100Btc: [_i1, '*_100_btc_address_count'],
  _1kBtc: [_i1, '*_1k_btc_address_count'],
  _10kBtc: [_i1, '*_10k_btc_address_count'],
});

/**
 * @typedef {{
 *   count: SeriesPattern1<Count>,
 * }} ExposedCount
 */
const _ExposedCount = _s({
  count: [_i1, '*'],
});

/**
 * @typedef {{
 *   funded: SeriesPattern1<Count>,
 *   total: SeriesPattern1<Count>,
 * }} FundedTotal
 */
const _FundedTotal = _s({
  funded: [_i1, '*_funded_exposed_address_count'],
  total: [_i1, '*_total_exposed_address_count'],
});

/**
 * @typedef {{
 *   funded: SeriesPattern1<Count>,
 *   total: SeriesPattern1<Count>,
 * }} RespentCount
 */
const _RespentCount = _s({
  funded: [_i1, '*_funded_respent_address_count'],
  total: [_i1, '*_total_respent_address_count'],
});

/**
 * @typedef {{
 *   btc: SeriesPattern1<?Bitcoin>,
 *   usd: SeriesPattern1<?Dollars>,
 *   marketCap: SeriesPattern1<?Dollars>,
 *   share: SeriesPattern1<?Percent>,
 * }} PredicateSupply
 */
const _PredicateSupply = _s({
  btc: [_i1, '*_supply'],
  usd: [_i1, '*_supply_usd'],
  marketCap: [_i1, '*_market_cap'],
  share: [_i1, '*_supply_share'],
});

/**
 * @typedef {{
 *   count: SeriesPattern1<Count>,
 *   supply: PredicateSupply,
 * }} BalanceExposed
 */
const _BalanceExposed = _s({
  count: [_i1, '*_count'],
  supply: [_PredicateSupply, '*'],
});

/**
 * @typedef {{
 *   _1: PredicateSupply,
 *   _10: PredicateSupply,
 *   _100: PredicateSupply,
 *   _1k: PredicateSupply,
 *   _10k: PredicateSupply,
 *   _100k: PredicateSupply,
 *   _1m: PredicateSupply,
 * }} TopExposed
 */
const _TopExposed = _s({
  _1: [_PredicateSupply, 'top_1_*'],
  _10: [_PredicateSupply, 'top_10_*'],
  _100: [_PredicateSupply, 'top_100_*'],
  _1k: [_PredicateSupply, 'top_1k_*'],
  _10k: [_PredicateSupply, 'top_10k_*'],
  _100k: [_PredicateSupply, 'top_100k_*'],
  _1m: [_PredicateSupply, 'top_1m_*'],
});

/**
 * @typedef {{
 *   _2009: PredicateSupply,
 *   _2010: PredicateSupply,
 *   _2011: PredicateSupply,
 *   _2012: PredicateSupply,
 *   _2013: PredicateSupply,
 *   _2014: PredicateSupply,
 *   _2015: PredicateSupply,
 *   _2016: PredicateSupply,
 *   _2017: PredicateSupply,
 *   _2018: PredicateSupply,
 *   _2019: PredicateSupply,
 *   _2020: PredicateSupply,
 *   _2021: PredicateSupply,
 *   _2022: PredicateSupply,
 *   _2023: PredicateSupply,
 *   _2024: PredicateSupply,
 *   _2025: PredicateSupply,
 *   _2026: PredicateSupply,
 *   _2027: PredicateSupply,
 *   _2028: PredicateSupply,
 * }} LastSigned
 */
const _LastSigned = _s({
  _2009: [_PredicateSupply, '*_2009_exposed_address'],
  _2010: [_PredicateSupply, '*_2010_exposed_address'],
  _2011: [_PredicateSupply, '*_2011_exposed_address'],
  _2012: [_PredicateSupply, '*_2012_exposed_address'],
  _2013: [_PredicateSupply, '*_2013_exposed_address'],
  _2014: [_PredicateSupply, '*_2014_exposed_address'],
  _2015: [_PredicateSupply, '*_2015_exposed_address'],
  _2016: [_PredicateSupply, '*_2016_exposed_address'],
  _2017: [_PredicateSupply, '*_2017_exposed_address'],
  _2018: [_PredicateSupply, '*_2018_exposed_address'],
  _2019: [_PredicateSupply, '*_2019_exposed_address'],
  _2020: [_PredicateSupply, '*_2020_exposed_address'],
  _2021: [_PredicateSupply, '*_2021_exposed_address'],
  _2022: [_PredicateSupply, '*_2022_exposed_address'],
  _2023: [_PredicateSupply, '*_2023_exposed_address'],
  _2024: [_PredicateSupply, '*_2024_exposed_address'],
  _2025: [_PredicateSupply, '*_2025_exposed_address'],
  _2026: [_PredicateSupply, '*_2026_exposed_address'],
  _2027: [_PredicateSupply, '*_2027_exposed_address'],
  _2028: [_PredicateSupply, '*_2028_exposed_address'],
});

/**
 * @typedef {{
 *   funded: SeriesPattern1<Count>,
 *   total: SeriesPattern1<Count>,
 * }} ReusedCount
 */
const _ReusedCount = _s({
  funded: [_i1, '*_funded_reused_address_count'],
  total: [_i1, '*_total_reused_address_count'],
});

/**
 * @typedef {{
 *   _1h: SeriesPattern1<?Percent>,
 *   _1d: SeriesPattern1<?Percent>,
 *   _1w: SeriesPattern1<?Percent>,
 *   _1m: SeriesPattern1<?Percent>,
 *   _2m: SeriesPattern1<?Percent>,
 *   _3m: SeriesPattern1<?Percent>,
 *   _4m: SeriesPattern1<?Percent>,
 *   _5m: SeriesPattern1<?Percent>,
 *   _6m: SeriesPattern1<?Percent>,
 *   _9m: SeriesPattern1<?Percent>,
 *   _1y: SeriesPattern1<?Percent>,
 *   _18m: SeriesPattern1<?Percent>,
 *   _2y: SeriesPattern1<?Percent>,
 *   _3y: SeriesPattern1<?Percent>,
 *   _4y: SeriesPattern1<?Percent>,
 *   _5y: SeriesPattern1<?Percent>,
 *   _6y: SeriesPattern1<?Percent>,
 *   _7y: SeriesPattern1<?Percent>,
 *   _8y: SeriesPattern1<?Percent>,
 *   _10y: SeriesPattern1<?Percent>,
 *   _12y: SeriesPattern1<?Percent>,
 *   _15y: SeriesPattern1<?Percent>,
 * }} TimeUnspent
 */
const _TimeUnspent = _s({
  _1h: [_i1, '*_1h_share'],
  _1d: [_i1, '*_1d_share'],
  _1w: [_i1, '*_1w_share'],
  _1m: [_i1, '*_1m_share'],
  _2m: [_i1, '*_2m_share'],
  _3m: [_i1, '*_3m_share'],
  _4m: [_i1, '*_4m_share'],
  _5m: [_i1, '*_5m_share'],
  _6m: [_i1, '*_6m_share'],
  _9m: [_i1, '*_9m_share'],
  _1y: [_i1, '*_1y_share'],
  _18m: [_i1, '*_18m_share'],
  _2y: [_i1, '*_2y_share'],
  _3y: [_i1, '*_3y_share'],
  _4y: [_i1, '*_4y_share'],
  _5y: [_i1, '*_5y_share'],
  _6y: [_i1, '*_6y_share'],
  _7y: [_i1, '*_7y_share'],
  _8y: [_i1, '*_8y_share'],
  _10y: [_i1, '*_10y_share'],
  _12y: [_i1, '*_12y_share'],
  _15y: [_i1, '*_15y_share'],
});

/**
 * @typedef {{
 *   _1y: SeriesPattern1<?Percent>,
 *   _2y: SeriesPattern1<?Percent>,
 *   _3y: SeriesPattern1<?Percent>,
 *   _4y: SeriesPattern1<?Percent>,
 *   _5y: SeriesPattern1<?Percent>,
 *   _6y: SeriesPattern1<?Percent>,
 *   _7y: SeriesPattern1<?Percent>,
 *   _8y: SeriesPattern1<?Percent>,
 *   _10y: SeriesPattern1<?Percent>,
 *   _12y: SeriesPattern1<?Percent>,
 * }} SupplyShare
 */
const _SupplyShare = _s({
  _1y: [_i1, '*_1y_supply_share'],
  _2y: [_i1, '*_2y_supply_share'],
  _3y: [_i1, '*_3y_supply_share'],
  _4y: [_i1, '*_4y_supply_share'],
  _5y: [_i1, '*_5y_supply_share'],
  _6y: [_i1, '*_6y_supply_share'],
  _7y: [_i1, '*_7y_supply_share'],
  _8y: [_i1, '*_8y_supply_share'],
  _10y: [_i1, '*_10y_supply_share'],
  _12y: [_i1, '*_12y_supply_share'],
});

/**
 * @typedef {{
 *   avg: SeriesPattern1<?Dollars>,
 *   realizedPrice: SeriesPattern1<?Dollars>,
 * }} ByCoin
 */
const _ByCoin = _s({
  avg: [_i1, '*_cost_basis_by_coin_avg'],
  realizedPrice: [_i1, '*_realized_price'],
});

/**
 * @typedef {{
 *   byCoin: ByCoin,
 * }} CohortCostBasis
 */
const _CohortCostBasis = _s({
  byCoin: [_ByCoin, '*'],
});

/**
 * @typedef {{
 *   profit: SeriesPattern1<?Dollars>,
 *   loss: SeriesPattern1<?Dollars>,
 *   netPnl: SeriesPattern1<?Dollars>,
 * }} CreationUnrealized
 */
const _CreationUnrealized = _s({
  profit: [_i1, '*_unrealized_profit'],
  loss: [_i1, '*_unrealized_loss'],
  netPnl: [_i1, '*_net_unrealized_pnl'],
});

/**
 * @typedef {{
 *   btc: SeriesPattern1<?Bitcoin>,
 *   usd: SeriesPattern1<?Dollars>,
 *   marketCap: SeriesPattern1<?Dollars>,
 * }} InLoss
 */
const _InLoss = _s({
  btc: [_i1, '*_supply_in_loss'],
  usd: [_i1, '*_supply_in_loss_usd'],
  marketCap: [_i1, '*_market_cap_in_loss'],
});

/**
 * @typedef {{
 *   btc: SeriesPattern1<?Bitcoin>,
 *   usd: SeriesPattern1<?Dollars>,
 *   marketCap: SeriesPattern1<?Dollars>,
 * }} InProfit
 */
const _InProfit = _s({
  btc: [_i1, '*_supply_in_profit'],
  usd: [_i1, '*_supply_in_profit_usd'],
  marketCap: [_i1, '*_market_cap_in_profit'],
});

/**
 * @typedef {{
 *   _24h: SeriesPattern1<?Percent>,
 *   _1w: SeriesPattern1<?Percent>,
 *   _1m: SeriesPattern1<?Percent>,
 *   _1y: SeriesPattern1<?Percent>,
 * }} AddressesWindows
 */
const _AddressesWindows = _s({
  _24h: [_i1, '*_24h_percent'],
  _1w: [_i1, '*_1w_percent'],
  _1m: [_i1, '*_1m_percent'],
  _1y: [_i1, '*_1y_percent'],
});

/**
 * @typedef {{
 *   burger: SeriesPattern1<?Dollars>,
 *   burgerFloor: SeriesPattern1<?Dollars>,
 *   mooijFloor: SeriesPattern1<?Dollars>,
 *   rainbowLowestBand: SeriesPattern1<?Dollars>,
 *   sminstonFloor: SeriesPattern1<?Dollars>,
 * }} PowerLaw
 */
const _PowerLaw = _s({
  burger: [_i1, 'burger_*'],
  burgerFloor: [_i1, 'burger_*_floor'],
  mooijFloor: [_i1, 'mooij_*_floor'],
  rainbowLowestBand: [_i1, 'rainbow_lowest_band'],
  sminstonFloor: [_i1, 'sminston_*_floor'],
});

/**
 * @typedef {{
 *   sma111d: SeriesPattern1<?Dollars>,
 *   sma111dRatio: SeriesPattern1<?Multiple>,
 *   sma350d: SeriesPattern1<?Dollars>,
 *   sma350dRatio: SeriesPattern1<?Multiple>,
 *   line: SeriesPattern1<?Dollars>,
 *   top: SeriesPattern1<?Multiple>,
 * }} PiCycle
 */
const _PiCycle = _s({
  sma111d: [_i1, '*_111d'],
  sma111dRatio: [_i1, '*_111d_ratio'],
  sma350d: [_i1, '*_350d'],
  sma350dRatio: [_i1, '*_350d_ratio'],
  line: [_i1, 'pi_cycle_top_line'],
  top: [_i1, 'pi_cycle_top'],
});

/**
 * @typedef {{
 *   value: SeriesPattern1<?Dollars>,
 *   ratio: SeriesPattern1<?Multiple>,
 *   mayerMultiple: SeriesPattern1<?Multiple>,
 * }} MarketPriceWithRatio
 */
const _MarketPriceWithRatio = _s({
  value: [_i1, '*'],
  ratio: [_i1, '*_ratio'],
  mayerMultiple: [_i1, 'mayer_multiple'],
});

/**
 * @typedef {{
 *   value: SeriesPattern1<?Dollars>,
 *   ratio: SeriesPattern1<?Multiple>,
 * }} PriceWithRatio
 */
const _PriceWithRatio = _s({
  value: [_i1, '*'],
  ratio: [_i1, '*_ratio'],
});

/**
 * @typedef {{
 *   avg: PriceWithRatio,
 *   capitalizedPrice: SeriesPattern1<?Dollars>,
 *   p5: SeriesPattern1<?Dollars>,
 *   p10: SeriesPattern1<?Dollars>,
 *   p15: SeriesPattern1<?Dollars>,
 *   p20: SeriesPattern1<?Dollars>,
 *   p25: SeriesPattern1<?Dollars>,
 *   p30: SeriesPattern1<?Dollars>,
 *   p35: SeriesPattern1<?Dollars>,
 *   p40: SeriesPattern1<?Dollars>,
 *   p45: SeriesPattern1<?Dollars>,
 *   median: SeriesPattern1<?Dollars>,
 *   p55: SeriesPattern1<?Dollars>,
 *   p60: SeriesPattern1<?Dollars>,
 *   p65: SeriesPattern1<?Dollars>,
 *   p70: SeriesPattern1<?Dollars>,
 *   p75: SeriesPattern1<?Dollars>,
 *   p80: SeriesPattern1<?Dollars>,
 *   p85: SeriesPattern1<?Dollars>,
 *   p90: SeriesPattern1<?Dollars>,
 *   p95: SeriesPattern1<?Dollars>,
 *   medianCapitalizedPrice: SeriesPattern1<?Dollars>,
 * }} CostBasisByDollar
 */
const _CostBasisByDollar = _s({
  avg: [_PriceWithRatio, '*_cost_basis_by_dollar_avg'],
  capitalizedPrice: [_i1, '*_capitalized_price'],
  p5: [_i1, '*_cost_basis_by_dollar_p5'],
  p10: [_i1, '*_cost_basis_by_dollar_p10'],
  p15: [_i1, '*_cost_basis_by_dollar_p15'],
  p20: [_i1, '*_cost_basis_by_dollar_p20'],
  p25: [_i1, '*_cost_basis_by_dollar_p25'],
  p30: [_i1, '*_cost_basis_by_dollar_p30'],
  p35: [_i1, '*_cost_basis_by_dollar_p35'],
  p40: [_i1, '*_cost_basis_by_dollar_p40'],
  p45: [_i1, '*_cost_basis_by_dollar_p45'],
  median: [_i1, '*_cost_basis_by_dollar_median'],
  p55: [_i1, '*_cost_basis_by_dollar_p55'],
  p60: [_i1, '*_cost_basis_by_dollar_p60'],
  p65: [_i1, '*_cost_basis_by_dollar_p65'],
  p70: [_i1, '*_cost_basis_by_dollar_p70'],
  p75: [_i1, '*_cost_basis_by_dollar_p75'],
  p80: [_i1, '*_cost_basis_by_dollar_p80'],
  p85: [_i1, '*_cost_basis_by_dollar_p85'],
  p90: [_i1, '*_cost_basis_by_dollar_p90'],
  p95: [_i1, '*_cost_basis_by_dollar_p95'],
  medianCapitalizedPrice: [_i1, '*_median_capitalized_price'],
});

/**
 * @typedef {{
 *   byCoin: CostBasisByCoin,
 *   byDollar: CostBasisByDollar,
 *   supplyDensity: Density,
 *   capitalDensity: Density,
 * }} CostBasis
 */
const _CostBasis = _s({
  byCoin: [_CostBasisByCoin, '*'],
  byDollar: [_CostBasisByDollar, '*'],
  supplyDensity: [_Density, '*_supply_density'],
  capitalDensity: [_Density, '*_capital_density'],
});

/**
 * @typedef {{
 *   byCoin: CostBasisByCoin,
 *   byDollar: CostBasisByDollar,
 *   min: SeriesPattern1<?Dollars>,
 *   max: SeriesPattern1<?Dollars>,
 *   supplyDensity: Density,
 *   capitalDensity: Density,
 * }} HoldersCostBasis
 */
const _HoldersCostBasis = _s({
  byCoin: [_CostBasisByCoin, '*'],
  byDollar: [_CostBasisByDollar, '*'],
  min: [_i1, '*_cost_basis_min'],
  max: [_i1, '*_cost_basis_max'],
  supplyDensity: [_Density, '*_supply_density'],
  capitalDensity: [_Density, '*_capital_density'],
});

/**
 * @template A
 * @typedef {{
 *   _1w: PriceWithRatio,
 *   _8d: PriceWithRatio,
 *   _13d: PriceWithRatio,
 *   _21d: PriceWithRatio,
 *   _1m: PriceWithRatio,
 *   _34d: PriceWithRatio,
 *   _50d: PriceWithRatio,
 *   _55d: PriceWithRatio,
 *   _89d: PriceWithRatio,
 *   _144d: PriceWithRatio,
 *   _200d: A,
 *   _1y: PriceWithRatio,
 *   _2y: PriceWithRatio,
 *   _200w: PriceWithRatio,
 *   _4y: PriceWithRatio,
 * }} Ema
 */
/** @type {_Make} */
const _Ema = (c, b, f0) => _n(c, b, {
  _1w: [_PriceWithRatio, '*_1w'],
  _8d: [_PriceWithRatio, '*_8d'],
  _13d: [_PriceWithRatio, '*_13d'],
  _21d: [_PriceWithRatio, '*_21d'],
  _1m: [_PriceWithRatio, '*_1m'],
  _34d: [_PriceWithRatio, '*_34d'],
  _50d: [_PriceWithRatio, '*_50d'],
  _55d: [_PriceWithRatio, '*_55d'],
  _89d: [_PriceWithRatio, '*_89d'],
  _144d: [_PriceWithRatio, '*_144d'],
  _200d: [f0, '*_200d'],
  _1y: [_PriceWithRatio, '*_1y'],
  _2y: [_PriceWithRatio, '*_2y'],
  _200w: [_PriceWithRatio, '*_200w'],
  _4y: [_PriceWithRatio, '*_4y'],
});

/**
 * @typedef {{
 *   _1w: SeriesPattern1<?Dollars>,
 *   _1m: SeriesPattern1<?Dollars>,
 *   _1y: SeriesPattern1<?Dollars>,
 * }} PriceMinMax
 */
const _PriceMinMax = _s({
  _1w: [_i1, '*_1w'],
  _1m: [_i1, '*_1m'],
  _1y: [_i1, '*_1y'],
});

/**
 * @typedef {{
 *   min: PriceMinMax,
 *   max: PriceMinMax,
 * }} MarketRange
 */
const _MarketRange = _s({
  min: [_PriceMinMax, '*_min'],
  max: [_PriceMinMax, '*_max'],
});

/**
 * @typedef {{
 *   _24h: SeriesPattern1<?Percent>,
 *   _1w: SeriesPattern1<?Percent>,
 *   _1m: SeriesPattern1<?Percent>,
 *   _3m: SeriesPattern1<?Percent>,
 *   _6m: SeriesPattern1<?Percent>,
 *   _1y: SeriesPattern1<?Percent>,
 *   _2y: SeriesPattern1<?Percent>,
 *   _3y: SeriesPattern1<?Percent>,
 *   _4y: SeriesPattern1<?Percent>,
 *   _5y: SeriesPattern1<?Percent>,
 *   _6y: SeriesPattern1<?Percent>,
 *   _8y: SeriesPattern1<?Percent>,
 *   _10y: SeriesPattern1<?Percent>,
 * }} ByLookbackPeriod
 */
const _ByLookbackPeriod = _s({
  _24h: [_i1, '*_24h'],
  _1w: [_i1, '*_1w'],
  _1m: [_i1, '*_1m'],
  _3m: [_i1, '*_3m'],
  _6m: [_i1, '*_6m'],
  _1y: [_i1, '*_1y'],
  _2y: [_i1, '*_2y'],
  _3y: [_i1, '*_3y'],
  _4y: [_i1, '*_4y'],
  _5y: [_i1, '*_5y'],
  _6y: [_i1, '*_6y'],
  _8y: [_i1, '*_8y'],
  _10y: [_i1, '*_10y'],
});

/**
 * @typedef {{
 *   high: SeriesPattern1<?Dollars>,
 *   drawdown: SeriesPattern1<?Percent>,
 *   daysSince: SeriesPattern1<?Days>,
 *   daysBetweenMax: SeriesPattern1<?Days>,
 * }} Ath
 */
const _Ath = _s({
  high: [_i1, '*_ath'],
  drawdown: [_i1, '*_drawdown'],
  daysSince: [_i1, 'days_since_*_ath'],
  daysBetweenMax: [_i1, 'days_between_*_ath_max'],
});

/**
 * @typedef {{
 *   ath: Ath,
 *   returns: ByLookbackPeriod,
 *   range: MarketRange,
 *   sma: Ema<MarketPriceWithRatio>,
 *   piCycle: PiCycle,
 *   ema: Ema<PriceWithRatio>,
 *   powerLaw: PowerLaw,
 * }} Market
 */
const _Market = _s({
  ath: [_Ath, '*'],
  returns: [_ByLookbackPeriod, '*_return'],
  range: [_MarketRange, '*'],
  sma: [(c, b) => _Ema(c, b, _MarketPriceWithRatio), '*_sma'],
  piCycle: [_PiCycle, '*_sma'],
  ema: [(c, b) => _Ema(c, b, _PriceWithRatio), '*_ema'],
  powerLaw: [_PowerLaw, 'power_law'],
});

/**
 * @typedef {{
 *   supply: SeriesPattern1<?Bitcoin>,
 *   count: SeriesPattern1<Count>,
 * }} UtxoSetSeries
 */
const _UtxoSetSeries = _s({
  supply: [_i1, '*'],
  count: [_i1, 'utxo_count'],
});

/**
 * @typedef {{
 *   btc: SeriesPattern1<?Bitcoin>,
 *   usd: SeriesPattern1<?Dollars>,
 *   marketCap: SeriesPattern1<?Dollars>,
 * }} SpotValue
 */
const _SpotValue = _s({
  btc: [_i1, '*_supply'],
  usd: [_i1, '*_supply_usd'],
  marketCap: [_i1, '*_market_cap'],
});

/**
 * @typedef {{
 *   vaulted: SpotValue,
 *   hodledOrLost: SpotValue,
 *   active: SpotValue,
 * }} CointimeSupply
 */
const _CointimeSupply = _s({
  vaulted: [_SpotValue, '*'],
  hodledOrLost: [_SpotValue, 'hodled_or_lost'],
  active: [_SpotValue, 'active'],
});

/**
 * @typedef {{
 *   supply: SpotValue,
 * }} Side
 */
const _Side = _s({
  supply: [_SpotValue, '*'],
});

/**
 * @typedef {{
 *   spendingRate: SeriesPattern1<?PerDay>,
 *   spendingExposure: SeriesPattern1<?Float>,
 *   mobility: SeriesPattern1<?Ratio>,
 *   mobile: Side,
 *   immobile: Side,
 * }} Range
 */
const _Range = _s({
  spendingRate: [_i1, '*_spending_rate'],
  spendingExposure: [_i1, '*_spending_exposure'],
  mobility: [_i1, '*_mobility'],
  mobile: [_Side, '*_mobile'],
  immobile: [_Side, '*_immobile'],
});

/**
 * @typedef {{
 *   total: SpotValue,
 *   share: SeriesPattern1<?Percent>,
 * }} BandSupply
 */
const _BandSupply = _s({
  total: [_SpotValue, '*'],
  share: [_i1, '*_supply_share'],
});

/**
 * @typedef {{
 *   supply: BandSupply,
 *   capital: BandCapital,
 * }} Band
 */
const _Band = _s({
  supply: [_BandSupply, '*'],
  capital: [_BandCapital, '*'],
});

/**
 * @typedef {{
 *   profitOver1000Percent: Band,
 *   profit500To1000Percent: Band,
 *   profit300To500Percent: Band,
 *   profit200To300Percent: Band,
 *   profit100To200Percent: Band,
 *   profit90To100Percent: Band,
 *   profit80To90Percent: Band,
 *   profit70To80Percent: Band,
 *   profit60To70Percent: Band,
 *   profit50To60Percent: Band,
 *   profit40To50Percent: Band,
 *   profit30To40Percent: Band,
 *   profit20To30Percent: Band,
 *   profit10To20Percent: Band,
 *   profit0To10Percent: Band,
 *   loss0To10Percent: Band,
 *   loss10To20Percent: Band,
 *   loss20To30Percent: Band,
 *   loss30To40Percent: Band,
 *   loss40To50Percent: Band,
 *   loss50To60Percent: Band,
 *   loss60To70Percent: Band,
 *   loss70To80Percent: Band,
 *   loss80To90Percent: Band,
 *   loss90To100Percent: Band,
 * }} ProfitabilityRange
 */
const _ProfitabilityRange = _s({
  profitOver1000Percent: [_Band, '*_profit_over_1000_percent'],
  profit500To1000Percent: [_Band, '*_profit_500_to_1000_percent'],
  profit300To500Percent: [_Band, '*_profit_300_to_500_percent'],
  profit200To300Percent: [_Band, '*_profit_200_to_300_percent'],
  profit100To200Percent: [_Band, '*_profit_100_to_200_percent'],
  profit90To100Percent: [_Band, '*_profit_90_to_100_percent'],
  profit80To90Percent: [_Band, '*_profit_80_to_90_percent'],
  profit70To80Percent: [_Band, '*_profit_70_to_80_percent'],
  profit60To70Percent: [_Band, '*_profit_60_to_70_percent'],
  profit50To60Percent: [_Band, '*_profit_50_to_60_percent'],
  profit40To50Percent: [_Band, '*_profit_40_to_50_percent'],
  profit30To40Percent: [_Band, '*_profit_30_to_40_percent'],
  profit20To30Percent: [_Band, '*_profit_20_to_30_percent'],
  profit10To20Percent: [_Band, '*_profit_10_to_20_percent'],
  profit0To10Percent: [_Band, '*_profit_0_to_10_percent'],
  loss0To10Percent: [_Band, '*_loss_0_to_10_percent'],
  loss10To20Percent: [_Band, '*_loss_10_to_20_percent'],
  loss20To30Percent: [_Band, '*_loss_20_to_30_percent'],
  loss30To40Percent: [_Band, '*_loss_30_to_40_percent'],
  loss40To50Percent: [_Band, '*_loss_40_to_50_percent'],
  loss50To60Percent: [_Band, '*_loss_50_to_60_percent'],
  loss60To70Percent: [_Band, '*_loss_60_to_70_percent'],
  loss70To80Percent: [_Band, '*_loss_70_to_80_percent'],
  loss80To90Percent: [_Band, '*_loss_80_to_90_percent'],
  loss90To100Percent: [_Band, '*_loss_90_to_100_percent'],
});

/**
 * @typedef {{
 *   all: ProfitabilityRange,
 *   sth: ProfitabilityRange,
 *   lth: ProfitabilityRange,
 * }} Profitability
 */
const _Profitability = _s({
  all: [_ProfitabilityRange, ''],
  sth: [_ProfitabilityRange, '*'],
  lth: [_ProfitabilityRange, 'lth'],
});

/**
 * @typedef {{
 *   _2009: SpotValue,
 *   _2010: SpotValue,
 *   _2011: SpotValue,
 *   _2012: SpotValue,
 *   _2013: SpotValue,
 *   _2014: SpotValue,
 *   _2015: SpotValue,
 *   _2016: SpotValue,
 *   _2017: SpotValue,
 *   _2018: SpotValue,
 *   _2019: SpotValue,
 *   _2020: SpotValue,
 *   _2021: SpotValue,
 *   _2022: SpotValue,
 *   _2023: SpotValue,
 *   _2024: SpotValue,
 *   _2025: SpotValue,
 *   _2026: SpotValue,
 *   _2027: SpotValue,
 *   _2028: SpotValue,
 * }} NeverSpent
 */
const _NeverSpent = _s({
  _2009: [_SpotValue, 'first_funded_2009_*'],
  _2010: [_SpotValue, 'first_funded_2010_*'],
  _2011: [_SpotValue, 'first_funded_2011_*'],
  _2012: [_SpotValue, 'first_funded_2012_*'],
  _2013: [_SpotValue, 'first_funded_2013_*'],
  _2014: [_SpotValue, 'first_funded_2014_*'],
  _2015: [_SpotValue, 'first_funded_2015_*'],
  _2016: [_SpotValue, 'first_funded_2016_*'],
  _2017: [_SpotValue, 'first_funded_2017_*'],
  _2018: [_SpotValue, 'first_funded_2018_*'],
  _2019: [_SpotValue, 'first_funded_2019_*'],
  _2020: [_SpotValue, 'first_funded_2020_*'],
  _2021: [_SpotValue, 'first_funded_2021_*'],
  _2022: [_SpotValue, 'first_funded_2022_*'],
  _2023: [_SpotValue, 'first_funded_2023_*'],
  _2024: [_SpotValue, 'first_funded_2024_*'],
  _2025: [_SpotValue, 'first_funded_2025_*'],
  _2026: [_SpotValue, 'first_funded_2026_*'],
  _2027: [_SpotValue, 'first_funded_2027_*'],
  _2028: [_SpotValue, 'first_funded_2028_*'],
});

/**
 * @typedef {{
 *   top1: SeriesPattern15<Count32>,
 *   top2: SeriesPattern15<Count32>,
 *   top3: SeriesPattern15<Count32>,
 *   top4: SeriesPattern15<Count32>,
 *   top5: SeriesPattern15<Count32>,
 *   top6: SeriesPattern15<Count32>,
 * }} Concentration
 */
const _Concentration = _s({
  top1: [_i15, 'top_1_*'],
  top2: [_i15, 'top_2_*'],
  top3: [_i15, 'top_3_*'],
  top4: [_i15, 'top_4_*'],
  top5: [_i15, 'top_5_*'],
  top6: [_i15, 'top_6_*'],
});

/**
 * @template A
 * @typedef {{
 *   value: SeriesPattern1<A>,
 *   atl: SeriesPattern1<A>,
 *   rebound: SeriesPattern1<?Percent>,
 * }} HashPriceValue
 */
const _HashPriceValue = _s({
  value: [_i1, '*'],
  atl: [_i1, '*_atl'],
  rebound: [_i1, '*_rebound'],
});

/**
 * @typedef {{
 *   _1w: SeriesPattern1<?Hashrate>,
 *   _1m: SeriesPattern1<?Hashrate>,
 *   _2m: SeriesPattern1<?Hashrate>,
 *   _1y: SeriesPattern1<?Hashrate>,
 * }} HashRateSma
 */
const _HashRateSma = _s({
  _1w: [_i1, '*_1w'],
  _1m: [_i1, '*_1m'],
  _2m: [_i1, '*_2m'],
  _1y: [_i1, '*_1y'],
});

/**
 * @typedef {{
 *   value: SeriesPattern1<?Hashrate>,
 *   sma: HashRateSma,
 *   ath: SeriesPattern1<?Hashrate>,
 *   drawdown: SeriesPattern1<?Percent>,
 * }} Rate
 */
const _Rate = _s({
  value: [_i1, '*'],
  sma: [_HashRateSma, '*_sma'],
  ath: [_i1, '*_ath'],
  drawdown: [_i1, '*_drawdown'],
});

/**
 * @typedef {{
 *   sats: SeriesPattern1<?SatsFract>,
 *   usd: SeriesPattern1<?Dollars>,
 * }} MiningAverageFee
 */
const _MiningAverageFee = _s({
  sats: [_i1, '*'],
  usd: [_i1, '*_usd'],
});

/**
 * @typedef {{
 *   sats: SeriesPattern1<?SatsFract>,
 *   usd: SeriesPattern1<?Dollars>,
 *   _24h: MiningAverageFee,
 *   _1w: MiningAverageFee,
 *   _1m: MiningAverageFee,
 *   _1y: MiningAverageFee,
 * }} AverageFee
 */
const _AverageFee = _s({
  sats: [_i1, '*'],
  usd: [_i1, '*_usd'],
  _24h: [_MiningAverageFee, '*_24h'],
  _1w: [_MiningAverageFee, '*_1w'],
  _1m: [_MiningAverageFee, '*_1m'],
  _1y: [_MiningAverageFee, '*_1y'],
});

/**
 * @typedef {{
 *   tx: SeriesPattern27<?FeeRate>,
 *   min: SeriesPattern25<?FeeRate>,
 *   max: SeriesPattern25<?FeeRate>,
 *   p10: SeriesPattern8<?FeeRate>,
 *   p25: SeriesPattern8<?FeeRate>,
 *   median: SeriesPattern8<?FeeRate>,
 *   p75: SeriesPattern8<?FeeRate>,
 *   p90: SeriesPattern8<?FeeRate>,
 * }} EffectiveFeeRate
 */
const _EffectiveFeeRate = _s({
  tx: [_i27, '*'],
  min: [_i25, '*_low_estimate'],
  max: [_i25, '*_high_estimate'],
  p10: [_i8, '*_p10'],
  p25: [_i8, '*_p25'],
  median: [_i8, '*_median'],
  p75: [_i8, '*_p75'],
  p90: [_i8, '*_p90'],
});

/**
 * @typedef {{
 *   tx: SeriesPattern27<Sats>,
 *   min: SeriesPattern2<Sats>,
 *   max: SeriesPattern2<Sats>,
 *   p10: SeriesPattern8<Sats>,
 *   p25: SeriesPattern8<Sats>,
 *   median: SeriesPattern8<Sats>,
 *   p75: SeriesPattern8<Sats>,
 *   p90: SeriesPattern8<Sats>,
 * }} Fee
 */
const _Fee = _s({
  tx: [_i27, '*'],
  min: [_i2, '*_min'],
  max: [_i2, '*_max'],
  p10: [_i8, '*_p10'],
  p25: [_i8, '*_p25'],
  median: [_i8, '*_median'],
  p75: [_i8, '*_p75'],
  p90: [_i8, '*_p90'],
});

/**
 * @typedef {{
 *   btc: SeriesPattern1<?Bitcoin>,
 *   usd: SeriesPattern1<?Dollars>,
 * }} Value
 */
const _Value = _s({
  btc: [_i1, '*'],
  usd: [_i1, '*_usd'],
});

/**
 * @template A
 */
class _AwakeEntrySupplyReleased {
  /** @deprecated Use `../supply.entrySupply.betweenP95AndP98Floors`: the same series, by their current ids. @type {A} */
  betweenP95AndP98Floors = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entrySupply.betweenP95AndP98Floors`: the same series, by their current ids. @type {Value} */
  p95ToP98 = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entrySupply.betweenP98AndP99Floors`: the same series, by their current ids. @type {A} */
  betweenP98AndP99Floors = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entrySupply.betweenP98AndP99Floors`: the same series, by their current ids. @type {Value} */
  p98ToP99 = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entrySupply.betweenP99AndP99_5Floors`: the same series, by their current ids. @type {A} */
  betweenP99AndP99_5Floors = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entrySupply.betweenP99AndP99_5Floors`: the same series, by their current ids. @type {Value} */
  p99ToP99_5 = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entrySupply.betweenP99_5AndP99_9Floors`: the same series, by their current ids. @type {A} */
  betweenP99_5AndP99_9Floors = /** @type {any} */ (undefined);
  /** @deprecated Use `../supply.entrySupply.betweenP99_5AndP99_9Floors`: the same series, by their current ids. @type {Value} */
  p99_5ToP99_9 = /** @type {any} */ (undefined);
  /** @deprecated Use `belowP99_9Floor`: the same series, by their current ids. @type {Value} */
  belowP99_9 = /** @type {any} */ (undefined);
}
/**
 * @template A
 * @typedef {{
 *   belowP99_9Floor: BelowP99_9Floor,
 * } & _AwakeEntrySupplyReleased<A>} AwakeEntrySupply
 */
/** @type {_Make} */
const _AwakeEntrySupply = (c, b, f0) => _n(c, b, {
  belowP99_9Floor: [_BelowP99_9Floor, '*'],
  betweenP95AndP98Floors: [f0, 'between_p95_and_p98_floors', true],
  p95ToP98: [_Value, '*_supply_p95_to_p98', true],
  betweenP98AndP99Floors: [f0, 'between_p98_and_p99_floors', true],
  p98ToP99: [_Value, '*_supply_p98_to_p99', true],
  betweenP99AndP99_5Floors: [f0, 'between_p99_and_p99_5_floors', true],
  p99ToP99_5: [_Value, '*_supply_p99_to_p99_5', true],
  betweenP99_5AndP99_9Floors: [f0, 'between_p99_5_and_p99_9_floors', true],
  p99_5ToP99_9: [_Value, '*_supply_p99_5_to_p99_9', true],
  belowP99_9: [_Value, '*_supply_below_p99_9', true],
});

/**
 * @typedef {{
 *   costBasisAboveP95FloorAboveP90: Value,
 *   costBasisAboveP95FloorBetweenP80AndP90: Value,
 *   costBasisAboveP95FloorBetweenP70AndP80: Value,
 *   costBasisAboveP95FloorBetweenP60AndP70: Value,
 *   costBasisAboveP95FloorBetweenMedianAndP60: Value,
 *   costBasisAboveP95FloorBetweenP40AndMedian: Value,
 *   costBasisAboveP95FloorBetweenP30AndP40: Value,
 *   costBasisAboveP95FloorBetweenP20AndP30: Value,
 *   costBasisAboveP95FloorBetweenP10AndP20: Value,
 *   costBasisAboveP95FloorBelowP10: Value,
 *   betweenP95AndP98Floors: Value,
 *   betweenP98AndP99Floors: Value,
 *   betweenP99AndP99_5Floors: Value,
 *   betweenP99_5AndP99_9Floors: Value,
 *   betweenP99_9AndP99_99Floors: Value,
 *   betweenP99_99AndP99_999Floors: Value,
 *   belowP99_999Floor: Value,
 *   beforeFloors: Value,
 * }} CapitalEntrySupply
 */
const _CapitalEntrySupply = _s({
  costBasisAboveP95FloorAboveP90: [_Value, '*_cost_basis_above_p95_capital_floor_above_p90'],
  costBasisAboveP95FloorBetweenP80AndP90: [_Value, '*_cost_basis_above_p95_capital_floor_between_p80_and_p90'],
  costBasisAboveP95FloorBetweenP70AndP80: [_Value, '*_cost_basis_above_p95_capital_floor_between_p70_and_p80'],
  costBasisAboveP95FloorBetweenP60AndP70: [_Value, '*_cost_basis_above_p95_capital_floor_between_p60_and_p70'],
  costBasisAboveP95FloorBetweenMedianAndP60: [_Value, '*_cost_basis_above_p95_capital_floor_between_median_and_p60'],
  costBasisAboveP95FloorBetweenP40AndMedian: [_Value, '*_cost_basis_above_p95_capital_floor_between_p40_and_median'],
  costBasisAboveP95FloorBetweenP30AndP40: [_Value, '*_cost_basis_above_p95_capital_floor_between_p30_and_p40'],
  costBasisAboveP95FloorBetweenP20AndP30: [_Value, '*_cost_basis_above_p95_capital_floor_between_p20_and_p30'],
  costBasisAboveP95FloorBetweenP10AndP20: [_Value, '*_cost_basis_above_p95_capital_floor_between_p10_and_p20'],
  costBasisAboveP95FloorBelowP10: [_Value, '*_cost_basis_above_p95_capital_floor_below_p10'],
  betweenP95AndP98Floors: [_Value, '*_between_p95_and_p98_capital_floors'],
  betweenP98AndP99Floors: [_Value, '*_between_p98_and_p99_capital_floors'],
  betweenP99AndP99_5Floors: [_Value, '*_between_p99_and_p99_5_capital_floors'],
  betweenP99_5AndP99_9Floors: [_Value, '*_between_p99_5_and_p99_9_capital_floors'],
  betweenP99_9AndP99_99Floors: [_Value, '*_between_p99_9_and_p99_99_capital_floors'],
  betweenP99_99AndP99_999Floors: [_Value, '*_between_p99_99_and_p99_999_capital_floors'],
  belowP99_999Floor: [_Value, '*_below_p99_999_capital_floor'],
  beforeFloors: [_Value, '*_before_capital_floors'],
});

/**
 * @typedef {{
 *   inProfitShareThreshold: ProfitPercentiles,
 *   inLossShareThreshold: Percentiles<?Percent>,
 *   inLossShareThresholdBlockCount: BedrockPercentiles,
 *   inLossShareDepth: SeriesPattern1<?NullableCount>,
 *   inProfitShareRank: SeriesPattern15<?Ratio>,
 *   inProfitShareLow: SeriesPattern15<?Percent>,
 *   inProfitShareLowRank: SeriesPattern15<?Ratio>,
 *   floor: Percentiles<?Dollars>,
 *   costBasisAboveP95Floor: Levels,
 *   entrySupply: CapitalEntrySupply,
 *   entryCapital: EntryLayers,
 * }} BedrockCapital
 */
const _BedrockCapital = _s({
  inProfitShareThreshold: [_ProfitPercentiles, '*_capital_in_profit_share_threshold'],
  inLossShareThreshold: [_Percentiles, '*_capital_in_loss_share_threshold'],
  inLossShareThresholdBlockCount: [_BedrockPercentiles, '*_capital_in_loss_share_threshold'],
  inLossShareDepth: [_i1, '*_capital_in_loss_share_depth'],
  inProfitShareRank: [_i15, '*_capital_in_profit_share_rank'],
  inProfitShareLow: [_i15, '*_capital_in_profit_share_low'],
  inProfitShareLowRank: [_i15, '*_capital_in_profit_share_low_rank'],
  floor: [_Percentiles, '*_capital_floor'],
  costBasisAboveP95Floor: [_Levels, '*_cost_basis_above_p95_capital_floor'],
  entrySupply: [_CapitalEntrySupply, '*_entry_supply'],
  entryCapital: [_EntryLayers, '*_entry_capital'],
});

/**
 * @typedef {{
 *   costBasisAboveP95FloorAboveP90: Value,
 *   costBasisAboveP95FloorBetweenP80AndP90: Value,
 *   costBasisAboveP95FloorBetweenP70AndP80: Value,
 *   costBasisAboveP95FloorBetweenP60AndP70: Value,
 *   costBasisAboveP95FloorBetweenMedianAndP60: Value,
 *   costBasisAboveP95FloorBetweenP40AndMedian: Value,
 *   costBasisAboveP95FloorBetweenP30AndP40: Value,
 *   costBasisAboveP95FloorBetweenP20AndP30: Value,
 *   costBasisAboveP95FloorBetweenP10AndP20: Value,
 *   costBasisAboveP95FloorBelowP10: Value,
 *   betweenP95AndP98Floors: Value,
 *   betweenP98AndP99Floors: Value,
 *   betweenP99AndP99_5Floors: Value,
 *   betweenP99_5AndP99_9Floors: Value,
 *   betweenP99_9AndP99_99Floors: Value,
 *   betweenP99_99AndP99_999Floors: Value,
 *   belowP99_999Floor: Value,
 *   beforeFloors: Value,
 * }} SupplyEntrySupply
 */
const _SupplyEntrySupply = _s({
  costBasisAboveP95FloorAboveP90: [_Value, '*_cost_basis_above_p95_supply_floor_above_p90'],
  costBasisAboveP95FloorBetweenP80AndP90: [_Value, '*_cost_basis_above_p95_supply_floor_between_p80_and_p90'],
  costBasisAboveP95FloorBetweenP70AndP80: [_Value, '*_cost_basis_above_p95_supply_floor_between_p70_and_p80'],
  costBasisAboveP95FloorBetweenP60AndP70: [_Value, '*_cost_basis_above_p95_supply_floor_between_p60_and_p70'],
  costBasisAboveP95FloorBetweenMedianAndP60: [_Value, '*_cost_basis_above_p95_supply_floor_between_median_and_p60'],
  costBasisAboveP95FloorBetweenP40AndMedian: [_Value, '*_cost_basis_above_p95_supply_floor_between_p40_and_median'],
  costBasisAboveP95FloorBetweenP30AndP40: [_Value, '*_cost_basis_above_p95_supply_floor_between_p30_and_p40'],
  costBasisAboveP95FloorBetweenP20AndP30: [_Value, '*_cost_basis_above_p95_supply_floor_between_p20_and_p30'],
  costBasisAboveP95FloorBetweenP10AndP20: [_Value, '*_cost_basis_above_p95_supply_floor_between_p10_and_p20'],
  costBasisAboveP95FloorBelowP10: [_Value, '*_cost_basis_above_p95_supply_floor_below_p10'],
  betweenP95AndP98Floors: [_Value, '*_between_p95_and_p98_supply_floors'],
  betweenP98AndP99Floors: [_Value, '*_between_p98_and_p99_supply_floors'],
  betweenP99AndP99_5Floors: [_Value, '*_between_p99_and_p99_5_supply_floors'],
  betweenP99_5AndP99_9Floors: [_Value, '*_between_p99_5_and_p99_9_supply_floors'],
  betweenP99_9AndP99_99Floors: [_Value, '*_between_p99_9_and_p99_99_supply_floors'],
  betweenP99_99AndP99_999Floors: [_Value, '*_between_p99_99_and_p99_999_supply_floors'],
  belowP99_999Floor: [_Value, '*_below_p99_999_supply_floor'],
  beforeFloors: [_Value, '*_before_supply_floors'],
});

/**
 * @typedef {{
 *   inProfitShareThreshold: ProfitPercentiles,
 *   inLossShareThreshold: Percentiles<?Percent>,
 *   inLossShareThresholdBlockCount: BedrockPercentiles,
 *   inLossShareDepth: SeriesPattern1<?NullableCount>,
 *   inProfitShareRank: SeriesPattern15<?Ratio>,
 *   inProfitShareLow: SeriesPattern15<?Percent>,
 *   inProfitShareLowRank: SeriesPattern15<?Ratio>,
 *   floor: Percentiles<?Dollars>,
 *   costBasisAboveP95Floor: Levels,
 *   entrySupply: SupplyEntrySupply,
 *   entryCapital: SupplyEntryCapital,
 * }} BedrockSupply
 */
const _BedrockSupply = _s({
  inProfitShareThreshold: [_ProfitPercentiles, '*_supply_in_profit_share_threshold'],
  inLossShareThreshold: [_Percentiles, '*_supply_in_loss_share_threshold'],
  inLossShareThresholdBlockCount: [_BedrockPercentiles, '*_supply_in_loss_share_threshold'],
  inLossShareDepth: [_i1, '*_supply_in_loss_share_depth'],
  inProfitShareRank: [_i15, '*_supply_in_profit_share_rank'],
  inProfitShareLow: [_i15, '*_supply_in_profit_share_low'],
  inProfitShareLowRank: [_i15, '*_supply_in_profit_share_low_rank'],
  floor: [_Percentiles, '*_supply_floor'],
  costBasisAboveP95Floor: [_Levels, '*_cost_basis_above_p95_supply_floor'],
  entrySupply: [_SupplyEntrySupply, '*_entry_supply'],
  entryCapital: [_SupplyEntryCapital, '*_entry_capital'],
});

/**
 * @template A
 */
class _ModeReleased {
  /** @deprecated Use `supply.inProfitShareThreshold`: the same series, by their current ids. @type {SupplyInProfitShareThreshold} */
  supplyInProfitShareThreshold = /** @type {any} */ (undefined);
  /** @deprecated Use `supply.inLossShareThreshold`: the same series, by their current ids. @type {Floor<?Percent>} */
  supplyInLossShareThreshold = /** @type {any} */ (undefined);
  /** @deprecated Use `supply.inProfitShareRank`: the same series, by their current ids. @type {SeriesPattern15<?Ratio>} */
  supplyInProfitShareRank = /** @type {any} */ (undefined);
  /** @deprecated Use `supply.floor`: the same series, by their current ids. @type {Floor<?Dollars>} */
  floor = /** @type {any} */ (undefined);
  /** @deprecated Use `supply.costBasisAboveP95Floor`: the same series, by their current ids. @type {Levels} */
  costBasisAboveP95Floor = /** @type {any} */ (undefined);
}
/**
 * @template A
 * @typedef {{
 *   supply: BedrockSupply,
 *   capital: BedrockCapital,
 *   entrySupply: AwakeEntrySupply<A>,
 *   entryCapital: AwakeEntryCapital,
 * } & _ModeReleased<A>} Mode
 */
/** @type {_Make} */
const _Mode = (c, b, f0) => _n(c, b, {
  supply: [_BedrockSupply, '*'],
  capital: [_BedrockCapital, '*'],
  entrySupply: [(c, b) => _AwakeEntrySupply(c, b, f0), '*_entry'],
  entryCapital: [_AwakeEntryCapital, '*_entry_capital'],
  supplyInProfitShareThreshold: [_SupplyInProfitShareThreshold, '*_supply_in_profit_share_threshold', true],
  supplyInLossShareThreshold: [_Floor, '*_supply_in_loss_share_threshold', true],
  supplyInProfitShareRank: [_i15, '*_supply_in_profit_share_rank', true],
  floor: [_Floor, '*_floor', true],
  costBasisAboveP95Floor: [_Levels, '*_cost_basis_above_p95_floor', true],
});

/**
 * @typedef {{
 *   awake: Mode<AwakeEntrySupplyBetweenP95AndP98Floors>,
 *   mobile: Mode<MobileEntrySupplyBetweenP95AndP98Floors>,
 *   unweighted: Mode<UnweightedEntrySupplyBetweenP95AndP98Floors>,
 *   plan: Plan,
 *   bottoms: Bottoms,
 * }} Bedrock
 */
const _Bedrock = _s({
  awake: [(c, b) => _Mode(c, b, _AwakeEntrySupplyBetweenP95AndP98Floors), '*_awake'],
  mobile: [(c, b) => _Mode(c, b, _MobileEntrySupplyBetweenP95AndP98Floors), '*_mobile'],
  unweighted: [(c, b) => _Mode(c, b, _UnweightedEntrySupplyBetweenP95AndP98Floors), '*_unweighted'],
  plan: [_Plan, '*_plan'],
  bottoms: [_Bottoms, '*'],
});

/**
 * @typedef {{
 *   _1y: Value,
 *   _2y: Value,
 *   _3y: Value,
 *   _4y: Value,
 *   _5y: Value,
 *   _6y: Value,
 *   _7y: Value,
 *   _8y: Value,
 *   _10y: Value,
 *   _12y: Value,
 * }} UnmovedSupply
 */
const _UnmovedSupply = _s({
  _1y: [_Value, '*_1y_supply'],
  _2y: [_Value, '*_2y_supply'],
  _3y: [_Value, '*_3y_supply'],
  _4y: [_Value, '*_4y_supply'],
  _5y: [_Value, '*_5y_supply'],
  _6y: [_Value, '*_6y_supply'],
  _7y: [_Value, '*_7y_supply'],
  _8y: [_Value, '*_8y_supply'],
  _10y: [_Value, '*_10y_supply'],
  _12y: [_Value, '*_12y_supply'],
});

/**
 * @typedef {{
 *   _24h: Value,
 *   _1w: Value,
 *   _1m: Value,
 *   _1y: Value,
 * }} OpReturnWindows
 */
const _OpReturnWindows = _s({
  _24h: [_Value, '*_24h'],
  _1w: [_Value, '*_1w'],
  _1m: [_Value, '*_1m'],
  _1y: [_Value, '*_1y'],
});

/**
 * @typedef {{
 *   cumulative: Value,
 *   sum: OpReturnWindows,
 *   avg: OpReturnWindows,
 * }} PoolFees
 */
const _PoolFees = _s({
  cumulative: [_Value, '*_cumulative'],
  sum: [_OpReturnWindows, '*_sum'],
  avg: [_OpReturnWindows, '*_avg'],
});

/**
 * @typedef {{
 *   cumulative: Value,
 *   sum: OpReturnWindows,
 * }} Amount
 */
const _Amount = _s({
  cumulative: [_Value, '*_cumulative'],
  sum: [_OpReturnWindows, '*_sum'],
});

/**
 * @typedef {{
 *   block: Value,
 *   cumulative: Value,
 *   sum: OpReturnWindows,
 * }} ValueFlow
 */
const _ValueFlow = _s({
  block: [_Value, '*'],
  cumulative: [_Value, '*_cumulative'],
  sum: [_OpReturnWindows, '*_sum'],
});

/**
 * @typedef {{
 *   outflow: ValueFlow,
 * }} Hidden
 */
const _Hidden = _s({
  outflow: [_ValueFlow, '*'],
});

/**
 * @typedef {{
 *   transferVolume: ValueFlow,
 * }} Activity
 */
const _Activity = _s({
  transferVolume: [_ValueFlow, '*'],
});

/**
 * @typedef {{
 *   _1y: ValueFlow,
 *   _2y: ValueFlow,
 *   _3y: ValueFlow,
 *   _4y: ValueFlow,
 *   _5y: ValueFlow,
 *   _6y: ValueFlow,
 *   _7y: ValueFlow,
 *   _8y: ValueFlow,
 *   _10y: ValueFlow,
 *   _12y: ValueFlow,
 * }} TransferVolume
 */
const _TransferVolume = _s({
  _1y: [_ValueFlow, '*_1y_transfer_volume'],
  _2y: [_ValueFlow, '*_2y_transfer_volume'],
  _3y: [_ValueFlow, '*_3y_transfer_volume'],
  _4y: [_ValueFlow, '*_4y_transfer_volume'],
  _5y: [_ValueFlow, '*_5y_transfer_volume'],
  _6y: [_ValueFlow, '*_6y_transfer_volume'],
  _7y: [_ValueFlow, '*_7y_transfer_volume'],
  _8y: [_ValueFlow, '*_8y_transfer_volume'],
  _10y: [_ValueFlow, '*_10y_transfer_volume'],
  _12y: [_ValueFlow, '*_12y_transfer_volume'],
});

/**
 * @typedef {{
 *   block: Value,
 *   cumulative: Value,
 *   sum: OpReturnWindows,
 *   inProfit: ValueFlow,
 *   inLoss: ValueFlow,
 * }} HoldersValueFlow
 */
const _HoldersValueFlow = _s({
  block: [_Value, '*'],
  cumulative: [_Value, '*_cumulative'],
  sum: [_OpReturnWindows, '*_sum'],
  inProfit: [_ValueFlow, '*_in_profit'],
  inLoss: [_ValueFlow, '*_in_loss'],
});

/**
 * @typedef {{
 *   isPatoshi: SeriesPattern25<Boolean>,
 *   supply: SpotValue,
 *   outflow: ValueFlow,
 *   lastOutflowHeight: SeriesPattern3<Height>,
 * }} Patoshi
 */
const _Patoshi = _s({
  isPatoshi: [_i25, 'is_*'],
  supply: [_SpotValue, '*'],
  outflow: [_ValueFlow, '*_outflow'],
  lastOutflowHeight: [_i3, '*_last_outflow_height'],
});

/**
 * @typedef {{
 *   cumulative: SeriesPattern1<?Percent>,
 *   _24h: SeriesPattern1<?Percent>,
 *   _1w: SeriesPattern1<?Percent>,
 *   _1m: SeriesPattern1<?Percent>,
 *   _1y: SeriesPattern1<?Percent>,
 * }} Share
 */
const _Share = _s({
  cumulative: [_i1, '*_cumulative'],
  _24h: [_i1, '*_24h'],
  _1w: [_i1, '*_1w'],
  _1m: [_i1, '*_1m'],
  _1y: [_i1, '*_1y'],
});

/**
 * @typedef {{
 *   block: Value,
 *   cumulative: Value,
 *   sum: OpReturnWindows,
 *   avg: OpReturnWindows,
 *   min: OpReturnWindows,
 *   max: OpReturnWindows,
 *   p10: OpReturnWindows,
 *   p25: OpReturnWindows,
 *   median: OpReturnWindows,
 *   p75: OpReturnWindows,
 *   p90: OpReturnWindows,
 *   perTransaction: AverageFee,
 *   share: Share,
 * }} ValueFlowStats
 */
const _ValueFlowStats = _s({
  block: [_Value, '*'],
  cumulative: [_Value, '*_cumulative'],
  sum: [_OpReturnWindows, '*_sum'],
  avg: [_OpReturnWindows, '*_avg'],
  min: [_OpReturnWindows, '*_min'],
  max: [_OpReturnWindows, '*_max'],
  p10: [_OpReturnWindows, '*_p10'],
  p25: [_OpReturnWindows, '*_p25'],
  median: [_OpReturnWindows, '*_median'],
  p75: [_OpReturnWindows, '*_p75'],
  p90: [_OpReturnWindows, '*_p90'],
  perTransaction: [_AverageFee, 'tx_fee_avg'],
  share: [_Share, 'fee_share'],
});

/**
 * @typedef {{
 *   block: Value,
 *   cumulative: Value,
 *   sum: OpReturnWindows,
 *   chainShare: Share,
 * }} FeesSeries
 */
const _FeesSeries = _s({
  block: [_Value, '*_fees'],
  cumulative: [_Value, '*_fees_cumulative'],
  sum: [_OpReturnWindows, '*_fees_sum'],
  chainShare: [_Share, '*_fee_chain_share'],
});

/**
 * @typedef {{
 *   block: Value,
 *   cumulative: Value,
 *   sum: OpReturnWindows,
 *   share: Share,
 * }} TxValue
 */
const _TxValue = _s({
  block: [_Value, '*'],
  cumulative: [_Value, '*_cumulative'],
  sum: [_OpReturnWindows, '*_sum'],
  share: [_Share, '*_share'],
});

/**
 * @typedef {{
 *   coinbase: ValueFlow,
 *   subsidy: TxValue,
 *   puellMultiple: SeriesPattern1<?Multiple>,
 *   stockToFlow: SeriesPattern1<?Float>,
 *   stockToFlowPrice: SeriesPattern1<?Dollars>,
 *   fees: ValueFlowStats,
 *   unclaimed: ValueFlow,
 * }} Rewards
 */
const _Rewards = _s({
  coinbase: [_ValueFlow, 'coinbase'],
  subsidy: [_TxValue, 'subsidy'],
  puellMultiple: [_i1, 'puell_multiple'],
  stockToFlow: [_i1, '*'],
  stockToFlowPrice: [_i1, '*_price'],
  fees: [_ValueFlowStats, 'fees'],
  unclaimed: [_ValueFlow, 'unclaimed_rewards'],
});

/**
 * @typedef {{
 *   rewards: Rewards,
 *   hashrate: Rate,
 *   hashPrice: HashPriceValue<?HashPrice>,
 *   hashValue: HashPriceValue<?HashValue>,
 * }} Mining
 */
const _Mining = _s({
  rewards: [_Rewards, 'stock_to_flow'],
  hashrate: [_Rate, 'hashrate'],
  hashPrice: [_HashPriceValue, '*_price'],
  hashValue: [_HashPriceValue, '*_value'],
});

/**
 * @typedef {{
 *   epoch: SeriesPattern1<HalvingEpoch>,
 *   blocksToHalving: SeriesPattern1<Count>,
 *   daysToHalving: SeriesPattern1<?Days>,
 * }} Halving
 */
const _Halving = _s({
  epoch: [_i1, '*_epoch'],
  blocksToHalving: [_i1, 'blocks_to_*'],
  daysToHalving: [_i1, 'days_to_*'],
});

/**
 * @typedef {{
 *   value: SeriesPattern1<?Difficulty>,
 *   hashrate: SeriesPattern1<?Hashrate>,
 *   adjustment: SeriesPattern1<?Percent>,
 *   epoch: SeriesPattern1<DifficultyEpoch>,
 *   blocksToRetarget: SeriesPattern1<Count>,
 *   daysToRetarget: SeriesPattern1<?Days>,
 * }} BlocksDifficulty
 */
const _BlocksDifficulty = _s({
  value: [_i1, '*'],
  hashrate: [_i1, '*_hashrate'],
  adjustment: [_i1, '*_adjustment'],
  epoch: [_i1, '*_epoch'],
  blocksToRetarget: [_i1, 'blocks_to_retarget'],
  daysToRetarget: [_i1, 'days_to_retarget'],
});

/**
 * @template A
 * @typedef {{
 *   _24h: SeriesPattern1<A>,
 *   _1w: SeriesPattern1<A>,
 *   _1m: SeriesPattern1<A>,
 *   _1y: SeriesPattern1<A>,
 * }} Windows
 */
const _Windows = _s({
  _24h: [_i1, '*_24h'],
  _1w: [_i1, '*_1w'],
  _1m: [_i1, '*_1m'],
  _1y: [_i1, '*_1y'],
});

/**
 * @typedef {{
 *   block: SeriesPattern9<Count>,
 *   avg: Windows<?CountFract>,
 * }} AddressCount
 */
const _AddressCount = _s({
  block: [_i9, '*'],
  avg: [_Windows, '*_avg'],
});

/**
 * @typedef {{
 *   block: SeriesPattern25<Count>,
 *   avg: Windows<?CountFract>,
 * }} AddressesAddressCount
 */
const _AddressesAddressCount = _s({
  block: [_i25, '*'],
  avg: [_Windows, '*_avg'],
});

/**
 * @typedef {{
 *   reactivated: AddressesAddressCount,
 *   sending: AddressCount,
 *   receiving: AddressCount,
 *   bidirectional: AddressCount,
 *   active: AddressCount,
 * }} AddressesActivity
 */
const _AddressesActivity = _s({
  reactivated: [_AddressesAddressCount, '*_reactivated_address_count'],
  sending: [_AddressCount, '*_sending_address_count'],
  receiving: [_AddressCount, '*_receiving_address_count'],
  bidirectional: [_AddressCount, '*_bidirectional_address_count'],
  active: [_AddressCount, '*_active_address_count'],
});

/**
 * @typedef {{
 *   block: SeriesPattern1<Count>,
 *   sum: Windows<Count>,
 * }} NewAddressCount
 */
const _NewAddressCount = _s({
  block: [_i1, '*'],
  sum: [_Windows, '*_sum'],
});

/**
 * @template A
 * @typedef {{
 *   absolute: Windows<A>,
 *   percent: AddressesWindows,
 * }} Delta
 */
const _Delta = _s({
  absolute: [_Windows, '*'],
  percent: [_AddressesWindows, '*'],
});

/**
 * @typedef {{
 *   total: SeriesPattern1<?Dollars>,
 *   realizedCap: SeriesPattern1<?Dollars>,
 *   inProfit: Part,
 *   inLoss: Part,
 *   delta: Delta<?Dollars>,
 *   share: SeriesPattern1<?Percent>,
 * }} SharedCapital
 */
const _SharedCapital = _s({
  total: [_i1, '*_capital'],
  realizedCap: [_i1, '*_realized_cap'],
  inProfit: [_Part, '*_capital_in_profit'],
  inLoss: [_Part, '*_capital_in_loss'],
  delta: [_Delta, '*_capital_delta'],
  share: [_i1, '*_capital_share'],
});

/**
 * @typedef {{
 *   total: SpotValue,
 *   inProfit: SupplyInProfit,
 *   inLoss: AllSupplyInLoss,
 *   delta: Delta<?Bitcoin>,
 *   share: SeriesPattern1<?Percent>,
 * }} SharedSupply
 */
const _SharedSupply = _s({
  total: [_SpotValue, '*'],
  inProfit: [_SupplyInProfit, '*'],
  inLoss: [_AllSupplyInLoss, '*'],
  delta: [_Delta, '*_supply_delta'],
  share: [_i1, '*_supply_share'],
});

/**
 * @typedef {{
 *   supply: SharedSupply,
 *   capital: SharedCapital,
 *   unrealized: Unrealized,
 *   costBasis: CostBasis,
 * }} WeightedCohort
 */
const _WeightedCohort = _s({
  supply: [_SharedSupply, '*'],
  capital: [_SharedCapital, '*'],
  unrealized: [_Unrealized, '*'],
  costBasis: [_CostBasis, '*'],
});

/**
 * @typedef {{
 *   mobile: WeightedCohort,
 *   immobile: Side,
 * }} CoinflowCohort
 */
const _CoinflowCohort = _s({
  mobile: [_WeightedCohort, '*_mobile'],
  immobile: [_Side, '*_immobile'],
});

/**
 * @typedef {{
 *   awake: WeightedCohort,
 *   dormant: Side,
 * }} CointimeCohort
 */
const _CointimeCohort = _s({
  awake: [_WeightedCohort, '*_awake'],
  dormant: [_Side, '*_dormant'],
});

/**
 * @template A
 * @typedef {{
 *   all: A,
 *   sth: A,
 *   lth: A,
 *   under4m: A,
 *   under6m: A,
 *   over4m: A,
 *   over6m: A,
 * }} AgeAggregate
 */
/** @type {_Make} */
const _AgeAggregate = (c, b, f0) => _n(c, b, {
  all: [f0, ''],
  sth: [f0, 'sth'],
  lth: [f0, 'lth'],
  under4m: [f0, '*_under_4m'],
  under6m: [f0, '*_under_6m'],
  over4m: [f0, '*_over_4m'],
  over6m: [f0, '*_over_6m'],
});

/**
 * @typedef {{
 *   total: SeriesPattern1<?Dollars>,
 *   realizedCap: SeriesPattern1<?Dollars>,
 *   inProfit: Part,
 *   inLoss: Part,
 *   delta: Delta<?Dollars>,
 * }} Capital
 */
const _Capital = _s({
  total: [_i1, '*'],
  realizedCap: [_i1, 'realized_cap'],
  inProfit: [_Part, '*_in_profit'],
  inLoss: [_Part, '*_in_loss'],
  delta: [_Delta, '*_delta'],
});

/**
 * @typedef {{
 *   total: HoldersSpotValue,
 *   inProfit: SupplyInProfit,
 *   inLoss: AllSupplyInLoss,
 *   delta: Delta<?Bitcoin>,
 * }} HoldersSupply
 */
const _HoldersSupply = _s({
  total: [_HoldersSpotValue, 'circulating_*'],
  inProfit: [_SupplyInProfit, ''],
  inLoss: [_AllSupplyInLoss, ''],
  delta: [_Delta, '*_delta'],
});

/**
 * @typedef {{
 *   total: Value,
 *   delta: Delta<?Bitcoin>,
 *   share: SeriesPattern1<?Percent>,
 * }} UtxosCohortSupply
 */
const _UtxosCohortSupply = _s({
  total: [_Value, '*'],
  delta: [_Delta, '*_delta'],
  share: [_i1, '*_share'],
});

/**
 * @typedef {{
 *   total: SeriesPattern1<?Dollars>,
 *   realizedCap: SeriesPattern1<?Dollars>,
 *   delta: Delta<?Dollars>,
 *   share: SeriesPattern1<?Percent>,
 * }} CapitalViews
 */
const _CapitalViews = _s({
  total: [_i1, '*_capital'],
  realizedCap: [_i1, '*_realized_cap'],
  delta: [_Delta, '*_capital_delta'],
  share: [_i1, '*_capital_share'],
});

/**
 * @typedef {{
 *   total: SpotValue,
 *   delta: Delta<?Bitcoin>,
 *   share: SeriesPattern1<?Percent>,
 * }} CohortSupply
 */
const _CohortSupply = _s({
  total: [_SpotValue, '*'],
  delta: [_Delta, '*_supply_delta'],
  share: [_i1, '*_supply_share'],
});

/**
 * @typedef {{
 *   total: SpotValue,
 *   delta: Delta<?Bitcoin>,
 *   share: SeriesPattern1<?Percent>,
 *   inProfit: InProfit,
 *   inLoss: InLoss,
 * }} CreationSupply
 */
const _CreationSupply = _s({
  total: [_SpotValue, '*'],
  delta: [_Delta, '*_supply_delta'],
  share: [_i1, '*_supply_share'],
  inProfit: [_InProfit, '*'],
  inLoss: [_InLoss, '*'],
});

/**
 * @template A, B
 * @typedef {{
 *   value: SeriesPattern1<A>,
 *   delta: Delta<B>,
 * }} WithDelta
 */
const _WithDelta = _s({
  value: [_i1, '*'],
  delta: [_Delta, '*_delta'],
});

/**
 * @typedef {{
 *   circulating: SeriesPattern1<?Bitcoin>,
 *   burned: ValueFlow,
 *   unspendableScript: Value,
 *   inflationRate: SeriesPattern1<?Percent>,
 *   unmined: SeriesPattern1<?Bitcoin>,
 *   velocity: Velocity,
 *   marketCap: WithDelta<?Dollars, ?Dollars>,
 *   nvt: SeriesPattern1<?Multiple>,
 *   nvtSignal: SeriesPattern1<?Multiple>,
 * }} Supply
 */
const _Supply = _s({
  circulating: [_i1, 'circulating_*'],
  burned: [_ValueFlow, 'burned'],
  unspendableScript: [_Value, 'unspendable_script_*'],
  inflationRate: [_i1, 'inflation_rate'],
  unmined: [_i1, 'unmined_*'],
  velocity: [_Velocity, 'velocity'],
  marketCap: [_WithDelta, 'market_cap'],
  nvt: [_i1, 'nvt'],
  nvtSignal: [_i1, 'nvt_signal'],
});

/**
 * @typedef {{
 *   count: WithDelta<Count, CountSigned>,
 * }} BalanceUtxos
 */
const _BalanceUtxos = _s({
  count: [_WithDelta, '*'],
});

/**
 * @typedef {{
 *   funded: WithDelta<Count, CountSigned>,
 *   utxos: BalanceUtxos,
 *   exposed: ExposedCount,
 * }} ZeroBalance
 */
const _ZeroBalance = _s({
  funded: [_WithDelta, '*_address_count'],
  utxos: [_BalanceUtxos, '*_utxo_count'],
  exposed: [_ExposedCount, '*_exposed_address_count'],
});

/**
 * @typedef {{
 *   total: SeriesPattern1<?Dollars>,
 *   realizedCap: SeriesPattern1<?Dollars>,
 *   delta: Delta<?Dollars>,
 *   share: SeriesPattern1<?Percent>,
 *   inProfit: SeriesPattern1<?Dollars>,
 *   inLoss: SeriesPattern1<?Dollars>,
 * }} CreationCapital
 */
const _CreationCapital = _s({
  total: [_i1, '*_capital'],
  realizedCap: [_i1, '*_realized_cap'],
  delta: [_Delta, '*_capital_delta'],
  share: [_i1, '*_capital_share'],
  inProfit: [_i1, '*_capital_in_profit'],
  inLoss: [_i1, '*_capital_in_loss'],
});

/**
 * @typedef {{
 *   total: SpotValue,
 *   delta: Delta<?Bitcoin>,
 *   share: SeriesPattern1<?Percent>,
 *   inProfit: InProfit,
 *   inLoss: InLoss,
 *   agedOut: ValueFlow,
 * }} AgeCreationSupply
 */
const _AgeCreationSupply = _s({
  total: [_SpotValue, '*'],
  delta: [_Delta, '*_supply_delta'],
  share: [_i1, '*_supply_share'],
  inProfit: [_InProfit, '*'],
  inLoss: [_InLoss, '*'],
  agedOut: [_ValueFlow, '*_aged_out_supply'],
});

/**
 * @typedef {{
 *   block: SeriesPattern1<Bytes>,
 *   cumulative: SeriesPattern1<Bytes>,
 *   sum: Windows<Bytes>,
 *   chainShare: Share,
 * }} DataBytesSeries
 */
const _DataBytesSeries = _s({
  block: [_i1, '*_bytes'],
  cumulative: [_i1, '*_bytes_cumulative'],
  sum: [_Windows, '*_bytes_sum'],
  chainShare: [_Share, '*_chain_share'],
});

/**
 * @typedef {{
 *   flag: SeriesPattern27<Boolean>,
 *   block: SeriesPattern1<Count>,
 *   cumulative: SeriesPattern1<Count>,
 *   sum: Windows<Count>,
 *   share: Share,
 *   value: TxValue,
 *   fees: FeesSeries,
 * }} Inscription
 */
const _Inscription = _s({
  flag: [_i27, 'has_*'],
  block: [_i1, '*_tx_count'],
  cumulative: [_i1, '*_tx_count_cumulative'],
  sum: [_Windows, '*_tx_count_sum'],
  share: [_Share, '*_tx_share'],
  value: [_TxValue, '*_tx_value'],
  fees: [_FeesSeries, '*'],
});

/**
 * @typedef {{
 *   tx: SeriesPattern27<VSize>,
 *   min: SeriesPattern2<VSize>,
 *   max: SeriesPattern2<VSize>,
 *   p10: SeriesPattern8<VSize>,
 *   p25: SeriesPattern8<VSize>,
 *   median: SeriesPattern8<VSize>,
 *   p75: SeriesPattern8<VSize>,
 *   p90: SeriesPattern8<VSize>,
 *   block: SeriesPattern5<VSize>,
 *   cumulative: SeriesPattern1<VSize>,
 *   sum: Windows<VSize>,
 * }} Vsize
 */
const _Vsize = _s({
  tx: [_i27, '*'],
  min: [_i2, '*_min'],
  max: [_i2, '*_max'],
  p10: [_i8, '*_p10'],
  p25: [_i8, '*_p25'],
  median: [_i8, '*_median'],
  p75: [_i8, '*_p75'],
  p90: [_i8, '*_p90'],
  block: [_i5, '*'],
  cumulative: [_i1, '*_cumulative'],
  sum: [_Windows, '*_sum'],
});

/**
 * @typedef {{
 *   flag: SeriesPattern27<Boolean>,
 *   block: SeriesPattern1<Count>,
 *   cumulative: SeriesPattern1<Count>,
 *   sum: Windows<Count>,
 *   share: Share,
 *   value: TxValue,
 * }} TransactionsFlagged
 */
const _TransactionsFlagged = _s({
  flag: [_i27, 'is_*'],
  block: [_i1, '*_tx_count'],
  cumulative: [_i1, '*_tx_count_cumulative'],
  sum: [_Windows, '*_tx_count_sum'],
  share: [_Share, '*_tx_share'],
  value: [_TxValue, '*_tx_value'],
});

/**
 * @typedef {{
 *   coinjoin: TransactionsFlagged,
 *   consolidation: TransactionsFlagged,
 *   batchPayout: TransactionsFlagged,
 * }} Patterns
 */
const _Patterns = _s({
  coinjoin: [_TransactionsFlagged, '*'],
  consolidation: [_TransactionsFlagged, 'consolidation'],
  batchPayout: [_TransactionsFlagged, 'batch_payout'],
});

/**
 * @typedef {{
 *   flag: SeriesPattern27<Boolean>,
 *   block: SeriesPattern1<Count>,
 *   cumulative: SeriesPattern1<Count>,
 *   sum: Windows<Count>,
 *   share: Share,
 *   value: TxValue,
 * }} Flagged
 */
const _Flagged = _s({
  flag: [_i27, 'has_*'],
  block: [_i1, '*_tx_count'],
  cumulative: [_i1, '*_tx_count_cumulative'],
  sum: [_Windows, '*_tx_count_sum'],
  share: [_Share, '*_tx_share'],
  value: [_TxValue, '*_tx_value'],
});

/**
 * @typedef {{
 *   annex: Flagged,
 *   sighashAll: Flagged,
 *   sighashNone: Flagged,
 *   sighashSingle: Flagged,
 *   sighashDefault: Flagged,
 *   sighashAnyoneCanPay: Flagged,
 * }} Signatures
 */
const _Signatures = _s({
  annex: [_Flagged, 'annex'],
  sighashAll: [_Flagged, '*_all'],
  sighashNone: [_Flagged, '*_none'],
  sighashSingle: [_Flagged, '*_single'],
  sighashDefault: [_Flagged, '*_default'],
  sighashAnyoneCanPay: [_Flagged, '*_anyone_can_pay'],
});

/**
 * @typedef {{
 *   p2pk: Flagged,
 *   p2pkh: Flagged,
 *   p2ms: Flagged,
 *   p2sh: Flagged,
 *   p2wpkh: Flagged,
 *   p2wsh: Flagged,
 *   p2tr: Flagged,
 *   p2a: Flagged,
 *   emptyScript: Flagged,
 *   unknownScript: Flagged,
 *   postQuantumScript: Flagged,
 *   fakePubkey: Flagged,
 *   fakeScripthash: Flagged,
 * }} TransactionsScripts
 */
const _TransactionsScripts = _s({
  p2pk: [_Flagged, 'p2pk'],
  p2pkh: [_Flagged, 'p2pkh'],
  p2ms: [_Flagged, 'p2ms'],
  p2sh: [_Flagged, 'p2sh'],
  p2wpkh: [_Flagged, 'p2wpkh'],
  p2wsh: [_Flagged, 'p2wsh'],
  p2tr: [_Flagged, 'p2tr'],
  p2a: [_Flagged, 'p2a'],
  emptyScript: [_Flagged, 'empty_*'],
  unknownScript: [_Flagged, 'unknown_*'],
  postQuantumScript: [_Flagged, 'post_quantum_*'],
  fakePubkey: [_Flagged, 'fake_pubkey'],
  fakeScripthash: [_Flagged, 'fake_scripthash'],
});

/**
 * @typedef {{
 *   block: SeriesPattern1<Count>,
 *   cumulative: SeriesPattern1<Count>,
 *   sum: Windows<Count>,
 *   share: Share,
 *   value: TxValue,
 * }} TxCount
 */
const _TxCount = _s({
  block: [_i1, '*_count'],
  cumulative: [_i1, '*_count_cumulative'],
  sum: [_Windows, '*_count_sum'],
  share: [_Share, '*_share'],
  value: [_TxValue, '*_value'],
});

/**
 * @typedef {{
 *   block: SeriesPattern1<Count>,
 *   cumulative: SeriesPattern1<Count>,
 *   sum: Windows<Count>,
 *   avg: Windows<?CountFract>,
 *   min: Windows<Count>,
 *   max: Windows<Count>,
 *   p10: Windows<Count>,
 *   p25: Windows<Count>,
 *   median: Windows<Count>,
 *   p75: Windows<Count>,
 *   p90: Windows<Count>,
 * }} InputsFlowStats
 */
const _InputsFlowStats = _s({
  block: [_i1, '*'],
  cumulative: [_i1, '*_cumulative'],
  sum: [_Windows, '*_sum'],
  avg: [_Windows, '*_avg'],
  min: [_Windows, '*_min'],
  max: [_Windows, '*_max'],
  p10: [_Windows, '*_p10'],
  p25: [_Windows, '*_p25'],
  median: [_Windows, '*_median'],
  p75: [_Windows, '*_p75'],
  p90: [_Windows, '*_p90'],
});

/**
 * @typedef {{
 *   block: SeriesPattern25<?Percent>,
 *   avg: Windows<?Percent>,
 *   min: Windows<?Percent>,
 *   max: Windows<?Percent>,
 *   p10: Windows<?Percent>,
 *   p25: Windows<?Percent>,
 *   median: Windows<?Percent>,
 *   p75: Windows<?Percent>,
 *   p90: Windows<?Percent>,
 * }} Fullness
 */
const _Fullness = _s({
  block: [_i25, '*'],
  avg: [_Windows, '*_avg'],
  min: [_Windows, '*_min'],
  max: [_Windows, '*_max'],
  p10: [_Windows, '*_p10'],
  p25: [_Windows, '*_p25'],
  median: [_Windows, '*_median'],
  p75: [_Windows, '*_p75'],
  p90: [_Windows, '*_p90'],
});

/**
 * @template A
 * @typedef {{
 *   block: SeriesPattern1<A>,
 *   cumulative: SeriesPattern1<A>,
 *   sum: Windows<A>,
 * }} Flow
 */
const _Flow = _s({
  block: [_i1, '*'],
  cumulative: [_i1, '*_cumulative'],
  sum: [_Windows, '*_sum'],
});

/**
 * @typedef {{
 *   value: SeriesPattern1<?Float>,
 *   hodlBank: SeriesPattern1<?Float>,
 *   vocdd: Flow<?DollarDaysPerCoin>,
 * }} ReserveRisk
 */
const _ReserveRisk = _s({
  value: [_i1, '*'],
  hodlBank: [_i1, 'hodl_bank'],
  vocdd: [_Flow, 'vocdd'],
});

/**
 * @typedef {{
 *   destroyed: Flow<?DollarBlocks>,
 *   created: Flow<?DollarBlocks>,
 *   stored: Flow<?DollarBlocks>,
 * }} CointimeValue
 */
const _CointimeValue = _s({
  destroyed: [_Flow, '*_destroyed'],
  created: [_Flow, '*_created'],
  stored: [_Flow, '*_stored'],
});

/**
 * @typedef {{
 *   coindaysCreated: Flow<?CoinDays>,
 *   coindaysConsumed: Flow<?CoinDays>,
 *   wakefulness: SeriesPattern1<?Ratio>,
 *   awakeToDormant: SeriesPattern1<?Multiple>,
 *   awake: Side,
 *   dormant: Side,
 * }} CointimeRange
 */
const _CointimeRange = _s({
  coindaysCreated: [_Flow, '*_coindays_created'],
  coindaysConsumed: [_Flow, '*_coindays_consumed'],
  wakefulness: [_i1, '*_wakefulness'],
  awakeToDormant: [_i1, '*_awake_to_dormant'],
  awake: [_Side, '*_awake'],
  dormant: [_Side, '*_dormant'],
});

/**
 * @typedef {{
 *   coinblocksCreated: Flow<?CoinBlocks>,
 *   coinblocksDestroyed: Flow<?CoinBlocks>,
 *   coinblocksStored: Flow<?CoinBlocks>,
 *   liveliness: SeriesPattern1<?Ratio>,
 *   vaultedness: SeriesPattern1<?Ratio>,
 *   livelinessToVaultedness: SeriesPattern1<?Multiple>,
 *   concurrentLiveliness: Windows<?Ratio>,
 * }} CointimeActivity
 */
const _CointimeActivity = _s({
  coinblocksCreated: [_Flow, '*_created'],
  coinblocksDestroyed: [_Flow, '*_destroyed'],
  coinblocksStored: [_Flow, '*_stored'],
  liveliness: [_i1, 'liveliness'],
  vaultedness: [_i1, 'vaultedness'],
  livelinessToVaultedness: [_i1, 'liveliness_to_vaultedness'],
  concurrentLiveliness: [_Windows, 'concurrent_liveliness'],
});

/**
 * @typedef {{
 *   profit: Flow<?Dollars>,
 *   loss: Flow<?Dollars>,
 *   netPnl: Flow<?Dollars>,
 *   grossPnl: Flow<?Dollars>,
 *   profitToLoss: Windows<?Multiple>,
 *   valueDestroyed: Flow<?Dollars>,
 *   peakRegret: Flow<?Dollars>,
 *   sopr: Windows<?Multiple>,
 *   sellSideRiskRatio: Windows<?Ratio>,
 * }} HoldersRealized
 */
const _HoldersRealized = _s({
  profit: [_Flow, '*_realized_profit'],
  loss: [_Flow, '*_realized_loss'],
  netPnl: [_Flow, '*_net_realized_pnl'],
  grossPnl: [_Flow, '*_gross_realized_pnl'],
  profitToLoss: [_Windows, '*_realized_profit_to_loss'],
  valueDestroyed: [_Flow, '*_value_destroyed'],
  peakRegret: [_Flow, '*_realized_peak_regret'],
  sopr: [_Windows, '*_sopr'],
  sellSideRiskRatio: [_Windows, '*_sell_side_risk_ratio'],
});

/**
 * @typedef {{
 *   _24h: SeriesPattern1<?Multiple>,
 *   _1w: SeriesPattern1<?Multiple>,
 *   _1m: SeriesPattern1<?Multiple>,
 *   _1y: SeriesPattern1<?Multiple>,
 *   valueCreated: Flow<?Dollars>,
 *   valueDestroyed: Flow<?Dollars>,
 * }} AdjustedSopr
 */
const _AdjustedSopr = _s({
  _24h: [_i1, '*_sopr_24h'],
  _1w: [_i1, '*_sopr_1w'],
  _1m: [_i1, '*_sopr_1m'],
  _1y: [_i1, '*_sopr_1y'],
  valueCreated: [_Flow, '*_value_created'],
  valueDestroyed: [_Flow, '*_value_destroyed'],
});

/**
 * @typedef {{
 *   profit: Flow<?Dollars>,
 *   loss: Flow<?Dollars>,
 *   netPnl: Flow<?Dollars>,
 *   grossPnl: Flow<?Dollars>,
 *   profitToLoss: Windows<?Multiple>,
 *   valueDestroyed: Flow<?Dollars>,
 *   peakRegret: Flow<?Dollars>,
 *   sopr: Windows<?Multiple>,
 *   sellSideRiskRatio: Windows<?Ratio>,
 *   adjustedSopr: AdjustedSopr,
 * }} AdjustedRealized
 */
const _AdjustedRealized = _s({
  profit: [_Flow, '*_realized_profit'],
  loss: [_Flow, '*_realized_loss'],
  netPnl: [_Flow, '*_net_realized_pnl'],
  grossPnl: [_Flow, '*_gross_realized_pnl'],
  profitToLoss: [_Windows, '*_realized_profit_to_loss'],
  valueDestroyed: [_Flow, '*_value_destroyed'],
  peakRegret: [_Flow, '*_realized_peak_regret'],
  sopr: [_Windows, '*_sopr'],
  sellSideRiskRatio: [_Windows, '*_sell_side_risk_ratio'],
  adjustedSopr: [_AdjustedSopr, '*_adjusted'],
});

/**
 * @typedef {{
 *   transferVolume: HoldersValueFlow,
 *   coindaysDestroyed: Flow<?CoinDays>,
 *   dormancy: Windows<?Days>,
 * }} HoldersActivity
 */
const _HoldersActivity = _s({
  transferVolume: [_HoldersValueFlow, '*_transfer_volume'],
  coindaysDestroyed: [_Flow, '*_coindays_destroyed'],
  dormancy: [_Windows, '*_dormancy'],
});

/**
 * @template A
 * @typedef {{
 *   count: A,
 *   share: Share,
 * }} EventCount
 */
/** @type {_Make} */
const _EventCount = (c, b, f0) => _n(c, b, {
  count: [f0, '*_count'],
  share: [_Share, '*_share'],
});

/**
 * @typedef {{
 *   outputs: EventCount<Flow<Count>>,
 *   inputs: EventCount<Flow<Count>>,
 *   active: EventCount<AddressesAddressCount>,
 * }} ReuseEvents
 */
const _ReuseEvents = _s({
  outputs: [(c, b) => _EventCount(c, b, _Flow), '*_output_to_exposed_address'],
  inputs: [(c, b) => _EventCount(c, b, _Flow), '*_input_from_exposed_address'],
  active: [(c, b) => _EventCount(c, b, _AddressesAddressCount), '*_active_exposed_address'],
});

/**
 * @typedef {{
 *   count: FundedTotal,
 *   supply: PredicateSupply,
 *   events: ReuseEvents,
 *   lastSigned: LastSigned,
 * }} AddressesReuse
 */
const _AddressesReuse = _s({
  count: [_FundedTotal, '*'],
  supply: [_PredicateSupply, '*_exposed_address'],
  events: [_ReuseEvents, '*'],
  lastSigned: [_LastSigned, '*_last_signed'],
});

/**
 * @typedef {{
 *   count: FundedTotal,
 *   supply: PredicateSupply,
 *   events: ReuseEvents,
 *   lastSigned: LastSigned,
 *   all: CohortSupply,
 *   inflow: ValueFlow,
 *   revealed: ValueFlow,
 *   outflow: ValueFlow,
 *   top: TopExposed,
 *   halfAddressCount: SeriesPattern1<Count>,
 *   outflowToHiddenAddress: ValueFlow,
 *   p2pkOutflowToHiddenAddress: ValueFlow,
 *   neverSpent: NeverSpent,
 * }} Reuse
 */
const _Reuse = _s({
  count: [_FundedTotal, ''],
  supply: [_PredicateSupply, '*_address'],
  events: [_ReuseEvents, ''],
  lastSigned: [_LastSigned, 'last_signed'],
  all: [_CohortSupply, '*'],
  inflow: [_ValueFlow, '*_address_inflow'],
  revealed: [_ValueFlow, '*_address_revealed'],
  outflow: [_ValueFlow, '*_address_outflow'],
  top: [_TopExposed, '*_address'],
  halfAddressCount: [_i1, '*_address_supply_half_address_count'],
  outflowToHiddenAddress: [_ValueFlow, '*_address_outflow_to_hidden_address'],
  p2pkOutflowToHiddenAddress: [_ValueFlow, 'p2pk_*_address_outflow_to_hidden_address'],
  neverSpent: [_NeverSpent, 'never_spent_*_address'],
});

/**
 * @typedef {{
 *   outputs: EventCount<Flow<Count>>,
 *   inputs: EventCount<Flow<Count>>,
 *   active: EventCount<AddressesAddressCount>,
 * }} RespentEvents
 */
const _RespentEvents = _s({
  outputs: [(c, b) => _EventCount(c, b, _Flow), '*_output_to_respent_address'],
  inputs: [(c, b) => _EventCount(c, b, _Flow), '*_input_from_respent_address'],
  active: [(c, b) => _EventCount(c, b, _AddressesAddressCount), '*_active_respent_address'],
});

/**
 * @typedef {{
 *   count: RespentCount,
 *   supply: PredicateSupply,
 *   events: RespentEvents,
 * }} Respent
 */
const _Respent = _s({
  count: [_RespentCount, '*'],
  supply: [_PredicateSupply, '*_respent_address'],
  events: [_RespentEvents, '*'],
});

/**
 * @typedef {{
 *   outputs: EventCount<Flow<Count>>,
 *   inputs: EventCount<Flow<Count>>,
 *   active: EventCount<AddressesAddressCount>,
 * }} ReusedEvents
 */
const _ReusedEvents = _s({
  outputs: [(c, b) => _EventCount(c, b, _Flow), '*_output_to_reused_address'],
  inputs: [(c, b) => _EventCount(c, b, _Flow), '*_input_from_reused_address'],
  active: [(c, b) => _EventCount(c, b, _AddressesAddressCount), '*_active_reused_address'],
});

/**
 * @typedef {{
 *   count: ReusedCount,
 *   supply: PredicateSupply,
 *   events: ReusedEvents,
 * }} AddressesReused
 */
const _AddressesReused = _s({
  count: [_ReusedCount, '*'],
  supply: [_PredicateSupply, '*_reused_address'],
  events: [_ReusedEvents, '*'],
});

/**
 * @typedef {{
 *   funded: WithDelta<Count, CountSigned>,
 *   empty: SeriesPattern1<Count>,
 *   total: SeriesPattern1<Count>,
 *   new: NewAddressCount,
 *   activity: AddressesActivity,
 *   avgBalance: Value,
 *   reused: AddressesReused,
 *   respent: Respent,
 *   exposed: AddressesReuse,
 * }} AddressSeries
 */
const _AddressSeries = _s({
  funded: [_WithDelta, '*_funded_address_count'],
  empty: [_i1, '*_empty_address_count'],
  total: [_i1, '*_total_address_count'],
  new: [_NewAddressCount, '*_new_address_count'],
  activity: [_AddressesActivity, '*'],
  avgBalance: [_Value, '*_address_balance_avg'],
  reused: [_AddressesReused, '*'],
  respent: [_Respent, '*'],
  exposed: [_AddressesReuse, '*'],
});

/**
 * @typedef {{
 *   p2pk: AddressSeries,
 *   p2pkh: AddressSeries,
 *   p2sh: AddressSeries,
 *   p2wpkh: AddressSeries,
 *   p2wsh: AddressSeries,
 *   p2tr: AddressSeries,
 * }} AddressType
 */
const _AddressType = _s({
  p2pk: [_AddressSeries, '*'],
  p2pkh: [_AddressSeries, 'p2pkh'],
  p2sh: [_AddressSeries, 'p2sh'],
  p2wpkh: [_AddressSeries, 'p2wpkh'],
  p2wsh: [_AddressSeries, 'p2wsh'],
  p2tr: [_AddressSeries, 'p2tr'],
});

/**
 * @typedef {{
 *   profit: Flow<?Dollars>,
 *   loss: Flow<?Dollars>,
 * }} Realized
 */
const _Realized = _s({
  profit: [_Flow, '*_profit'],
  loss: [_Flow, '*_loss'],
});

/**
 * @typedef {{
 *   funded: WithDelta<Count, CountSigned>,
 *   supply: CohortSupply,
 *   capital: CapitalViews,
 *   utxos: BalanceUtxos,
 *   activity: Activity,
 *   realized: Realized,
 *   exposed: BalanceExposed,
 * }} Balance
 */
const _Balance = _s({
  funded: [_WithDelta, '*_address_count'],
  supply: [_CohortSupply, '*'],
  capital: [_CapitalViews, '*'],
  utxos: [_BalanceUtxos, '*_utxo_count'],
  activity: [_Activity, '*_transfer_volume'],
  realized: [_Realized, '*_realized'],
  exposed: [_BalanceExposed, '*_exposed_address'],
});

/**
 * @typedef {{
 *   transferVolume: ValueFlow,
 *   coindaysDestroyed: Flow<?CoinDays>,
 * }} CreationActivity
 */
const _CreationActivity = _s({
  transferVolume: [_ValueFlow, '*_transfer_volume'],
  coindaysDestroyed: [_Flow, '*_coindays_destroyed'],
});

/**
 * @typedef {{
 *   _1y: Flow<?Dollars>,
 *   _2y: Flow<?Dollars>,
 *   _3y: Flow<?Dollars>,
 *   _4y: Flow<?Dollars>,
 *   _5y: Flow<?Dollars>,
 *   _6y: Flow<?Dollars>,
 *   _7y: Flow<?Dollars>,
 *   _8y: Flow<?Dollars>,
 *   _10y: Flow<?Dollars>,
 *   _12y: Flow<?Dollars>,
 * }} OverYears
 */
const _OverYears = _s({
  _1y: [_Flow, 'age_over_1y_*'],
  _2y: [_Flow, 'age_over_2y_*'],
  _3y: [_Flow, 'age_over_3y_*'],
  _4y: [_Flow, 'age_over_4y_*'],
  _5y: [_Flow, 'age_over_5y_*'],
  _6y: [_Flow, 'age_over_6y_*'],
  _7y: [_Flow, 'age_over_7y_*'],
  _8y: [_Flow, 'age_over_8y_*'],
  _10y: [_Flow, 'age_over_10y_*'],
  _12y: [_Flow, 'age_over_12y_*'],
});

/**
 * @typedef {{
 *   supply: UnmovedSupply,
 *   supplyShare: SupplyShare,
 *   transferVolume: TransferVolume,
 *   realizedProfit: OverYears,
 *   realizedLoss: OverYears,
 * }} Unmoved
 */
const _Unmoved = _s({
  supply: [_UnmovedSupply, '*'],
  supplyShare: [_SupplyShare, '*'],
  transferVolume: [_TransferVolume, '*'],
  realizedProfit: [_OverYears, 'realized_profit'],
  realizedLoss: [_OverYears, 'realized_loss'],
});

/**
 * @typedef {{
 *   profit: Flow<?Dollars>,
 *   loss: Flow<?Dollars>,
 *   netPnl: Flow<?Dollars>,
 *   valueDestroyed: Flow<?Dollars>,
 * }} CreationRealized
 */
const _CreationRealized = _s({
  profit: [_Flow, '*_realized_profit'],
  loss: [_Flow, '*_realized_loss'],
  netPnl: [_Flow, '*_net_realized_pnl'],
  valueDestroyed: [_Flow, '*_value_destroyed'],
});

/**
 * @typedef {{
 *   transferVolume: HoldersValueFlow,
 *   coindaysDestroyed: Flow<?CoinDays>,
 *   coindaysCreated: Flow<?CoinDays>,
 * }} AgeCreationActivity
 */
const _AgeCreationActivity = _s({
  transferVolume: [_HoldersValueFlow, '*_transfer_volume'],
  coindaysDestroyed: [_Flow, '*_coindays_destroyed'],
  coindaysCreated: [_Flow, '*_coindays_created'],
});

/**
 * @typedef {{
 *   count: WithDelta<Count, CountSigned>,
 *   spentCount: Flow<Count>,
 * }} CohortUtxos
 */
const _CohortUtxos = _s({
  count: [_WithDelta, '*_utxo_count'],
  spentCount: [_Flow, '*_spent_utxo_count'],
});

/**
 * @typedef {{
 *   supply: HoldersSupply,
 *   capital: Capital,
 *   utxos: CohortUtxos,
 *   activity: HoldersActivity,
 *   realized: AdjustedRealized,
 *   unrealized: Unrealized,
 *   costBasis: HoldersCostBasis,
 * }} Metrics
 */
const _Metrics = _s({
  supply: [_HoldersSupply, '*'],
  capital: [_Capital, 'capital'],
  utxos: [_CohortUtxos, ''],
  activity: [_HoldersActivity, ''],
  realized: [_AdjustedRealized, ''],
  unrealized: [_Unrealized, ''],
  costBasis: [_HoldersCostBasis, ''],
});

/**
 * @typedef {{
 *   supply: UtxosCohortSupply,
 *   utxos: CohortUtxos,
 *   outputs: Flow<Count>,
 * }} PostQuantum
 */
const _PostQuantum = _s({
  supply: [_UtxosCohortSupply, '*_supply'],
  utxos: [_CohortUtxos, '*'],
  outputs: [_Flow, '*_output_count'],
});

/**
 * @typedef {{
 *   supply: CohortSupply,
 *   capital: CapitalViews,
 *   utxos: CohortUtxos,
 *   activity: Activity,
 *   realized: Realized,
 *   costBasis: CohortCostBasis,
 * }} Cohort
 */
const _Cohort = _s({
  supply: [_CohortSupply, '*'],
  capital: [_CapitalViews, '*'],
  utxos: [_CohortUtxos, '*'],
  activity: [_Activity, '*_transfer_volume'],
  realized: [_Realized, '*_realized'],
  costBasis: [_CohortCostBasis, '*'],
});

/**
 * @typedef {{
 *   p2pk: Cohort,
 *   p2pkh: Cohort,
 *   p2ms: Cohort,
 *   p2sh: Cohort,
 *   p2wpkh: Cohort,
 *   p2wsh: Cohort,
 *   p2tr: Cohort,
 *   p2a: Cohort,
 *   emptyScript: Cohort,
 *   unknownScript: Cohort,
 * }} UtxosSpendableTypeSeries
 */
const _UtxosSpendableTypeSeries = _s({
  p2pk: [_Cohort, 'p2pk'],
  p2pkh: [_Cohort, 'p2pkh'],
  p2ms: [_Cohort, 'p2ms'],
  p2sh: [_Cohort, 'p2sh'],
  p2wpkh: [_Cohort, 'p2wpkh'],
  p2wsh: [_Cohort, 'p2wsh'],
  p2tr: [_Cohort, 'p2tr'],
  p2a: [_Cohort, 'p2a'],
  emptyScript: [_Cohort, 'empty_*'],
  unknownScript: [_Cohort, 'unknown_*'],
});

/**
 * @typedef {{
 *   utxos: CohortUtxos,
 * }} Zero
 */
const _Zero = _s({
  utxos: [_CohortUtxos, '*'],
});

/**
 * @template A, B
 * @typedef {{
 *   _0Sats: A,
 *   _1To10Sats: B,
 *   _10To100Sats: B,
 *   _100To1kSats: B,
 *   _1kTo10kSats: B,
 *   _10kTo100kSats: B,
 *   _100kTo1mSats: B,
 *   _1mTo10mSats: B,
 *   _10mTo100mSats: B,
 *   _1To10Btc: B,
 *   _10To100Btc: B,
 *   _100To1kBtc: B,
 *   _1kTo10kBtc: B,
 *   _10kTo100kBtc: B,
 *   over100kBtc: B,
 * }} AmountRange
 */
/** @type {_Make} */
const _AmountRange = (c, b, f0, f1) => _n(c, b, {
  _0Sats: [f0, '*_0_sats'],
  _1To10Sats: [f1, '*_1_to_10_sats'],
  _10To100Sats: [f1, '*_10_to_100_sats'],
  _100To1kSats: [f1, '*_100_to_1k_sats'],
  _1kTo10kSats: [f1, '*_1k_to_10k_sats'],
  _10kTo100kSats: [f1, '*_10k_to_100k_sats'],
  _100kTo1mSats: [f1, '*_100k_to_1m_sats'],
  _1mTo10mSats: [f1, '*_1m_to_10m_sats'],
  _10mTo100mSats: [f1, '*_10m_to_100m_sats'],
  _1To10Btc: [f1, '*_1_to_10_btc'],
  _10To100Btc: [f1, '*_10_to_100_btc'],
  _100To1kBtc: [f1, '*_100_to_1k_btc'],
  _1kTo10kBtc: [f1, '*_1k_to_10k_btc'],
  _10kTo100kBtc: [f1, '*_10k_to_100k_btc'],
  over100kBtc: [f1, '*_over_100k_btc'],
});

/**
 * @typedef {{
 *   amounts: AmountRange<Zero, Cohort>,
 *   types: UtxosSpendableTypeSeries,
 *   postQuantumScript: PostQuantum,
 *   amountGini: SeriesPattern15<?Float>,
 * }} Utxos
 */
const _Utxos = _s({
  amounts: [(c, b) => _AmountRange(c, b, _Zero, _Cohort), '*'],
  types: [_UtxosSpendableTypeSeries, 'script'],
  postQuantumScript: [_PostQuantum, 'post_quantum_script'],
  amountGini: [_i15, 'utxo_*_gini'],
});

/**
 * @template A, B, C, D, E, F
 * @typedef {{
 *   supply: A,
 *   capital: B,
 *   utxos: CohortUtxos,
 *   activity: C,
 *   realized: D,
 *   unrealized: E,
 *   costBasis: F,
 * }} CreationCohort
 */
/** @type {_Make} */
const _CreationCohort = (c, b, f0, f1, f2, f3, f4, f5) => _n(c, b, {
  supply: [f0, '*'],
  capital: [f1, '*'],
  utxos: [_CohortUtxos, '*'],
  activity: [f2, '*'],
  realized: [f3, '*'],
  unrealized: [f4, '*'],
  costBasis: [f5, '*'],
});

/**
 * @typedef {{
 *   discount: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   premium: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 * }} Entry
 */
const _Entry = _s({
  discount: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_discount'],
  premium: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_premium'],
});

/**
 * @typedef {{
 *   all: Metrics,
 *   sth: CreationCohort<SharedSupply, SharedCapital, HoldersActivity, AdjustedRealized, Unrealized, HoldersCostBasis>,
 *   lth: CreationCohort<SharedSupply, SharedCapital, HoldersActivity, HoldersRealized, Unrealized, HoldersCostBasis>,
 *   under4m: CreationCohort<SharedSupply, SharedCapital, HoldersActivity, AdjustedRealized, Unrealized, HoldersCostBasis>,
 *   under6m: CreationCohort<SharedSupply, SharedCapital, HoldersActivity, AdjustedRealized, Unrealized, HoldersCostBasis>,
 *   over4m: CreationCohort<SharedSupply, SharedCapital, HoldersActivity, HoldersRealized, Unrealized, HoldersCostBasis>,
 *   over6m: CreationCohort<SharedSupply, SharedCapital, HoldersActivity, HoldersRealized, Unrealized, HoldersCostBasis>,
 *   mvrvZ: SeriesPattern15<?Float>,
 *   sellerExhaustion: SeriesPattern15<?Float>,
 *   realizedToMarketCap: RealizedToMarketCap,
 * }} Holders
 */
const _Holders = _s({
  all: [_Metrics, 'supply'],
  sth: [(c, b) => _CreationCohort(c, b, _SharedSupply, _SharedCapital, _HoldersActivity, _AdjustedRealized, _Unrealized, _HoldersCostBasis), 'sth'],
  lth: [(c, b) => _CreationCohort(c, b, _SharedSupply, _SharedCapital, _HoldersActivity, _HoldersRealized, _Unrealized, _HoldersCostBasis), 'lth'],
  under4m: [(c, b) => _CreationCohort(c, b, _SharedSupply, _SharedCapital, _HoldersActivity, _AdjustedRealized, _Unrealized, _HoldersCostBasis), '*_under_4m'],
  under6m: [(c, b) => _CreationCohort(c, b, _SharedSupply, _SharedCapital, _HoldersActivity, _AdjustedRealized, _Unrealized, _HoldersCostBasis), '*_under_6m'],
  over4m: [(c, b) => _CreationCohort(c, b, _SharedSupply, _SharedCapital, _HoldersActivity, _HoldersRealized, _Unrealized, _HoldersCostBasis), '*_over_4m'],
  over6m: [(c, b) => _CreationCohort(c, b, _SharedSupply, _SharedCapital, _HoldersActivity, _HoldersRealized, _Unrealized, _HoldersCostBasis), '*_over_6m'],
  mvrvZ: [_i15, 'mvrv_z'],
  sellerExhaustion: [_i15, 'seller_exhaustion'],
  realizedToMarketCap: [_RealizedToMarketCap, 'to_market_cap'],
});

/**
 * @typedef {{
 *   _2009: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2010: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2011: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2012: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2013: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2014: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2015: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2016: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2017: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2018: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2019: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2020: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2021: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2022: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2023: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2024: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2025: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2026: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2027: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2028: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 * }} Vintage
 */
const _Vintage = _s({
  _2009: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2009'],
  _2010: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2010'],
  _2011: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2011'],
  _2012: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2012'],
  _2013: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2013'],
  _2014: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2014'],
  _2015: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2015'],
  _2016: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2016'],
  _2017: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2017'],
  _2018: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2018'],
  _2019: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2019'],
  _2020: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2020'],
  _2021: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2021'],
  _2022: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2022'],
  _2023: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2023'],
  _2024: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2024'],
  _2025: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2025'],
  _2026: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2026'],
  _2027: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2027'],
  _2028: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2028'],
});

/**
 * @typedef {{
 *   _0: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _1: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _2: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _3: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _4: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 *   _5: CreationCohort<CreationSupply, CreationCapital, CreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>,
 * }} ByHalvingEpoch
 */
const _ByHalvingEpoch = _s({
  _0: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_0'],
  _1: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_1'],
  _2: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_2'],
  _3: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_3'],
  _4: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_4'],
  _5: [(c, b) => _CreationCohort(c, b, _CreationSupply, _CreationCapital, _CreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis), '*_5'],
});

/**
 * @template A
 * @typedef {{
 *   under1h: A,
 *   _1hTo1d: A,
 *   _1dTo1w: A,
 *   _1wTo1m: A,
 *   _1mTo2m: A,
 *   _2mTo3m: A,
 *   _3mTo4m: A,
 *   _4mTo5m: A,
 *   _5mTo6m: A,
 *   _6mTo9m: A,
 *   _9mTo1y: A,
 *   _1yTo18m: A,
 *   _18mTo2y: A,
 *   _2yTo3y: A,
 *   _3yTo4y: A,
 *   _4yTo5y: A,
 *   _5yTo6y: A,
 *   _6yTo7y: A,
 *   _7yTo8y: A,
 *   _8yTo10y: A,
 *   _10yTo12y: A,
 *   _12yTo15y: A,
 *   over15y: A,
 * }} AgeRange
 */
/** @type {_Make} */
const _AgeRange = (c, b, f0) => _n(c, b, {
  under1h: [f0, '*_under_1h'],
  _1hTo1d: [f0, '*_1h_to_1d'],
  _1dTo1w: [f0, '*_1d_to_1w'],
  _1wTo1m: [f0, '*_1w_to_1m'],
  _1mTo2m: [f0, '*_1m_to_2m'],
  _2mTo3m: [f0, '*_2m_to_3m'],
  _3mTo4m: [f0, '*_3m_to_4m'],
  _4mTo5m: [f0, '*_4m_to_5m'],
  _5mTo6m: [f0, '*_5m_to_6m'],
  _6mTo9m: [f0, '*_6m_to_9m'],
  _9mTo1y: [f0, '*_9m_to_1y'],
  _1yTo18m: [f0, '*_1y_to_18m'],
  _18mTo2y: [f0, '*_18m_to_2y'],
  _2yTo3y: [f0, '*_2y_to_3y'],
  _3yTo4y: [f0, '*_3y_to_4y'],
  _4yTo5y: [f0, '*_4y_to_5y'],
  _5yTo6y: [f0, '*_5y_to_6y'],
  _6yTo7y: [f0, '*_6y_to_7y'],
  _7yTo8y: [f0, '*_7y_to_8y'],
  _8yTo10y: [f0, '*_8y_to_10y'],
  _10yTo12y: [f0, '*_10y_to_12y'],
  _12yTo15y: [f0, '*_12y_to_15y'],
  over15y: [f0, '*_over_15y'],
});

/**
 * @typedef {{
 *   ageRanges: AgeRange<Range>,
 *   cohorts: AgeAggregate<CoinflowCohort>,
 * }} Coinflow
 */
const _Coinflow = _s({
  ageRanges: [(c, b) => _AgeRange(c, b, _Range), '*'],
  cohorts: [(c, b) => _AgeAggregate(c, b, _CoinflowCohort), '*'],
});

/**
 * @typedef {{
 *   activity: CointimeActivity,
 *   ageRanges: AgeRange<CointimeRange>,
 *   cohorts: AgeAggregate<CointimeCohort>,
 *   supply: CointimeSupply,
 *   value: CointimeValue,
 *   caps: Caps,
 *   prices: Prices,
 *   adjusted: Adjusted,
 *   reserveRisk: ReserveRisk,
 * }} Cointime
 */
const _Cointime = _s({
  activity: [_CointimeActivity, 'coinblocks'],
  ageRanges: [(c, b) => _AgeRange(c, b, _CointimeRange), '*'],
  cohorts: [(c, b) => _AgeAggregate(c, b, _CointimeCohort), '*'],
  supply: [_CointimeSupply, 'vaulted'],
  value: [_CointimeValue, 'cointime_value'],
  caps: [_Caps, 'cap'],
  prices: [_Prices, 'price'],
  adjusted: [_Adjusted, 'cointime_adjusted'],
  reserveRisk: [_ReserveRisk, 'reserve_risk'],
});

/**
 * @typedef {{
 *   ranges: AgeRange<CreationCohort<AgeCreationSupply, CreationCapital, AgeCreationActivity, CreationRealized, CreationUnrealized, CohortCostBasis>>,
 *   unmoved: Unmoved,
 *   unspent: TimeUnspent,
 *   rhodlRatio: SeriesPattern1<?Ratio>,
 *   halvingEpochs: ByHalvingEpoch,
 *   vintages: Vintage,
 * }} Age
 */
const _Age = _s({
  ranges: [(c, b) => _AgeRange(c, b, (c, b) => _CreationCohort(c, b, _AgeCreationSupply, _CreationCapital, _AgeCreationActivity, _CreationRealized, _CreationUnrealized, _CohortCostBasis)), '*'],
  unmoved: [_Unmoved, '*_over'],
  unspent: [_TimeUnspent, 'received_unspent_after'],
  rhodlRatio: [_i1, 'rhodl_ratio'],
  halvingEpochs: [_ByHalvingEpoch, 'halving_epoch'],
  vintages: [_Vintage, 'vintage'],
});

/**
 * @typedef {{
 *   taggedBlockCount: Flow<Count>,
 * }} StratumV2
 */
const _StratumV2 = _s({
  taggedBlockCount: [_Flow, '*'],
});

/**
 * @typedef {{
 *   outputCount: Flow<Count>,
 * }} OutputCount
 */
const _OutputCount = _s({
  outputCount: [_Flow, '*'],
});

/**
 * @typedef {{
 *   count: ReusedCount,
 *   supply: PredicateSupply,
 *   events: ReusedEvents,
 *   direct: OutputCount,
 * }} Reused
 */
const _Reused = _s({
  count: [_ReusedCount, ''],
  supply: [_PredicateSupply, 'reused_*'],
  events: [_ReusedEvents, ''],
  direct: [_OutputCount, 'output_back_to_input_*_count'],
});

/**
 * @typedef {{
 *   funded: WithDelta<Count, CountSigned>,
 *   empty: SeriesPattern1<Count>,
 *   total: SeriesPattern1<Count>,
 *   new: NewAddressCount,
 *   activity: AddressesActivity,
 *   avgBalance: Value,
 *   reused: Reused,
 *   respent: Respent,
 *   exposed: Reuse,
 *   supply: CohortSupply,
 *   capital: CapitalViews,
 *   types: AddressType,
 *   hidden: Hidden,
 *   balances: AmountRange<ZeroBalance, Balance>,
 *   holding: AddressesHolding,
 * }} Addresses
 */
const _Addresses = _s({
  funded: [_WithDelta, 'funded_*_count'],
  empty: [_i1, 'empty_*_count'],
  total: [_i1, 'total_*_count'],
  new: [_NewAddressCount, 'new_*_count'],
  activity: [_AddressesActivity, ''],
  avgBalance: [_Value, '*_balance_avg'],
  reused: [_Reused, '*'],
  respent: [_Respent, ''],
  exposed: [_Reuse, 'exposed'],
  supply: [_CohortSupply, '*'],
  capital: [_CapitalViews, '*'],
  types: [_AddressType, 'p2pk'],
  hidden: [_Hidden, 'hidden_*_outflow'],
  balances: [(c, b) => _AmountRange(c, b, _ZeroBalance, _Balance), 'balance'],
  holding: [_AddressesHolding, 'balance_over'],
});

/**
 * @typedef {{
 *   over42Bytes: OutputCount,
 *   over520Bytes: OutputCount,
 *   over10kBytes: OutputCount,
 * }} Sizes
 */
const _Sizes = _s({
  over42Bytes: [_OutputCount, '*_42_bytes_output_count'],
  over520Bytes: [_OutputCount, '*_520_bytes_output_count'],
  over10kBytes: [_OutputCount, '*_10k_bytes_output_count'],
});

/**
 * @typedef {{
 *   outputCount: Flow<Count>,
 *   dataBytes: DataBytesSeries,
 *   txCount: Flow<Count>,
 *   txShare: Share,
 *   txVsize: Flow<VSize>,
 *   fees: FeesSeries,
 * }} Bucket
 */
const _Bucket = _s({
  outputCount: [_Flow, '*_output_count'],
  dataBytes: [_DataBytesSeries, '*_data'],
  txCount: [_Flow, '*_tx_count'],
  txShare: [_Share, '*_tx_share'],
  txVsize: [_Flow, '*_tx_vsize'],
  fees: [_FeesSeries, '*'],
});

/**
 */
class _PolicyReleased {
  /** @deprecated Use `withinPreV30RelayLimits`: the same series, by their current ids. @type {Bucket} */
  preV30Standard = /** @type {any} */ (undefined);
  /** @deprecated Use `beyondPreV30RelayLimits`: the same series, by their current ids. @type {Bucket} */
  preV30Nonstandard = /** @type {any} */ (undefined);
}
/**
 * @typedef {{
 *   withinPreV30RelayLimits: Bucket,
 *   beyondPreV30RelayLimits: Bucket,
 *   oversized: Bucket,
 *   multiple: Bucket,
 * } & _PolicyReleased} Policy
 */
const _Policy = _s({
  withinPreV30RelayLimits: [_Bucket, '*_within_pre_v30_relay_limits'],
  beyondPreV30RelayLimits: [_Bucket, '*_beyond_pre_v30_relay_limits'],
  oversized: [_Bucket, '*_oversized'],
  multiple: [_Bucket, '*_multiple'],
  preV30Standard: [_Bucket, '*_pre_v30_standard', true],
  preV30Nonstandard: [_Bucket, '*_pre_v30_nonstandard', true],
});

/**
 * @typedef {{
 *   runes: Bucket,
 *   witnessCommitment: Bucket,
 *   veriblock: Bucket,
 *   omni: Bucket,
 *   stacks: Bucket,
 *   blockstack: Bucket,
 *   colu: Bucket,
 *   openAssets: Bucket,
 *   komodo: Bucket,
 *   coinspark: Bucket,
 *   poet: Bucket,
 *   docproof: Bucket,
 *   factom: Bucket,
 *   eternityWall: Bucket,
 *   bitproof: Bucket,
 *   ascribe: Bucket,
 *   stampery: Bucket,
 *   bip47: Bucket,
 *   bareHash: Bucket,
 *   text: Bucket,
 *   empty: Bucket,
 *   unknown: Bucket,
 * }} ByKind
 */
const _ByKind = _s({
  runes: [_Bucket, '*_runes'],
  witnessCommitment: [_Bucket, '*_witness_commitment'],
  veriblock: [_Bucket, '*_veriblock'],
  omni: [_Bucket, '*_omni'],
  stacks: [_Bucket, '*_stacks'],
  blockstack: [_Bucket, '*_blockstack'],
  colu: [_Bucket, '*_colu'],
  openAssets: [_Bucket, '*_open_assets'],
  komodo: [_Bucket, '*_komodo'],
  coinspark: [_Bucket, '*_coinspark'],
  poet: [_Bucket, '*_poet'],
  docproof: [_Bucket, '*_docproof'],
  factom: [_Bucket, '*_factom'],
  eternityWall: [_Bucket, '*_eternity_wall'],
  bitproof: [_Bucket, '*_bitproof'],
  ascribe: [_Bucket, '*_ascribe'],
  stampery: [_Bucket, '*_stampery'],
  bip47: [_Bucket, '*_bip47'],
  bareHash: [_Bucket, '*_bare_hash'],
  text: [_Bucket, '*_text'],
  empty: [_Bucket, '*_empty'],
  unknown: [_Bucket, '*_unknown'],
});

/**
 * @typedef {{
 *   flag: SeriesPattern27<Boolean>,
 *   outputCount: Flow<Count>,
 *   dataBytes: DataBytesSeries,
 *   txCount: Flow<Count>,
 *   txShare: Share,
 *   txVsize: Flow<VSize>,
 *   fees: FeesSeries,
 *   protocols: ByKind,
 *   policies: Policy,
 *   sizes: Sizes,
 * }} OpReturn
 */
const _OpReturn = _s({
  flag: [_i27, 'has_*'],
  outputCount: [_Flow, '*_output_count'],
  dataBytes: [_DataBytesSeries, '*_data'],
  txCount: [_Flow, '*_tx_count'],
  txShare: [_Share, '*_tx_share'],
  txVsize: [_Flow, '*_tx_vsize'],
  fees: [_FeesSeries, '*'],
  protocols: [_ByKind, '*'],
  policies: [_Policy, '*'],
  sizes: [_Sizes, '*_data_over'],
});

/**
 * @typedef {{
 *   onlySegwit: Flow<Count>,
 *   onlyLegacy: Flow<Count>,
 *   segwitAndLegacy: Flow<Count>,
 * }} Spending
 */
const _Spending = _s({
  onlySegwit: [_Flow, 'only_segwit_*'],
  onlyLegacy: [_Flow, 'only_legacy_*'],
  segwitAndLegacy: [_Flow, 'segwit_and_legacy_*'],
});

/**
 * @typedef {{
 *   height: Flow<Count>,
 *   time: Flow<Count>,
 *   unenforced: Flow<Count>,
 *   relativeHeight: Flow<Count>,
 *   relativeTime: Flow<Count>,
 * }} Timelocks
 */
const _Timelocks = _s({
  height: [_Flow, 'height_*'],
  time: [_Flow, 'time_*'],
  unenforced: [_Flow, 'unenforced_*'],
  relativeHeight: [_Flow, 'relative_height_*'],
  relativeTime: [_Flow, 'relative_time_*'],
});

/**
 * @typedef {{
 *   count: Flow<Count>,
 *   segwitSpending: Flow<Count>,
 *   rbfSignaling: Flow<Count>,
 * }} Payments
 */
const _Payments = _s({
  count: [_Flow, '*'],
  segwitSpending: [_Flow, 'segwit_spending_*'],
  rbfSignaling: [_Flow, 'rbf_signaling_*'],
});

/**
 * @typedef {{
 *   under0p1SatVb: Flow<VSize>,
 *   _0p1To0p25SatVb: Flow<VSize>,
 *   _0p25To0p5SatVb: Flow<VSize>,
 *   _0p5To1SatVb: Flow<VSize>,
 *   _1To2SatVb: Flow<VSize>,
 *   _2To5SatVb: Flow<VSize>,
 *   _5To10SatVb: Flow<VSize>,
 *   _10To25SatVb: Flow<VSize>,
 *   _25To50SatVb: Flow<VSize>,
 *   _50To100SatVb: Flow<VSize>,
 *   _100To250SatVb: Flow<VSize>,
 *   _250To500SatVb: Flow<VSize>,
 *   _500To1kSatVb: Flow<VSize>,
 *   over1kSatVb: Flow<VSize>,
 * }} VsizeByEffectiveFeeRate
 */
const _VsizeByEffectiveFeeRate = _s({
  under0p1SatVb: [_Flow, 'effective_fee_rate_under_0p1_*'],
  _0p1To0p25SatVb: [_Flow, 'effective_fee_rate_0p1_to_0p25_*'],
  _0p25To0p5SatVb: [_Flow, 'effective_fee_rate_0p25_to_0p5_*'],
  _0p5To1SatVb: [_Flow, 'effective_fee_rate_0p5_to_1_*'],
  _1To2SatVb: [_Flow, 'effective_fee_rate_1_to_2_*'],
  _2To5SatVb: [_Flow, 'effective_fee_rate_2_to_5_*'],
  _5To10SatVb: [_Flow, 'effective_fee_rate_5_to_10_*'],
  _10To25SatVb: [_Flow, 'effective_fee_rate_10_to_25_*'],
  _25To50SatVb: [_Flow, 'effective_fee_rate_25_to_50_*'],
  _50To100SatVb: [_Flow, 'effective_fee_rate_50_to_100_*'],
  _100To250SatVb: [_Flow, 'effective_fee_rate_100_to_250_*'],
  _250To500SatVb: [_Flow, 'effective_fee_rate_250_to_500_*'],
  _500To1kSatVb: [_Flow, 'effective_fee_rate_500_to_1k_*'],
  over1kSatVb: [_Flow, 'effective_fee_rate_over_1k_*'],
});

/**
 * @typedef {{
 *   under0p1SatVb: Flow<Count>,
 *   _0p1To0p25SatVb: Flow<Count>,
 *   _0p25To0p5SatVb: Flow<Count>,
 *   _0p5To1SatVb: Flow<Count>,
 *   _1To2SatVb: Flow<Count>,
 *   _2To5SatVb: Flow<Count>,
 *   _5To10SatVb: Flow<Count>,
 *   _10To25SatVb: Flow<Count>,
 *   _25To50SatVb: Flow<Count>,
 *   _50To100SatVb: Flow<Count>,
 *   _100To250SatVb: Flow<Count>,
 *   _250To500SatVb: Flow<Count>,
 *   _500To1kSatVb: Flow<Count>,
 *   over1kSatVb: Flow<Count>,
 * }} TxCountByFeeRate
 */
const _TxCountByFeeRate = _s({
  under0p1SatVb: [_Flow, 'fee_rate_under_0p1_*'],
  _0p1To0p25SatVb: [_Flow, 'fee_rate_0p1_to_0p25_*'],
  _0p25To0p5SatVb: [_Flow, 'fee_rate_0p25_to_0p5_*'],
  _0p5To1SatVb: [_Flow, 'fee_rate_0p5_to_1_*'],
  _1To2SatVb: [_Flow, 'fee_rate_1_to_2_*'],
  _2To5SatVb: [_Flow, 'fee_rate_2_to_5_*'],
  _5To10SatVb: [_Flow, 'fee_rate_5_to_10_*'],
  _10To25SatVb: [_Flow, 'fee_rate_10_to_25_*'],
  _25To50SatVb: [_Flow, 'fee_rate_25_to_50_*'],
  _50To100SatVb: [_Flow, 'fee_rate_50_to_100_*'],
  _100To250SatVb: [_Flow, 'fee_rate_100_to_250_*'],
  _250To500SatVb: [_Flow, 'fee_rate_250_to_500_*'],
  _500To1kSatVb: [_Flow, 'fee_rate_500_to_1k_*'],
  over1kSatVb: [_Flow, 'fee_rate_over_1k_*'],
});

/**
 * @typedef {{
 *   txCount: Flow<Count>,
 * }} ZeroFee
 */
const _ZeroFee = _s({
  txCount: [_Flow, '*'],
});

/**
 * @typedef {{
 *   fee: Fee,
 *   aboveCheapestRate: TxValue,
 *   feeRate: SeriesPattern27<?FeeRate>,
 *   effectiveFeeRate: EffectiveFeeRate,
 *   cpfpParent: TransactionsFlagged,
 *   cpfpChild: TransactionsFlagged,
 *   zeroFee: ZeroFee,
 *   txCountByFeeRate: TxCountByFeeRate,
 *   vsizeByEffectiveFeeRate: VsizeByEffectiveFeeRate,
 * }} Fees
 */
const _Fees = _s({
  fee: [_Fee, '*_fee'],
  aboveCheapestRate: [_TxValue, 'fees_above_cheapest_rate'],
  feeRate: [_i27, '*_fee_rate'],
  effectiveFeeRate: [_EffectiveFeeRate, '*_effective_fee_rate'],
  cpfpParent: [_TransactionsFlagged, 'cpfp_parent'],
  cpfpChild: [_TransactionsFlagged, 'cpfp_child'],
  zeroFee: [_ZeroFee, 'zero_fee_*_count'],
  txCountByFeeRate: [_TxCountByFeeRate, 'sat_vb_*_count'],
  vsizeByEffectiveFeeRate: [_VsizeByEffectiveFeeRate, 'sat_vb_*_vsize'],
});

/**
 * @typedef {{
 *   oneInputOneOutput: Flow<Count>,
 *   oneInputTwoOutput: Flow<Count>,
 *   bip69: Flow<Count>,
 *   bip69ExpectedByChance: Flow<?ExpectedCount>,
 *   scripts: TransactionsScripts,
 *   signatures: Signatures,
 *   segwit: TxCount,
 *   rbfSignaling: TransactionsFlagged,
 *   dustOutput: Flagged,
 *   epobc: TransactionsFlagged,
 *   oneInput: TxCount,
 *   oneOutput: TxCount,
 * }} Features
 */
const _Features = _s({
  oneInputOneOutput: [_Flow, 'one_input_one_output_*_count'],
  oneInputTwoOutput: [_Flow, 'one_input_two_output_*_count'],
  bip69: [_Flow, 'bip69_*_count'],
  bip69ExpectedByChance: [_Flow, 'bip69_expected_by_chance_*_count'],
  scripts: [_TransactionsScripts, 'script'],
  signatures: [_Signatures, 'sighash'],
  segwit: [_TxCount, 'segwit_*'],
  rbfSignaling: [_TransactionsFlagged, 'rbf_signaling'],
  dustOutput: [_Flagged, 'dust_output'],
  epobc: [_TransactionsFlagged, 'epobc'],
  oneInput: [_TxCount, 'one_input_*'],
  oneOutput: [_TxCount, 'one_output_*'],
});

/**
 * @typedef {{
 *   p2pk: Flow<Count>,
 *   p2pkh: Flow<Count>,
 *   p2ms: Flow<Count>,
 *   p2sh: Flow<Count>,
 *   p2wpkh: Flow<Count>,
 *   p2wsh: Flow<Count>,
 *   p2tr: Flow<Count>,
 *   p2a: Flow<Count>,
 *   emptyScript: Flow<Count>,
 *   unknownScript: Flow<Count>,
 *   opReturn: Flow<Count>,
 * }} ByType
 */
const _ByType = _s({
  p2pk: [_Flow, 'coinbase_p2pk_*'],
  p2pkh: [_Flow, 'coinbase_p2pkh_*'],
  p2ms: [_Flow, 'coinbase_p2ms_*'],
  p2sh: [_Flow, 'coinbase_p2sh_*'],
  p2wpkh: [_Flow, 'coinbase_p2wpkh_*'],
  p2wsh: [_Flow, 'coinbase_p2wsh_*'],
  p2tr: [_Flow, 'coinbase_p2tr_*'],
  p2a: [_Flow, 'coinbase_p2a_*'],
  emptyScript: [_Flow, 'coinbase_empty_script_*'],
  unknownScript: [_Flow, 'coinbase_unknown_script_*'],
  opReturn: [_Flow, 'coinbase_op_return_*'],
});

/**
 * @typedef {{
 *   count: Flow<Count>,
 *   types: ByType,
 * }} Coinbase
 */
const _Coinbase = _s({
  count: [_Flow, 'coinbase_*'],
  types: [_ByType, '*'],
});

/**
 * @typedef {{
 *   value: ValueFlow,
 *   count: Flow<Count>,
 *   share: Share,
 *   txCount: Flow<Count>,
 *   txShare: Share,
 * }} OutputTypeSeries
 */
const _OutputTypeSeries = _s({
  value: [_ValueFlow, '*_value'],
  count: [_Flow, '*_count'],
  share: [_Share, '*_share'],
  txCount: [_Flow, '*_tx_count'],
  txShare: [_Share, '*_tx_share'],
});

/**
 * @typedef {{
 *   _1Block: Flow<Count>,
 *   _6Blocks: Flow<Count>,
 *   _144Blocks: Flow<Count>,
 *   _2016Blocks: Flow<Count>,
 * }} SpentWithin
 */
const _SpentWithin = _s({
  _1Block: [_Flow, 'within_1_block_*'],
  _6Blocks: [_Flow, 'within_6_blocks_*'],
  _144Blocks: [_Flow, 'within_144_blocks_*'],
  _2016Blocks: [_Flow, 'within_2016_blocks_*'],
});

/**
 * @typedef {{
 *   checksig: Flow<Count>,
 *   checksigverify: Flow<Count>,
 *   checkmultisig: Flow<Count>,
 *   checksigadd: Flow<Count>,
 *   checklocktimeverify: Flow<Count>,
 *   checksequenceverify: Flow<Count>,
 *   hash160: Flow<Count>,
 *   sha256: Flow<Count>,
 *   if: Flow<Count>,
 *   notif: Flow<Count>,
 * }} Opcodes
 */
const _Opcodes = _s({
  checksig: [_Flow, 'op_checksig_*'],
  checksigverify: [_Flow, 'op_checksigverify_*'],
  checkmultisig: [_Flow, 'op_checkmultisig_*'],
  checksigadd: [_Flow, 'op_checksigadd_*'],
  checklocktimeverify: [_Flow, 'op_checklocktimeverify_*'],
  checksequenceverify: [_Flow, 'op_checksequenceverify_*'],
  hash160: [_Flow, 'op_hash160_*'],
  sha256: [_Flow, 'op_sha256_*'],
  if: [_Flow, 'op_if_*'],
  notif: [_Flow, 'op_notif_*'],
});

/**
 * @typedef {{
 *   p2sh: Flow<Count>,
 *   p2shP2wsh: Flow<Count>,
 *   p2wsh: Flow<Count>,
 * }} Multisig
 */
const _Multisig = _s({
  p2sh: [_Flow, 'p2sh_*'],
  p2shP2wsh: [_Flow, 'p2sh_p2wsh_*'],
  p2wsh: [_Flow, 'p2wsh_*'],
});

/**
 * @typedef {{
 *   p2wpkh: Flow<Count>,
 *   p2wsh: Flow<Count>,
 * }} NestedSegwit
 */
const _NestedSegwit = _s({
  p2wpkh: [_Flow, 'p2sh_p2wpkh_*'],
  p2wsh: [_Flow, 'p2sh_p2wsh_*'],
});

/**
 * @typedef {{
 *   compressed: Flow<Count>,
 *   uncompressed: Flow<Count>,
 * }} Pubkeys
 */
const _Pubkeys = _s({
  compressed: [_Flow, 'compressed_*'],
  uncompressed: [_Flow, 'uncompressed_*'],
});

/**
 * @typedef {{
 *   all: Flow<Count>,
 *   none: Flow<Count>,
 *   single: Flow<Count>,
 *   allAnyoneCanPay: Flow<Count>,
 *   noneAnyoneCanPay: Flow<Count>,
 *   singleAnyoneCanPay: Flow<Count>,
 * }} EcdsaSighashes
 */
const _EcdsaSighashes = _s({
  all: [_Flow, 'sighash_all_*'],
  none: [_Flow, 'sighash_none_*'],
  single: [_Flow, 'sighash_single_*'],
  allAnyoneCanPay: [_Flow, 'sighash_all_anyone_can_pay_*'],
  noneAnyoneCanPay: [_Flow, 'sighash_none_anyone_can_pay_*'],
  singleAnyoneCanPay: [_Flow, 'sighash_single_anyone_can_pay_*'],
});

/**
 * @typedef {{
 *   _70Bytes: Flow<Count>,
 *   _71Bytes: Flow<Count>,
 *   _72Bytes: Flow<Count>,
 *   _73Bytes: Flow<Count>,
 *   _74Bytes: Flow<Count>,
 *   over74Bytes: Flow<Count>,
 * }} EcdsaLengths
 */
const _EcdsaLengths = _s({
  _70Bytes: [_Flow, 'ecdsa_70_*'],
  _71Bytes: [_Flow, 'ecdsa_71_*'],
  _72Bytes: [_Flow, 'ecdsa_72_*'],
  _73Bytes: [_Flow, 'ecdsa_73_*'],
  _74Bytes: [_Flow, 'ecdsa_74_*'],
  over74Bytes: [_Flow, 'ecdsa_over_74_*'],
});

/**
 * @typedef {{
 *   count: Flow<Count>,
 *   bytes: Flow<Bytes>,
 *   strictDer: Flow<Count>,
 *   lowR: Flow<Count>,
 *   lowS: Flow<Count>,
 *   lowRLowS: Flow<Count>,
 *   length: EcdsaLengths,
 *   sighash: EcdsaSighashes,
 * }} EcdsaSignatures
 */
const _EcdsaSignatures = _s({
  count: [_Flow, 'ecdsa_*_count'],
  bytes: [_Flow, 'ecdsa_*_bytes'],
  strictDer: [_Flow, 'strict_der_ecdsa_*_count'],
  lowR: [_Flow, 'low_r_ecdsa_*_count'],
  lowS: [_Flow, 'low_s_ecdsa_*_count'],
  lowRLowS: [_Flow, 'low_r_low_s_ecdsa_*_count'],
  length: [_EcdsaLengths, 'bytes_*_count'],
  sighash: [_EcdsaSighashes, 'ecdsa_*_count'],
});

/**
 * @typedef {{
 *   count: Flow<Count>,
 *   bytes: Flow<Bytes>,
 * }} SchnorrSignatures
 */
const _SchnorrSignatures = _s({
  count: [_Flow, '*_count'],
  bytes: [_Flow, '*_bytes'],
});

/**
 * @typedef {{
 *   schnorr: SchnorrSignatures,
 *   ecdsa: EcdsaSignatures,
 * }} InputSignatures
 */
const _InputSignatures = _s({
  schnorr: [_SchnorrSignatures, 'schnorr_*'],
  ecdsa: [_EcdsaSignatures, '*'],
});

/**
 * @typedef {{
 *   count: Flow<Count>,
 *   share: Share,
 *   txCount: Flow<Count>,
 *   txShare: Share,
 * }} TypeSeries
 */
const _TypeSeries = _s({
  count: [_Flow, '*_count'],
  share: [_Share, '*_share'],
  txCount: [_Flow, '*_tx_count'],
  txShare: [_Share, '*_tx_share'],
});

/**
 * @typedef {{
 *   p2pk: OutputTypeSeries,
 *   p2pkh: OutputTypeSeries,
 *   p2ms: OutputTypeSeries,
 *   p2sh: OutputTypeSeries,
 *   p2wpkh: OutputTypeSeries,
 *   p2wsh: OutputTypeSeries,
 *   p2tr: OutputTypeSeries,
 *   p2a: OutputTypeSeries,
 *   emptyScript: OutputTypeSeries,
 *   unknownScript: OutputTypeSeries,
 *   opReturn: TypeSeries,
 * }} Types
 */
const _Types = _s({
  p2pk: [_OutputTypeSeries, 'p2pk_*'],
  p2pkh: [_OutputTypeSeries, 'p2pkh_*'],
  p2ms: [_OutputTypeSeries, 'p2ms_*'],
  p2sh: [_OutputTypeSeries, 'p2sh_*'],
  p2wpkh: [_OutputTypeSeries, 'p2wpkh_*'],
  p2wsh: [_OutputTypeSeries, 'p2wsh_*'],
  p2tr: [_OutputTypeSeries, 'p2tr_*'],
  p2a: [_OutputTypeSeries, 'p2a_*'],
  emptyScript: [_OutputTypeSeries, 'empty_script_*'],
  unknownScript: [_OutputTypeSeries, 'unknown_script_*'],
  opReturn: [_TypeSeries, 'op_return_*'],
});

/**
 */
class _OutputsReleased {
  /** @deprecated Use `nonOpReturnCount`: the same series, by their current ids. @type {Flow<Count>} */
  spendableCount = /** @type {any} */ (undefined);
}
/**
 * @typedef {{
 *   spendingTxinIndex: SeriesPattern31<TxInIndex>,
 *   spendingTxinHeight: SeriesPattern31<Height>,
 *   count: InputsFlowStats,
 *   perSecond: Windows<?PerSecond>,
 *   nonOpReturnCount: Flow<Count>,
 *   types: Types,
 *   opReturnValue: ValueFlow,
 *   coinbase: Coinbase,
 *   pubkeys: Pubkeys,
 * } & _OutputsReleased} Outputs
 */
const _Outputs = _s({
  spendingTxinIndex: [_i31, 'spending_txin_index'],
  spendingTxinHeight: [_i31, 'spending_txin_height'],
  count: [_InputsFlowStats, '*_count'],
  perSecond: [_Windows, 'outputs_per_second'],
  nonOpReturnCount: [_Flow, 'non_op_return_*_count'],
  types: [_Types, '*'],
  opReturnValue: [_ValueFlow, 'op_return_value'],
  coinbase: [_Coinbase, '*_count'],
  pubkeys: [_Pubkeys, 'pubkey_in_*_count'],
  spendableCount: [_Flow, 'spendable_*_count', true],
});

/**
 * @typedef {{
 *   p2pk: TypeSeries,
 *   p2pkh: TypeSeries,
 *   p2ms: TypeSeries,
 *   p2sh: TypeSeries,
 *   p2wpkh: TypeSeries,
 *   p2wsh: TypeSeries,
 *   p2tr: TypeSeries,
 *   p2a: TypeSeries,
 *   emptyScript: TypeSeries,
 *   unknownScript: TypeSeries,
 * }} SpendableTypeSeries
 */
const _SpendableTypeSeries = _s({
  p2pk: [_TypeSeries, 'p2pk_*'],
  p2pkh: [_TypeSeries, 'p2pkh_*'],
  p2ms: [_TypeSeries, 'p2ms_*'],
  p2sh: [_TypeSeries, 'p2sh_*'],
  p2wpkh: [_TypeSeries, 'p2wpkh_*'],
  p2wsh: [_TypeSeries, 'p2wsh_*'],
  p2tr: [_TypeSeries, 'p2tr_*'],
  p2a: [_TypeSeries, 'p2a_*'],
  emptyScript: [_TypeSeries, 'empty_script_*'],
  unknownScript: [_TypeSeries, 'unknown_script_*'],
});

/**
 * @template A, B
 * @typedef {{
 *   block: SeriesPattern25<A>,
 *   cumulative: SeriesPattern1<A>,
 *   sum: Windows<A>,
 *   avg: Windows<B>,
 *   min: Windows<A>,
 *   max: Windows<A>,
 *   p10: Windows<A>,
 *   p25: Windows<A>,
 *   median: Windows<A>,
 *   p75: Windows<A>,
 *   p90: Windows<A>,
 * }} FlowStats
 */
const _FlowStats = _s({
  block: [_i25, '*'],
  cumulative: [_i1, '*_cumulative'],
  sum: [_Windows, '*_sum'],
  avg: [_Windows, '*_avg'],
  min: [_Windows, '*_min'],
  max: [_Windows, '*_max'],
  p10: [_Windows, '*_p10'],
  p25: [_Windows, '*_p25'],
  median: [_Windows, '*_median'],
  p75: [_Windows, '*_p75'],
  p90: [_Windows, '*_p90'],
});

/**
 * @typedef {{
 *   block: SeriesPattern25<Seconds>,
 *   cumulative: SeriesPattern1<Seconds>,
 *   sum: Windows<Seconds>,
 *   avg: Windows<?SecondsFract>,
 *   max: SeriesPattern7<Seconds>,
 * }} Averaged
 */
const _Averaged = _s({
  block: [_i25, '*'],
  cumulative: [_i1, '*_cumulative'],
  sum: [_Windows, '*_sum'],
  avg: [_Windows, '*_avg'],
  max: [_i7, '*_max'],
});

/**
 * @typedef {{
 *   block: SeriesPattern5<Count>,
 *   cumulative: SeriesPattern1<Count>,
 *   sum: Windows<Count>,
 * }} CumulativeFlow
 */
const _CumulativeFlow = _s({
  block: [_i5, '*'],
  cumulative: [_i1, '*_cumulative'],
  sum: [_Windows, '*_sum'],
});

/**
 * @typedef {{
 *   blockCount: CumulativeFlow,
 * }} Antpool
 */
const _Antpool = _s({
  blockCount: [_CumulativeFlow, '*'],
});

/**
 * @typedef {{
 *   antpool: Antpool,
 * }} Groups
 */
const _Groups = _s({
  antpool: [_Antpool, '*'],
});

/**
 * @typedef {{
 *   blockCount: CumulativeFlow,
 *   blockShare: Share,
 *   coinbase: Amount,
 *   fees: PoolFees,
 *   emptyBlockCount: CumulativeFlow,
 *   bip54CoinbaseLocktimeBlockCount: CumulativeFlow,
 *   nonzeroCoinbaseLocktimeBlockCount: CumulativeFlow,
 *   feeRateUnder0p1SatVbTxCount: CumulativeFlow,
 *   hashrate: Windows<?Hashrate>,
 * }} Pool
 */
const _Pool = _s({
  blockCount: [_CumulativeFlow, '*_block_count'],
  blockShare: [_Share, '*_block_share'],
  coinbase: [_Amount, '*_coinbase'],
  fees: [_PoolFees, '*_fees'],
  emptyBlockCount: [_CumulativeFlow, '*_empty_block_count'],
  bip54CoinbaseLocktimeBlockCount: [_CumulativeFlow, '*_bip54_coinbase_locktime_block_count'],
  nonzeroCoinbaseLocktimeBlockCount: [_CumulativeFlow, '*_nonzero_coinbase_locktime_block_count'],
  feeRateUnder0p1SatVbTxCount: [_CumulativeFlow, '*_fee_rate_under_0p1_sat_vb_tx_count'],
  hashrate: [_Windows, '*_hashrate'],
});

/**
 */
class _PoolsReleased {
  /** @deprecated Use `cloverpool`: the same series, by their current ids. @type {Pool} */
  btccom = /** @type {any} */ (undefined);
}
/**
 * @typedef {{
 *   blockPool: SeriesPattern25<PoolSlug>,
 *   unknown: Pool,
 *   blockfills: Pool,
 *   ultimuspool: Pool,
 *   terrapool: Pool,
 *   luxor: Pool,
 *   _1thash: Pool,
 *   cloverpool: Pool,
 *   bitfarms: Pool,
 *   huobipool: Pool,
 *   wayicn: Pool,
 *   canoepool: Pool,
 *   btctop: Pool,
 *   bitcoincom: Pool,
 *   _175btc: Pool,
 *   gbminers: Pool,
 *   axbt: Pool,
 *   asicminer: Pool,
 *   bitminter: Pool,
 *   bitcoinrussia: Pool,
 *   btcserv: Pool,
 *   simplecoinus: Pool,
 *   btcguild: Pool,
 *   eligius: Pool,
 *   ozcoin: Pool,
 *   eclipsemc: Pool,
 *   maxbtc: Pool,
 *   triplemining: Pool,
 *   coinlab: Pool,
 *   _50btc: Pool,
 *   ghashio: Pool,
 *   stminingcorp: Pool,
 *   bitparking: Pool,
 *   mmpool: Pool,
 *   polmine: Pool,
 *   kncminer: Pool,
 *   bitalo: Pool,
 *   f2pool: Pool,
 *   hhtt: Pool,
 *   megabigpower: Pool,
 *   mtred: Pool,
 *   nmcbit: Pool,
 *   yourbtcnet: Pool,
 *   givemecoins: Pool,
 *   braiinspool: Pool,
 *   antpool: Pool,
 *   multicoinco: Pool,
 *   bcpoolio: Pool,
 *   cointerra: Pool,
 *   kanopool: Pool,
 *   solock: Pool,
 *   ckpool: Pool,
 *   nicehash: Pool,
 *   bitclub: Pool,
 *   bitcoinaffiliatenetwork: Pool,
 *   btcc: Pool,
 *   bwpool: Pool,
 *   exxbw: Pool,
 *   bitsolo: Pool,
 *   bitfury: Pool,
 *   _21inc: Pool,
 *   digitalbtc: Pool,
 *   _8baochi: Pool,
 *   mybtccoinpool: Pool,
 *   tbdice: Pool,
 *   hashpool: Pool,
 *   nexious: Pool,
 *   bravomining: Pool,
 *   hotpool: Pool,
 *   okexpool: Pool,
 *   bcmonster: Pool,
 *   _1hash: Pool,
 *   bixin: Pool,
 *   tatmaspool: Pool,
 *   viabtc: Pool,
 *   connectbtc: Pool,
 *   batpool: Pool,
 *   waterhole: Pool,
 *   dcexploration: Pool,
 *   dcex: Pool,
 *   btpool: Pool,
 *   _58coin: Pool,
 *   bitcoinindia: Pool,
 *   shawnp0wers: Pool,
 *   phashio: Pool,
 *   rigpool: Pool,
 *   haozhuzhu: Pool,
 *   _7pool: Pool,
 *   miningkings: Pool,
 *   hashbx: Pool,
 *   dpool: Pool,
 *   rawpool: Pool,
 *   haominer: Pool,
 *   helix: Pool,
 *   bitcoinukraine: Pool,
 *   poolin: Pool,
 *   secretsuperstar: Pool,
 *   tigerpoolnet: Pool,
 *   sigmapoolcom: Pool,
 *   okpooltop: Pool,
 *   hummerpool: Pool,
 *   tangpool: Pool,
 *   bytepool: Pool,
 *   spiderpool: Pool,
 *   novablock: Pool,
 *   miningcity: Pool,
 *   binancepool: Pool,
 *   minerium: Pool,
 *   lubiancom: Pool,
 *   okkong: Pool,
 *   aaopool: Pool,
 *   emcdpool: Pool,
 *   foundryusa: Pool,
 *   sbicrypto: Pool,
 *   arkpool: Pool,
 *   purebtccom: Pool,
 *   marapool: Pool,
 *   kucoinpool: Pool,
 *   entrustcharitypool: Pool,
 *   okminer: Pool,
 *   titan: Pool,
 *   pegapool: Pool,
 *   btcnuggets: Pool,
 *   cloudhashing: Pool,
 *   digitalxmintsy: Pool,
 *   telco214: Pool,
 *   btcpoolparty: Pool,
 *   multipool: Pool,
 *   transactioncoinmining: Pool,
 *   btcdig: Pool,
 *   trickysbtcpool: Pool,
 *   btcmp: Pool,
 *   eobot: Pool,
 *   unomp: Pool,
 *   patels: Pool,
 *   gogreenlight: Pool,
 *   bitcoinindiapool: Pool,
 *   ekanembtc: Pool,
 *   canoe: Pool,
 *   tiger: Pool,
 *   _1m1x: Pool,
 *   zulupool: Pool,
 *   secpool: Pool,
 *   ocean: Pool,
 *   whitepool: Pool,
 *   wiz: Pool,
 *   wk057: Pool,
 *   futurebitapollosolo: Pool,
 *   carbonnegative: Pool,
 *   portlandhodl: Pool,
 *   phoenix: Pool,
 *   neopool: Pool,
 *   maxipool: Pool,
 *   bitfufupool: Pool,
 *   gdpool: Pool,
 *   miningdutch: Pool,
 *   publicpool: Pool,
 *   miningsquared: Pool,
 *   innopolistech: Pool,
 *   btclab: Pool,
 *   parasite: Pool,
 *   redrockpool: Pool,
 *   est3lar: Pool,
 *   braiinssolo: Pool,
 *   solopoolcom: Pool,
 *   noderunners: Pool,
 *   dmnd: Pool,
 *   trustpool: Pool,
 *   _2miners: Pool,
 *   concentration: Concentration,
 *   concentrationGrouped: Concentration,
 *   topPool: SeriesPattern15<PoolSlug>,
 *   groups: Groups,
 *   stratumV2: StratumV2,
 * } & _PoolsReleased} Pools
 */
const _Pools = _s({
  blockPool: [_i25, 'block_*'],
  unknown: [_Pool, '*_unknown'],
  blockfills: [_Pool, '*_blockfills'],
  ultimuspool: [_Pool, '*_ultimuspool'],
  terrapool: [_Pool, '*_terrapool'],
  luxor: [_Pool, '*_luxor'],
  _1thash: [_Pool, '*_1thash'],
  cloverpool: [_Pool, '*_cloverpool'],
  bitfarms: [_Pool, '*_bitfarms'],
  huobipool: [_Pool, '*_huobipool'],
  wayicn: [_Pool, '*_wayicn'],
  canoepool: [_Pool, '*_canoepool'],
  btctop: [_Pool, '*_btctop'],
  bitcoincom: [_Pool, '*_bitcoincom'],
  _175btc: [_Pool, '*_175btc'],
  gbminers: [_Pool, '*_gbminers'],
  axbt: [_Pool, '*_axbt'],
  asicminer: [_Pool, '*_asicminer'],
  bitminter: [_Pool, '*_bitminter'],
  bitcoinrussia: [_Pool, '*_bitcoinrussia'],
  btcserv: [_Pool, '*_btcserv'],
  simplecoinus: [_Pool, '*_simplecoinus'],
  btcguild: [_Pool, '*_btcguild'],
  eligius: [_Pool, '*_eligius'],
  ozcoin: [_Pool, '*_ozcoin'],
  eclipsemc: [_Pool, '*_eclipsemc'],
  maxbtc: [_Pool, '*_maxbtc'],
  triplemining: [_Pool, '*_triplemining'],
  coinlab: [_Pool, '*_coinlab'],
  _50btc: [_Pool, '*_50btc'],
  ghashio: [_Pool, '*_ghashio'],
  stminingcorp: [_Pool, '*_stminingcorp'],
  bitparking: [_Pool, '*_bitparking'],
  mmpool: [_Pool, '*_mmpool'],
  polmine: [_Pool, '*_polmine'],
  kncminer: [_Pool, '*_kncminer'],
  bitalo: [_Pool, '*_bitalo'],
  f2pool: [_Pool, '*_f2pool'],
  hhtt: [_Pool, '*_hhtt'],
  megabigpower: [_Pool, '*_megabigpower'],
  mtred: [_Pool, '*_mtred'],
  nmcbit: [_Pool, '*_nmcbit'],
  yourbtcnet: [_Pool, '*_yourbtcnet'],
  givemecoins: [_Pool, '*_givemecoins'],
  braiinspool: [_Pool, '*_braiinspool'],
  antpool: [_Pool, '*_antpool'],
  multicoinco: [_Pool, '*_multicoinco'],
  bcpoolio: [_Pool, '*_bcpoolio'],
  cointerra: [_Pool, '*_cointerra'],
  kanopool: [_Pool, '*_kanopool'],
  solock: [_Pool, '*_solock'],
  ckpool: [_Pool, '*_ckpool'],
  nicehash: [_Pool, '*_nicehash'],
  bitclub: [_Pool, '*_bitclub'],
  bitcoinaffiliatenetwork: [_Pool, '*_bitcoinaffiliatenetwork'],
  btcc: [_Pool, '*_btcc'],
  bwpool: [_Pool, '*_bwpool'],
  exxbw: [_Pool, '*_exxbw'],
  bitsolo: [_Pool, '*_bitsolo'],
  bitfury: [_Pool, '*_bitfury'],
  _21inc: [_Pool, '*_21inc'],
  digitalbtc: [_Pool, '*_digitalbtc'],
  _8baochi: [_Pool, '*_8baochi'],
  mybtccoinpool: [_Pool, '*_mybtccoinpool'],
  tbdice: [_Pool, '*_tbdice'],
  hashpool: [_Pool, '*_hashpool'],
  nexious: [_Pool, '*_nexious'],
  bravomining: [_Pool, '*_bravomining'],
  hotpool: [_Pool, '*_hotpool'],
  okexpool: [_Pool, '*_okexpool'],
  bcmonster: [_Pool, '*_bcmonster'],
  _1hash: [_Pool, '*_1hash'],
  bixin: [_Pool, '*_bixin'],
  tatmaspool: [_Pool, '*_tatmaspool'],
  viabtc: [_Pool, '*_viabtc'],
  connectbtc: [_Pool, '*_connectbtc'],
  batpool: [_Pool, '*_batpool'],
  waterhole: [_Pool, '*_waterhole'],
  dcexploration: [_Pool, '*_dcexploration'],
  dcex: [_Pool, '*_dcex'],
  btpool: [_Pool, '*_btpool'],
  _58coin: [_Pool, '*_58coin'],
  bitcoinindia: [_Pool, '*_bitcoinindia'],
  shawnp0wers: [_Pool, '*_shawnp0wers'],
  phashio: [_Pool, '*_phashio'],
  rigpool: [_Pool, '*_rigpool'],
  haozhuzhu: [_Pool, '*_haozhuzhu'],
  _7pool: [_Pool, '*_7pool'],
  miningkings: [_Pool, '*_miningkings'],
  hashbx: [_Pool, '*_hashbx'],
  dpool: [_Pool, '*_dpool'],
  rawpool: [_Pool, '*_rawpool'],
  haominer: [_Pool, '*_haominer'],
  helix: [_Pool, '*_helix'],
  bitcoinukraine: [_Pool, '*_bitcoinukraine'],
  poolin: [_Pool, '*_poolin'],
  secretsuperstar: [_Pool, '*_secretsuperstar'],
  tigerpoolnet: [_Pool, '*_tigerpoolnet'],
  sigmapoolcom: [_Pool, '*_sigmapoolcom'],
  okpooltop: [_Pool, '*_okpooltop'],
  hummerpool: [_Pool, '*_hummerpool'],
  tangpool: [_Pool, '*_tangpool'],
  bytepool: [_Pool, '*_bytepool'],
  spiderpool: [_Pool, '*_spiderpool'],
  novablock: [_Pool, '*_novablock'],
  miningcity: [_Pool, '*_miningcity'],
  binancepool: [_Pool, '*_binancepool'],
  minerium: [_Pool, '*_minerium'],
  lubiancom: [_Pool, '*_lubiancom'],
  okkong: [_Pool, '*_okkong'],
  aaopool: [_Pool, '*_aaopool'],
  emcdpool: [_Pool, '*_emcdpool'],
  foundryusa: [_Pool, '*_foundryusa'],
  sbicrypto: [_Pool, '*_sbicrypto'],
  arkpool: [_Pool, '*_arkpool'],
  purebtccom: [_Pool, '*_purebtccom'],
  marapool: [_Pool, '*_marapool'],
  kucoinpool: [_Pool, '*_kucoinpool'],
  entrustcharitypool: [_Pool, '*_entrustcharitypool'],
  okminer: [_Pool, '*_okminer'],
  titan: [_Pool, '*_titan'],
  pegapool: [_Pool, '*_pegapool'],
  btcnuggets: [_Pool, '*_btcnuggets'],
  cloudhashing: [_Pool, '*_cloudhashing'],
  digitalxmintsy: [_Pool, '*_digitalxmintsy'],
  telco214: [_Pool, '*_telco214'],
  btcpoolparty: [_Pool, '*_btcpoolparty'],
  multipool: [_Pool, '*_multipool'],
  transactioncoinmining: [_Pool, '*_transactioncoinmining'],
  btcdig: [_Pool, '*_btcdig'],
  trickysbtcpool: [_Pool, '*_trickysbtcpool'],
  btcmp: [_Pool, '*_btcmp'],
  eobot: [_Pool, '*_eobot'],
  unomp: [_Pool, '*_unomp'],
  patels: [_Pool, '*_patels'],
  gogreenlight: [_Pool, '*_gogreenlight'],
  bitcoinindiapool: [_Pool, '*_bitcoinindiapool'],
  ekanembtc: [_Pool, '*_ekanembtc'],
  canoe: [_Pool, '*_canoe'],
  tiger: [_Pool, '*_tiger'],
  _1m1x: [_Pool, '*_1m1x'],
  zulupool: [_Pool, '*_zulupool'],
  secpool: [_Pool, '*_secpool'],
  ocean: [_Pool, '*_ocean'],
  whitepool: [_Pool, '*_whitepool'],
  wiz: [_Pool, '*_wiz'],
  wk057: [_Pool, '*_wk057'],
  futurebitapollosolo: [_Pool, '*_futurebitapollosolo'],
  carbonnegative: [_Pool, '*_carbonnegative'],
  portlandhodl: [_Pool, '*_portlandhodl'],
  phoenix: [_Pool, '*_phoenix'],
  neopool: [_Pool, '*_neopool'],
  maxipool: [_Pool, '*_maxipool'],
  bitfufupool: [_Pool, '*_bitfufupool'],
  gdpool: [_Pool, '*_gdpool'],
  miningdutch: [_Pool, '*_miningdutch'],
  publicpool: [_Pool, '*_publicpool'],
  miningsquared: [_Pool, '*_miningsquared'],
  innopolistech: [_Pool, '*_innopolistech'],
  btclab: [_Pool, '*_btclab'],
  parasite: [_Pool, '*_parasite'],
  redrockpool: [_Pool, '*_redrockpool'],
  est3lar: [_Pool, '*_est3lar'],
  braiinssolo: [_Pool, '*_braiinssolo'],
  solopoolcom: [_Pool, '*_solopoolcom'],
  noderunners: [_Pool, '*_noderunners'],
  dmnd: [_Pool, '*_dmnd'],
  trustpool: [_Pool, '*_trustpool'],
  _2miners: [_Pool, '*_2miners'],
  concentration: [_Concentration, 'pools_block_count'],
  concentrationGrouped: [_Concentration, 'pools_antpool_group_as_one_block_count'],
  topPool: [_i15, 'top_*'],
  groups: [_Groups, '*_antpool_group_block_count'],
  stratumV2: [_StratumV2, 'stratum_v2_tagged_block_count'],
  btccom: [_Pool, '*_btccom', true],
});

/**
 * @typedef {{
 *   count: InputsFlowStats,
 *   perSecond: Windows<?PerSecond>,
 *   types: SpendableTypeSeries,
 *   signatures: InputSignatures,
 *   pubkeys: Pubkeys,
 *   nestedSegwit: NestedSegwit,
 *   multisig: Multisig,
 *   opcodes: Opcodes,
 *   p2trScriptPath: Flow<Count>,
 *   inscriptions: Flow<Count>,
 *   spentWithin: SpentWithin,
 *   sameBlock: Flow<Count>,
 *   oldestOutput: SeriesPattern26<TxOutIndex>,
 *   oldestOutputHeight: SeriesPattern26<Height>,
 *   coinbaseWitness: CumulativeFlow,
 *   spentTxoutHeight: SeriesPattern29<Height>,
 * }} Inputs
 */
const _Inputs = _s({
  count: [_InputsFlowStats, 'input_*'],
  perSecond: [_Windows, 'inputs_per_second'],
  types: [_SpendableTypeSeries, 'input'],
  signatures: [_InputSignatures, 'signature'],
  pubkeys: [_Pubkeys, 'pubkey_in_input_*'],
  nestedSegwit: [_NestedSegwit, 'input_*'],
  multisig: [_Multisig, 'multisig_input_*'],
  opcodes: [_Opcodes, 'in_input_*'],
  p2trScriptPath: [_Flow, 'p2tr_script_path_input_*'],
  inscriptions: [_Flow, 'inscription_input_*'],
  spentWithin: [_SpentWithin, 'spent_utxo_*'],
  sameBlock: [_Flow, 'same_block_spent_utxo_*'],
  oldestOutput: [_i26, 'oldest_spent_txout_index'],
  oldestOutputHeight: [_i26, 'oldest_spent_txout_height'],
  coinbaseWitness: [_CumulativeFlow, 'coinbase_witness_block_*'],
  spentTxoutHeight: [_i29, 'spent_txout_height'],
});

/**
 * @typedef {{
 *   nonzero: CumulativeFlow,
 *   bip54: CumulativeFlow,
 * }} CoinbaseLocktime
 */
const _CoinbaseLocktime = _s({
  nonzero: [_CumulativeFlow, 'nonzero_*'],
  bip54: [_CumulativeFlow, 'bip54_*'],
});

/**
 * @typedef {{
 *   v2: CumulativeFlow,
 *   v3: CumulativeFlow,
 *   v4: CumulativeFlow,
 * }} VersionNumbers
 */
const _VersionNumbers = _s({
  v2: [_CumulativeFlow, 'version_2_*'],
  v3: [_CumulativeFlow, 'version_3_*'],
  v4: [_CumulativeFlow, 'version_4_*'],
});

/**
 * @typedef {{
 *   bit0: CumulativeFlow,
 *   bit1: CumulativeFlow,
 *   bit2: CumulativeFlow,
 *   bit3: CumulativeFlow,
 *   bit4: CumulativeFlow,
 *   bit5: CumulativeFlow,
 *   bit6: CumulativeFlow,
 *   bit7: CumulativeFlow,
 *   bit8: CumulativeFlow,
 *   bit9: CumulativeFlow,
 *   bit10: CumulativeFlow,
 *   bit11: CumulativeFlow,
 *   bit12: CumulativeFlow,
 * }} VersionBits
 */
const _VersionBits = _s({
  bit0: [_CumulativeFlow, '*_0_block_count'],
  bit1: [_CumulativeFlow, '*_1_block_count'],
  bit2: [_CumulativeFlow, '*_2_block_count'],
  bit3: [_CumulativeFlow, '*_3_block_count'],
  bit4: [_CumulativeFlow, '*_4_block_count'],
  bit5: [_CumulativeFlow, '*_5_block_count'],
  bit6: [_CumulativeFlow, '*_6_block_count'],
  bit7: [_CumulativeFlow, '*_7_block_count'],
  bit8: [_CumulativeFlow, '*_8_block_count'],
  bit9: [_CumulativeFlow, '*_9_block_count'],
  bit10: [_CumulativeFlow, '*_10_block_count'],
  bit11: [_CumulativeFlow, '*_11_block_count'],
  bit12: [_CumulativeFlow, '*_12_block_count'],
});

/**
 * @typedef {{
 *   count: CumulativeFlow,
 *   interval: Averaged,
 *   size: FlowStats<Bytes, ?BytesFract>,
 *   weight: FlowStats<Weight, ?WeightFract>,
 *   sigopCost: Flow<SigOps>,
 *   fullness: Fullness,
 *   difficulty: BlocksDifficulty,
 *   halving: Halving,
 *   emptyCount: CumulativeFlow,
 *   work: Flow<?Work>,
 *   versionBits: VersionBits,
 *   versionNumbers: VersionNumbers,
 *   coinbaseLocktime: CoinbaseLocktime,
 *   coinbaseExtraNonce: SeriesPattern26<Count>,
 * }} Blocks
 */
const _Blocks = _s({
  count: [_CumulativeFlow, '*_count'],
  interval: [_Averaged, '*_interval'],
  size: [_FlowStats, '*_size'],
  weight: [_FlowStats, '*_weight'],
  sigopCost: [_Flow, '*_sigop_cost'],
  fullness: [_Fullness, '*_fullness'],
  difficulty: [_BlocksDifficulty, 'difficulty'],
  halving: [_Halving, 'halving'],
  emptyCount: [_CumulativeFlow, 'empty_*_count'],
  work: [_Flow, '*_work'],
  versionBits: [_VersionBits, 'version_bit'],
  versionNumbers: [_VersionNumbers, 'or_higher_*_count'],
  coinbaseLocktime: [_CoinbaseLocktime, 'coinbase_locktime_*_count'],
  coinbaseExtraNonce: [_i26, 'coinbase_extra_nonce'],
});

/**
 * @typedef {{
 *   open: SeriesPattern4<?Dollars>,
 *   high: SeriesPattern4<?Dollars>,
 *   low: SeriesPattern4<?Dollars>,
 *   close: SeriesPattern4<?Dollars>,
 *   ohlc: SeriesPattern6<OHLCDollars>,
 *   spot: SeriesPattern1<?Dollars>,
 *   satsPerDollar: SeriesPattern3<Sats>,
 * }} Price
 */
const _Price = _s({
  open: [_i4, '*_open'],
  high: [_i4, '*_high'],
  low: [_i4, '*_low'],
  close: [_i4, '*_close'],
  ohlc: [_i6, '*_ohlc'],
  spot: [_i1, '*'],
  satsPerDollar: [_i3, 'sats_per_dollar'],
});

/**
 * @typedef {{
 *   monotonic: SeriesPattern25<Timestamp>,
 *   periodStart: SeriesPattern4<Timestamp>,
 * }} Timestamps
 */
const _Timestamps = _s({
  monotonic: [_i25, '*_monotonic'],
  periodStart: [_i4, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern30<TxOutIndex>,
 * }} TxoutIndex
 */
const _TxoutIndex = _s({
  identity: [_i30, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern28<TxInIndex>,
 * }} TxinIndex
 */
const _TxinIndex = _s({
  identity: [_i28, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern27<TxIndex>,
 *   inputCount: SeriesPattern27<Count>,
 *   outputCount: SeriesPattern27<Count>,
 * }} MappingsTxIndex
 */
const _MappingsTxIndex = _s({
  identity: [_i27, '*_index'],
  inputCount: [_i27, '*_input_count'],
  outputCount: [_i27, '*_output_count'],
});

/**
 * @typedef {{
 *   date: SeriesPattern22<Date>,
 *   firstHeight: SeriesPattern22<Height>,
 * }} MappingsYear10
 */
const _MappingsYear10 = _s({
  date: [_i22, '*'],
  firstHeight: [_i22, 'first_height'],
});

/**
 * @typedef {{
 *   date: SeriesPattern21<Date>,
 *   firstHeight: SeriesPattern21<Height>,
 * }} MappingsYear1
 */
const _MappingsYear1 = _s({
  date: [_i21, '*'],
  firstHeight: [_i21, 'first_height'],
});

/**
 * @typedef {{
 *   date: SeriesPattern20<Date>,
 *   firstHeight: SeriesPattern20<Height>,
 * }} MappingsMonth6
 */
const _MappingsMonth6 = _s({
  date: [_i20, '*'],
  firstHeight: [_i20, 'first_height'],
});

/**
 * @typedef {{
 *   date: SeriesPattern19<Date>,
 *   firstHeight: SeriesPattern19<Height>,
 * }} MappingsMonth3
 */
const _MappingsMonth3 = _s({
  date: [_i19, '*'],
  firstHeight: [_i19, 'first_height'],
});

/**
 * @typedef {{
 *   date: SeriesPattern18<Date>,
 *   firstHeight: SeriesPattern18<Height>,
 * }} MappingsMonth1
 */
const _MappingsMonth1 = _s({
  date: [_i18, '*'],
  firstHeight: [_i18, 'first_height'],
});

/**
 * @typedef {{
 *   date: SeriesPattern17<Date>,
 *   firstHeight: SeriesPattern17<Height>,
 * }} MappingsWeek1
 */
const _MappingsWeek1 = _s({
  date: [_i17, '*'],
  firstHeight: [_i17, 'first_height'],
});

/**
 * @typedef {{
 *   date: SeriesPattern16<Date>,
 *   firstHeight: SeriesPattern16<Height>,
 * }} MappingsDay3
 */
const _MappingsDay3 = _s({
  date: [_i16, '*'],
  firstHeight: [_i16, 'first_height'],
});

/**
 * @typedef {{
 *   date: SeriesPattern15<Date>,
 *   firstHeight: SeriesPattern15<Height>,
 * }} MappingsDay1
 */
const _MappingsDay1 = _s({
  date: [_i15, '*'],
  firstHeight: [_i15, 'first_height'],
});

/**
 * @typedef {{
 *   firstHeight: SeriesPattern14<Height>,
 * }} MappingsHour12
 */
const _MappingsHour12 = _s({
  firstHeight: [_i14, '*'],
});

/**
 * @typedef {{
 *   firstHeight: SeriesPattern13<Height>,
 * }} MappingsHour4
 */
const _MappingsHour4 = _s({
  firstHeight: [_i13, '*'],
});

/**
 * @typedef {{
 *   firstHeight: SeriesPattern12<Height>,
 * }} MappingsHour1
 */
const _MappingsHour1 = _s({
  firstHeight: [_i12, '*'],
});

/**
 * @typedef {{
 *   firstHeight: SeriesPattern11<Height>,
 * }} MappingsMinute30
 */
const _MappingsMinute30 = _s({
  firstHeight: [_i11, '*'],
});

/**
 * @typedef {{
 *   firstHeight: SeriesPattern10<Height>,
 * }} MappingsMinute10
 */
const _MappingsMinute10 = _s({
  firstHeight: [_i10, '*'],
});

/**
 * @typedef {{
 *   firstHeight: SeriesPattern23<Height>,
 * }} MappingsHalvingEpoch
 */
const _MappingsHalvingEpoch = _s({
  firstHeight: [_i23, '*'],
});

/**
 * @typedef {{
 *   firstHeight: SeriesPattern24<Height>,
 * }} MappingsDifficultyEpoch
 */
const _MappingsDifficultyEpoch = _s({
  firstHeight: [_i24, '*'],
});

/**
 * @typedef {{
 *   minute10: SeriesPattern25<Minute10>,
 *   minute30: SeriesPattern25<Minute30>,
 *   hour1: SeriesPattern25<Hour1>,
 *   hour4: SeriesPattern25<Hour4>,
 *   hour12: SeriesPattern25<Hour12>,
 *   day1: SeriesPattern25<Day1>,
 *   day3: SeriesPattern25<Day3>,
 *   difficultyEpoch: SeriesPattern25<DifficultyEpoch>,
 *   halvingEpoch: SeriesPattern25<HalvingEpoch>,
 *   week1: SeriesPattern25<Week1>,
 *   month1: SeriesPattern25<Month1>,
 *   month3: SeriesPattern25<Month3>,
 *   month6: SeriesPattern25<Month6>,
 *   year1: SeriesPattern25<Year1>,
 *   year10: SeriesPattern25<Year10>,
 * }} MappingsHeight
 */
const _MappingsHeight = _s({
  minute10: [_i25, '*_minute10'],
  minute30: [_i25, '*_minute30'],
  hour1: [_i25, '*_hour1'],
  hour4: [_i25, '*_hour4'],
  hour12: [_i25, '*_hour12'],
  day1: [_i25, '*_day1'],
  day3: [_i25, '*_day3'],
  difficultyEpoch: [_i25, 'difficulty_epoch'],
  halvingEpoch: [_i25, 'halving_epoch'],
  week1: [_i25, '*_week1'],
  month1: [_i25, '*_month1'],
  month3: [_i25, '*_month3'],
  month6: [_i25, '*_month6'],
  year1: [_i25, '*_year1'],
  year10: [_i25, '*_year10'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern33<OpReturnOutputIndex>,
 * }} MappingsOpReturn
 */
const _MappingsOpReturn = _s({
  identity: [_i33, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern43<UnknownScriptOutputIndex>,
 * }} MappingsUnknownScript
 */
const _MappingsUnknownScript = _s({
  identity: [_i43, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern32<EmptyScriptOutputIndex>,
 * }} EmptyScript
 */
const _EmptyScript = _s({
  identity: [_i32, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern35<P2MSOutputIndex>,
 * }} MappingsP2ms
 */
const _MappingsP2ms = _s({
  identity: [_i35, '*'],
});

/**
 * @typedef {{
 *   p2ms: MappingsP2ms,
 *   emptyScript: EmptyScript,
 *   unknownScript: MappingsUnknownScript,
 *   opReturn: MappingsOpReturn,
 * }} Script
 */
const _Script = _s({
  p2ms: [_MappingsP2ms, 'p2ms_*'],
  emptyScript: [_EmptyScript, 'empty_script_*'],
  unknownScript: [_MappingsUnknownScript, 'unknown_script_*'],
  opReturn: [_MappingsOpReturn, 'op_return_*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern34<P2AAddressIndex>,
 *   address: SeriesPattern34<Address>,
 * }} MappingsP2a
 */
const _MappingsP2a = _s({
  identity: [_i34, '*_index'],
  address: [_i34, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern40<P2TRAddressIndex>,
 *   address: SeriesPattern40<Address>,
 * }} MappingsP2tr
 */
const _MappingsP2tr = _s({
  identity: [_i40, '*_index'],
  address: [_i40, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern42<P2WSHAddressIndex>,
 *   address: SeriesPattern42<Address>,
 * }} MappingsP2wsh
 */
const _MappingsP2wsh = _s({
  identity: [_i42, '*_index'],
  address: [_i42, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern41<P2WPKHAddressIndex>,
 *   address: SeriesPattern41<Address>,
 * }} MappingsP2wpkh
 */
const _MappingsP2wpkh = _s({
  identity: [_i41, '*_index'],
  address: [_i41, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern39<P2SHAddressIndex>,
 *   address: SeriesPattern39<Address>,
 * }} MappingsP2sh
 */
const _MappingsP2sh = _s({
  identity: [_i39, '*_index'],
  address: [_i39, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern38<P2PKHAddressIndex>,
 *   address: SeriesPattern38<Address>,
 * }} MappingsP2pkh
 */
const _MappingsP2pkh = _s({
  identity: [_i38, '*_index'],
  address: [_i38, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern36<P2PK33AddressIndex>,
 *   address: SeriesPattern36<Address>,
 * }} MappingsP2pk33
 */
const _MappingsP2pk33 = _s({
  identity: [_i36, '*_index'],
  address: [_i36, '*'],
});

/**
 * @typedef {{
 *   identity: SeriesPattern37<P2PK65AddressIndex>,
 *   address: SeriesPattern37<Address>,
 * }} MappingsP2pk65
 */
const _MappingsP2pk65 = _s({
  identity: [_i37, '*_index'],
  address: [_i37, '*'],
});

/**
 * @typedef {{
 *   firstIndex: SeriesPattern25<OpReturnOutputIndex>,
 *   txIndex: SeriesPattern33<TxIndex>,
 *   protocol: SeriesPattern33<OpReturnKind>,
 *   postOpReturnBytes: SeriesPattern33<Bytes>,
 * }} IndexerOpReturn
 */
const _IndexerOpReturn = _s({
  firstIndex: [_i25, 'first_*_output_index'],
  txIndex: [_i33, '*_output_tx_index'],
  protocol: [_i33, '*_protocol'],
  postOpReturnBytes: [_i33, 'post_*_bytes'],
});

/**
 * @typedef {{
 *   firstIndex: SeriesPattern25<UnknownScriptOutputIndex>,
 *   txIndex: SeriesPattern43<TxIndex>,
 *   legacySigopCost: SeriesPattern43<SigOps>,
 * }} IndexerUnknownScript
 */
const _IndexerUnknownScript = _s({
  firstIndex: [_i25, 'first_*_output_index'],
  txIndex: [_i43, '*_output_tx_index'],
  legacySigopCost: [_i43, '*_legacy_sigop_cost'],
});

/**
 * @typedef {{
 *   firstIndex: SeriesPattern25<EmptyScriptOutputIndex>,
 *   txIndex: SeriesPattern32<TxIndex>,
 * }} ScriptType
 */
const _ScriptType = _s({
  firstIndex: [_i25, 'first_*_index'],
  txIndex: [_i32, '*_tx_index'],
});

/**
 * @typedef {{
 *   firstIndex: SeriesPattern25<P2MSOutputIndex>,
 *   txIndex: SeriesPattern35<TxIndex>,
 *   legacySigopCost: SeriesPattern35<SigOps>,
 * }} IndexerP2ms
 */
const _IndexerP2ms = _s({
  firstIndex: [_i25, 'first_*_output_index'],
  txIndex: [_i35, '*_output_tx_index'],
  legacySigopCost: [_i35, '*_legacy_sigop_cost'],
});

/**
 * @typedef {{
 *   p2ms: IndexerP2ms,
 *   emptyScript: ScriptType,
 *   unknownScript: IndexerUnknownScript,
 * }} Scripts
 */
const _Scripts = _s({
  p2ms: [_IndexerP2ms, 'p2ms'],
  emptyScript: [_ScriptType, 'empty_*_output'],
  unknownScript: [_IndexerUnknownScript, 'unknown_*'],
});

/**
 * @typedef {{
 *   firstIndex: SeriesPattern25<P2AAddressIndex>,
 *   bytes: SeriesPattern34<P2ABytes>,
 * }} IndexerP2a
 */
const _IndexerP2a = _s({
  firstIndex: [_i25, 'first_*_address_index'],
  bytes: [_i34, '*_bytes'],
});

/**
 * @typedef {{
 *   firstIndex: SeriesPattern25<P2TRAddressIndex>,
 *   bytes: SeriesPattern40<P2TRBytes>,
 * }} IndexerP2tr
 */
const _IndexerP2tr = _s({
  firstIndex: [_i25, 'first_*_address_index'],
  bytes: [_i40, '*_bytes'],
});

/**
 * @typedef {{
 *   firstIndex: SeriesPattern25<P2WSHAddressIndex>,
 *   bytes: SeriesPattern42<P2WSHBytes>,
 * }} IndexerP2wsh
 */
const _IndexerP2wsh = _s({
  firstIndex: [_i25, 'first_*_address_index'],
  bytes: [_i42, '*_bytes'],
});

/**
 * @typedef {{
 *   firstIndex: SeriesPattern25<P2WPKHAddressIndex>,
 *   bytes: SeriesPattern41<P2WPKHBytes>,
 * }} IndexerP2wpkh
 */
const _IndexerP2wpkh = _s({
  firstIndex: [_i25, 'first_*_address_index'],
  bytes: [_i41, '*_bytes'],
});

/**
 * @typedef {{
 *   firstIndex: SeriesPattern25<P2SHAddressIndex>,
 *   bytes: SeriesPattern39<P2SHBytes>,
 * }} IndexerP2sh
 */
const _IndexerP2sh = _s({
  firstIndex: [_i25, 'first_*_address_index'],
  bytes: [_i39, '*_bytes'],
});

/**
 * @typedef {{
 *   firstIndex: SeriesPattern25<P2PKHAddressIndex>,
 *   bytes: SeriesPattern38<P2PKHBytes>,
 * }} IndexerP2pkh
 */
const _IndexerP2pkh = _s({
  firstIndex: [_i25, 'first_*_address_index'],
  bytes: [_i38, '*_bytes'],
});

/**
 * @typedef {{
 *   firstIndex: SeriesPattern25<P2PK33AddressIndex>,
 *   bytes: SeriesPattern36<P2PK33Bytes>,
 * }} IndexerP2pk33
 */
const _IndexerP2pk33 = _s({
  firstIndex: [_i25, 'first_*_address_index'],
  bytes: [_i36, '*_bytes'],
});

/**
 * @typedef {{
 *   firstIndex: SeriesPattern25<P2PK65AddressIndex>,
 *   bytes: SeriesPattern37<P2PK65Bytes>,
 * }} IndexerP2pk65
 */
const _IndexerP2pk65 = _s({
  firstIndex: [_i25, 'first_*_address_index'],
  bytes: [_i37, '*_bytes'],
});

/**
 * @template A, B, C, D, E, F, G, H
 * @typedef {{
 *   p2pk65: A,
 *   p2pk33: B,
 *   p2pkh: C,
 *   p2sh: D,
 *   p2wpkh: E,
 *   p2wsh: F,
 *   p2tr: G,
 *   p2a: H,
 * }} Addrs
 */
/** @type {_Make} */
const _Addrs = (c, b, f0, f1, f2, f3, f4, f5, f6, f7) => _n(c, b, {
  p2pk65: [f0, 'p2pk65_*'],
  p2pk33: [f1, 'p2pk33_*'],
  p2pkh: [f2, 'p2pkh_*'],
  p2sh: [f3, 'p2sh_*'],
  p2wpkh: [f4, 'p2wpkh_*'],
  p2wsh: [f5, 'p2wsh_*'],
  p2tr: [f6, 'p2tr_*'],
  p2a: [f7, 'p2a_*'],
});

/**
 * @typedef {{
 *   addresses: Addrs<MappingsP2pk65, MappingsP2pk33, MappingsP2pkh, MappingsP2sh, MappingsP2wpkh, MappingsP2wsh, MappingsP2tr, MappingsP2a>,
 *   scripts: Script,
 *   height: MappingsHeight,
 *   difficultyEpoch: MappingsDifficultyEpoch,
 *   halvingEpoch: MappingsHalvingEpoch,
 *   minute10: MappingsMinute10,
 *   minute30: MappingsMinute30,
 *   hour1: MappingsHour1,
 *   hour4: MappingsHour4,
 *   hour12: MappingsHour12,
 *   day1: MappingsDay1,
 *   day3: MappingsDay3,
 *   week1: MappingsWeek1,
 *   month1: MappingsMonth1,
 *   month3: MappingsMonth3,
 *   month6: MappingsMonth6,
 *   year1: MappingsYear1,
 *   year10: MappingsYear10,
 *   txIndex: MappingsTxIndex,
 *   txinIndex: TxinIndex,
 *   txoutIndex: TxoutIndex,
 *   timestamp: Timestamps,
 * }} Mappings
 */
const _Mappings = _s({
  addresses: [(c, b) => _Addrs(c, b, _MappingsP2pk65, _MappingsP2pk33, _MappingsP2pkh, _MappingsP2sh, _MappingsP2wpkh, _MappingsP2wsh, _MappingsP2tr, _MappingsP2a), 'address'],
  scripts: [_Script, 'output_index'],
  height: [_MappingsHeight, 'block'],
  difficultyEpoch: [_MappingsDifficultyEpoch, 'first_height'],
  halvingEpoch: [_MappingsHalvingEpoch, 'first_height'],
  minute10: [_MappingsMinute10, 'first_height'],
  minute30: [_MappingsMinute30, 'first_height'],
  hour1: [_MappingsHour1, 'first_height'],
  hour4: [_MappingsHour4, 'first_height'],
  hour12: [_MappingsHour12, 'first_height'],
  day1: [_MappingsDay1, '*'],
  day3: [_MappingsDay3, '*'],
  week1: [_MappingsWeek1, '*'],
  month1: [_MappingsMonth1, '*'],
  month3: [_MappingsMonth3, '*'],
  month6: [_MappingsMonth6, '*'],
  year1: [_MappingsYear1, '*'],
  year10: [_MappingsYear10, '*'],
  txIndex: [_MappingsTxIndex, 'tx'],
  txinIndex: [_TxinIndex, 'txin_index'],
  txoutIndex: [_TxoutIndex, 'txout_index'],
  timestamp: [_Timestamps, 'timestamp'],
});

/**
 * @typedef {{
 *   firstTxoutIndex: SeriesPattern25<TxOutIndex>,
 *   value: SeriesPattern30<Sats>,
 *   outputType: SeriesPattern30<OutputType>,
 *   typeIndex: SeriesPattern30<TypeIndex>,
 * }} IndexerOutputs
 */
const _IndexerOutputs = _s({
  firstTxoutIndex: [_i25, 'first_txout_index'],
  value: [_i30, '*_value'],
  outputType: [_i30, '*_type'],
  typeIndex: [_i30, 'type_index'],
});

/**
 * @typedef {{
 *   firstTxinIndex: SeriesPattern25<TxInIndex>,
 *   outpoint: SeriesPattern29<OutPoint>,
 *   txoutIndex: SeriesPattern29<TxOutIndex>,
 *   txIndex: SeriesPattern28<TxIndex>,
 *   outputType: SeriesPattern28<OutputType>,
 *   typeIndex: SeriesPattern29<TypeIndex>,
 *   value: SeriesPattern28<Sats>,
 * }} IndexerInputs
 */
const _IndexerInputs = _s({
  firstTxinIndex: [_i25, 'first_txin_*'],
  outpoint: [_i29, 'outpoint'],
  txoutIndex: [_i29, 'spent_txout_*'],
  txIndex: [_i28, 'input_tx_*'],
  outputType: [_i28, 'output_type'],
  typeIndex: [_i29, 'type_*'],
  value: [_i28, 'input_value'],
});

/**
 * @typedef {{
 *   block: SeriesPattern25<Count>,
 * }} CountSeries
 */
const _CountSeries = _s({
  block: [_i25, '*'],
});

/**
 * @template A
 * @typedef {{
 *   v1: A,
 *   v2: A,
 *   v3: A,
 *   other: A,
 * }} VersionCount
 */
/** @type {_Make} */
const _VersionCount = (c, b, f0) => _n(c, b, {
  v1: [f0, 'v1_*'],
  v2: [f0, 'v2_*'],
  v3: [f0, 'v3_*'],
  other: [f0, 'other_version_*'],
});

/**
 * @typedef {{
 *   count: InputsFlowStats,
 *   plain: TxCount,
 *   features: Features,
 *   vsize: Vsize,
 *   fees: Fees,
 *   inscription: Inscription,
 *   patterns: Patterns,
 *   nonstandard: TransactionsFlagged,
 *   versions: VersionCount<TxCount>,
 *   transferVolume: ValueFlow,
 *   payments: Payments,
 *   timelocks: Timelocks,
 *   spending: Spending,
 *   ephemeralDust: Flow<Count>,
 *   sameBlockSpending: Flow<Count>,
 *   perSecond: Windows<?PerSecond>,
 * }} Transactions
 */
const _Transactions = _s({
  count: [_InputsFlowStats, '*_count'],
  plain: [_TxCount, 'plain_*'],
  features: [_Features, '*'],
  vsize: [_Vsize, '*_vsize'],
  fees: [_Fees, '*'],
  inscription: [_Inscription, 'inscription'],
  patterns: [_Patterns, 'coinjoin'],
  nonstandard: [_TransactionsFlagged, 'nonstandard'],
  versions: [(c, b) => _VersionCount(c, b, _TxCount), '*'],
  transferVolume: [_ValueFlow, 'transfer_volume'],
  payments: [_Payments, 'payment_count'],
  timelocks: [_Timelocks, 'locktime_*_count'],
  spending: [_Spending, 'spending_*_count'],
  ephemeralDust: [_Flow, 'ephemeral_dust_spending_*_count'],
  sameBlockSpending: [_Flow, 'same_block_spending_*_count'],
  perSecond: [_Windows, '*_per_second'],
});

/**
 * @typedef {{
 *   flag: SeriesPattern27<Boolean>,
 *   block: SeriesPattern25<Count>,
 * }} IndexerFeature
 */
const _IndexerFeature = _s({
  flag: [_i27, 'is_*'],
  block: [_i25, '*_tx_count'],
});

/**
 * @typedef {{
 *   flag: SeriesPattern27<Boolean>,
 *   block: SeriesPattern25<Count>,
 * }} Feature
 */
const _Feature = _s({
  flag: [_i27, 'has_*'],
  block: [_i25, '*_tx_count'],
});

/**
 * @typedef {{
 *   p2pk: Feature,
 *   p2pkh: Feature,
 *   p2ms: Feature,
 *   p2sh: Feature,
 *   p2wpkh: Feature,
 *   p2wsh: Feature,
 *   p2tr: Feature,
 *   p2a: Feature,
 *   emptyScript: Feature,
 *   unknownScript: Feature,
 *   postQuantumScript: Feature,
 *   opReturn: Feature,
 *   fakePubkey: Feature,
 *   fakeScripthash: Feature,
 *   inscription: Feature,
 *   annex: Feature,
 *   sighashAll: Feature,
 *   sighashNone: Feature,
 *   sighashSingle: Feature,
 *   sighashDefault: Feature,
 *   sighashAnyoneCanPay: Feature,
 *   rbfSignaling: IndexerFeature,
 *   dustOutput: Feature,
 *   epobc: IndexerFeature,
 *   oneInput: CountSeries,
 *   oneOutput: CountSeries,
 * }} TransactionFeatures
 */
const _TransactionFeatures = _s({
  p2pk: [_Feature, 'p2pk'],
  p2pkh: [_Feature, 'p2pkh'],
  p2ms: [_Feature, 'p2ms'],
  p2sh: [_Feature, 'p2sh'],
  p2wpkh: [_Feature, 'p2wpkh'],
  p2wsh: [_Feature, 'p2wsh'],
  p2tr: [_Feature, 'p2tr'],
  p2a: [_Feature, 'p2a'],
  emptyScript: [_Feature, 'empty_script'],
  unknownScript: [_Feature, 'unknown_script'],
  postQuantumScript: [_Feature, 'post_quantum_script'],
  opReturn: [_Feature, 'op_return'],
  fakePubkey: [_Feature, 'fake_pubkey'],
  fakeScripthash: [_Feature, 'fake_scripthash'],
  inscription: [_Feature, 'inscription'],
  annex: [_Feature, 'annex'],
  sighashAll: [_Feature, '*_all'],
  sighashNone: [_Feature, '*_none'],
  sighashSingle: [_Feature, '*_single'],
  sighashDefault: [_Feature, '*_default'],
  sighashAnyoneCanPay: [_Feature, '*_anyone_can_pay'],
  rbfSignaling: [_IndexerFeature, 'rbf_signaling'],
  dustOutput: [_Feature, 'dust_output'],
  epobc: [_IndexerFeature, 'epobc'],
  oneInput: [_CountSeries, 'one_input_tx_count'],
  oneOutput: [_CountSeries, 'one_output_tx_count'],
});

/**
 * @typedef {{
 *   firstTxIndex: SeriesPattern25<TxIndex>,
 *   txid: SeriesPattern27<Txid>,
 *   version: SeriesPattern27<TxVersion>,
 *   locktime: SeriesPattern27<RawLockTime>,
 *   weight: SeriesPattern27<Weight>,
 *   size: SeriesPattern27<Bytes>,
 *   sigopCost: SeriesPattern27<SigOps>,
 *   firstTxinIndex: SeriesPattern27<TxInIndex>,
 *   firstTxoutIndex: SeriesPattern27<TxOutIndex>,
 *   features: TransactionFeatures,
 *   versions: VersionCount<CountSeries>,
 * }} IndexerTransactions
 */
const _IndexerTransactions = _s({
  firstTxIndex: [_i25, 'first_*_index'],
  txid: [_i27, 'txid'],
  version: [_i27, '*_version'],
  locktime: [_i27, '*_locktime'],
  weight: [_i27, '*_weight'],
  size: [_i27, '*_size'],
  sigopCost: [_i27, '*_sigop_cost'],
  firstTxinIndex: [_i27, 'first_txin_index'],
  firstTxoutIndex: [_i27, 'first_txout_index'],
  features: [_TransactionFeatures, 'sighash'],
  versions: [(c, b) => _VersionCount(c, b, _CountSeries), '*_count'],
});

/**
 * @typedef {{
 *   blockhash: SeriesPattern25<BlockHash>,
 *   coinbaseTag: SeriesPattern25<CoinbaseTag>,
 *   timestamp: SeriesPattern25<Timestamp>,
 *   medianTime: SeriesPattern25<Timestamp>,
 *   size: SeriesPattern25<Bytes>,
 *   weight: SeriesPattern25<Weight>,
 *   segwitTxCount: SeriesPattern25<Count>,
 *   segwitTxSize: SeriesPattern25<Bytes>,
 *   segwitTxWeight: SeriesPattern25<Weight>,
 * }} IndexerBlocks
 */
const _IndexerBlocks = _s({
  blockhash: [_i25, 'blockhash'],
  coinbaseTag: [_i25, 'coinbase_tag'],
  timestamp: [_i25, 'timestamp'],
  medianTime: [_i25, 'median_time'],
  size: [_i25, 'block_size'],
  weight: [_i25, 'block_weight'],
  segwitTxCount: [_i25, '*_count'],
  segwitTxSize: [_i25, '*_size'],
  segwitTxWeight: [_i25, '*_weight'],
});

/**
 * @typedef {{
 *   blocks: IndexerBlocks,
 *   transactions: IndexerTransactions,
 *   inputs: IndexerInputs,
 *   outputs: IndexerOutputs,
 *   addresses: Addrs<IndexerP2pk65, IndexerP2pk33, IndexerP2pkh, IndexerP2sh, IndexerP2wpkh, IndexerP2wsh, IndexerP2tr, IndexerP2a>,
 *   scripts: Scripts,
 *   opReturn: IndexerOpReturn,
 * }} Indexer
 */
const _Indexer = _s({
  blocks: [_IndexerBlocks, 'segwit_*'],
  transactions: [_IndexerTransactions, '*'],
  inputs: [_IndexerInputs, 'index'],
  outputs: [_IndexerOutputs, 'output'],
  addresses: [(c, b) => _Addrs(c, b, _IndexerP2pk65, _IndexerP2pk33, _IndexerP2pkh, _IndexerP2sh, _IndexerP2wpkh, _IndexerP2wsh, _IndexerP2tr, _IndexerP2a), ''],
  scripts: [_Scripts, 'script'],
  opReturn: [_IndexerOpReturn, 'op_return'],
});

/**
 * @typedef {{
 *   indexer: Indexer,
 *   mappings: Mappings,
 *   price: Price,
 *   blocks: Blocks,
 *   inputs: Inputs,
 *   outputs: Outputs,
 *   transactions: Transactions,
 *   mining: Mining,
 *   opReturn: OpReturn,
 *   pools: Pools,
 *   patoshi: Patoshi,
 *   utxoSet: UtxoSetSeries,
 *   market: Market,
 *   age: Age,
 *   utxos: Utxos,
 *   addresses: Addresses,
 *   holders: Holders,
 *   entry: Entry,
 *   profitability: Profitability,
 *   supply: Supply,
 *   cointime: Cointime,
 *   coinflow: Coinflow,
 *   bedrock: Bedrock,
 *   rarityMeter: RarityMeter,
 * }} SeriesTree
 */
const _SeriesTree = _s({
  indexer: [_Indexer, 'tx'],
  mappings: [_Mappings, 'date'],
  price: [_Price, 'price'],
  blocks: [_Blocks, 'block'],
  inputs: [_Inputs, 'count'],
  outputs: [_Outputs, 'output'],
  transactions: [_Transactions, 'tx'],
  mining: [_Mining, 'hash'],
  opReturn: [_OpReturn, 'op_return'],
  pools: [_Pools, 'pool'],
  patoshi: [_Patoshi, 'patoshi'],
  utxoSet: [_UtxoSetSeries, 'circulating_supply'],
  market: [_Market, 'price'],
  age: [_Age, 'age'],
  utxos: [_Utxos, 'amount'],
  addresses: [_Addresses, 'address'],
  holders: [_Holders, 'age'],
  entry: [_Entry, 'entry'],
  profitability: [_Profitability, 'sth'],
  supply: [_Supply, 'supply'],
  cointime: [_Cointime, 'age'],
  coinflow: [_Coinflow, 'age'],
  bedrock: [_Bedrock, 'bedrock'],
  rarityMeter: [_RarityMeter, 'rarity'],
});

/**
 * Deprecated. Use `Reuse`: the same type under its current name, with every field it had.
 * @typedef {Reuse} Exposed
 */

/**
 * Deprecated. Use `ReusedEvents`: the same type under its current name, with every field it had.
 * @typedef {ReusedEvents} AddressesReuseEvents
 */

/**
 * Deprecated. Use `AwakeEntrySupply`: the same type under its current name, with every field it had.
 * @template A
 * @typedef {AwakeEntrySupply<A>} EntrySupply
 */

/**
 * Deprecated. Use `AwakeEntryCapital`: the same type under its current name, with every field it had.
 * @typedef {AwakeEntryCapital} EntryCapital
 */

/**
 * Deprecated. Use `AwakeEntrySupplyBetweenP95AndP98Floors`: the same type under its current name, with every field it had.
 * @typedef {AwakeEntrySupplyBetweenP95AndP98Floors} AwakeEntrySupplyBelowP99_9Floor
 */

/**
 * Deprecated. Use `MobileEntrySupplyBetweenP95AndP98Floors`: the same type under its current name, with every field it had.
 * @typedef {MobileEntrySupplyBetweenP95AndP98Floors} MobileEntrySupplyBelowP99_9Floor
 */

/**
 * Deprecated. Use `UnweightedEntrySupplyBetweenP95AndP98Floors`: the same type under its current name, with every field it had.
 * @typedef {UnweightedEntrySupplyBetweenP95AndP98Floors} UnweightedEntrySupplyBelowP99_9Floor
 */

/**
 * A method per API endpoint, and the typed series tree.
 * @extends BitviewClientBase
 */
class BitviewClient extends BitviewClientBase {
  VERSION = "v2026.12.6";

  /** The client's content stamp: the SHA-256 of `core.js`, then this file with this value empty, so any other byte of either changes it. */
  static HASH = "fbb439bb930c0db25f554e6d6b8a6e48feecee60f982b08a4d0e679b9926df3f";

  INDEXES = /** @type {const} */ ([
    "minute10",
    "minute30",
    "hour1",
    "hour4",
    "hour12",
    "day1",
    "day3",
    "week1",
    "month1",
    "month3",
    "month6",
    "year1",
    "year10",
    "halving_epoch",
    "difficulty_epoch",
    "height",
    "tx_index",
    "txin_index",
    "txout_index",
    "empty_script_output_index",
    "op_return_output_index",
    "p2a_address_index",
    "p2ms_output_index",
    "p2pk33_address_index",
    "p2pk65_address_index",
    "p2pkh_address_index",
    "p2sh_address_index",
    "p2tr_address_index",
    "p2wpkh_address_index",
    "p2wsh_address_index",
    "unknown_script_output_index"
  ]);

  POOL_SLUG_TO_NAME = /** @type {const} */ ({
    "175btc": "175btc",
    "1hash": "1Hash",
    "1m1x": "1M1X",
    "1thash": "1THash",
    "21inc": "21 Inc.",
    "2miners": "2Miners",
    "50btc": "50BTC",
    "58coin": "58COIN",
    "7pool": "7pool",
    "8baochi": "8baochi",
    "aaopool": "AAO Pool",
    "antpool": "AntPool",
    "arkpool": "ArkPool",
    "asicminer": "ASICMiner",
    "axbt": "A-XBT",
    "batpool": "BATPOOL",
    "bcmonster": "BCMonster",
    "bcpoolio": "bcpool.io",
    "binancepool": "Binance Pool",
    "bitalo": "Bitalo",
    "bitclub": "BitClub",
    "bitcoinaffiliatenetwork": "Bitcoin Affiliate Network",
    "bitcoincom": "Bitcoin.com",
    "bitcoinindia": "Bitcoin India",
    "bitcoinindiapool": "BitcoinIndia",
    "bitcoinrussia": "BitcoinRussia",
    "bitcoinukraine": "Bitcoin-Ukraine",
    "bitfarms": "Bitfarms",
    "bitfufupool": "BitFuFuPool",
    "bitfury": "BitFury",
    "bitminter": "BitMinter",
    "bitparking": "Bitparking",
    "bitsolo": "Bitsolo",
    "bixin": "Bixin",
    "blockfills": "BlockFills",
    "braiinspool": "Braiins Pool",
    "braiinssolo": "Braiins Solo",
    "bravomining": "Bravo Mining",
    "btcc": "BTCC",
    "btcdig": "BTCDig",
    "btcguild": "BTC Guild",
    "btclab": "BTCLab",
    "btcmp": "BTCMP",
    "btcnuggets": "BTC Nuggets",
    "btcpoolparty": "BTC Pool Party",
    "btcserv": "BTCServ",
    "btctop": "BTC.TOP",
    "btpool": "BTPOOL",
    "bwpool": "BWPool",
    "bytepool": "BytePool",
    "canoe": "CANOE",
    "canoepool": "CanoePool",
    "carbonnegative": "Carbon Negative",
    "ckpool": "CKPool",
    "cloudhashing": "CloudHashing",
    "cloverpool": "CloverPool",
    "coinlab": "CoinLab",
    "cointerra": "Cointerra",
    "connectbtc": "ConnectBTC",
    "dcex": "DCEX",
    "dcexploration": "DCExploration",
    "digitalbtc": "digitalBTC",
    "digitalxmintsy": "digitalX Mintsy",
    "dmnd": "DMND",
    "dpool": "DPOOL",
    "eclipsemc": "EclipseMC",
    "ekanembtc": "EkanemBTC",
    "eligius": "Eligius",
    "emcdpool": "EMCDPool",
    "entrustcharitypool": "Entrust Charity Pool",
    "eobot": "Eobot",
    "est3lar": "Est3lar",
    "exxbw": "EXX&BW",
    "f2pool": "F2Pool",
    "foundryusa": "Foundry USA",
    "futurebitapollosolo": "FutureBit Apollo Solo",
    "gbminers": "GBMiners",
    "gdpool": "GDPool",
    "ghashio": "GHash.IO",
    "givemecoins": "Give Me Coins",
    "gogreenlight": "GoGreenLight",
    "haominer": "haominer",
    "haozhuzhu": "HAOZHUZHU",
    "hashbx": "HashBX",
    "hashpool": "HASHPOOL",
    "helix": "Helix",
    "hhtt": "HHTT",
    "hotpool": "HotPool",
    "hummerpool": "Hummerpool",
    "huobipool": "Huobi.pool",
    "innopolistech": "Innopolis Tech",
    "kanopool": "KanoPool",
    "kncminer": "KnCMiner",
    "kucoinpool": "KuCoinPool",
    "lubiancom": "Lubian.com",
    "luxor": "Luxor",
    "marapool": "MARA Pool",
    "maxbtc": "MaxBTC",
    "maxipool": "MaxiPool",
    "megabigpower": "MegaBigPower",
    "minerium": "Minerium",
    "miningcity": "MiningCity",
    "miningdutch": "Mining-Dutch",
    "miningkings": "MiningKings",
    "miningsquared": "Mining Squared",
    "mmpool": "mmpool",
    "mtred": "Mt Red",
    "multicoinco": "MultiCoin.co",
    "multipool": "Multipool",
    "mybtccoinpool": "myBTCcoin Pool",
    "neopool": "Neopool",
    "nexious": "Nexious",
    "nicehash": "NiceHash",
    "nmcbit": "NMCbit",
    "noderunners": "Noderunners",
    "novablock": "NovaBlock",
    "ocean": "OCEAN",
    "okexpool": "OKExPool",
    "okkong": "OKKONG",
    "okminer": "OKMINER",
    "okpooltop": "okpool.top",
    "ozcoin": "OzCoin",
    "parasite": "Parasite",
    "patels": "Patels",
    "pegapool": "PEGA Pool",
    "phashio": "PHash.IO",
    "phoenix": "Phoenix",
    "polmine": "Polmine",
    "poolin": "Poolin",
    "portlandhodl": "Portland.HODL",
    "publicpool": "Public Pool",
    "purebtccom": "PureBTC.COM",
    "rawpool": "Rawpool",
    "redrockpool": "RedRock Pool",
    "rigpool": "RigPool",
    "sbicrypto": "SBI Crypto",
    "secpool": "SECPOOL",
    "secretsuperstar": "SecretSuperstar",
    "shawnp0wers": "shawnp0wers",
    "sigmapoolcom": "Sigmapool.com",
    "simplecoinus": "simplecoin.us",
    "solock": "Solo CK",
    "solopoolcom": "SoloPool.com",
    "spiderpool": "SpiderPool",
    "stminingcorp": "ST Mining Corp",
    "tangpool": "Tangpool",
    "tatmaspool": "TATMAS Pool",
    "tbdice": "TBDice",
    "telco214": "Telco 214",
    "terrapool": "Terra Pool",
    "tiger": "tiger",
    "tigerpoolnet": "tigerpool.net",
    "titan": "Titan",
    "transactioncoinmining": "transactioncoinmining",
    "trickysbtcpool": "Tricky's BTC Pool",
    "triplemining": "TripleMining",
    "trustpool": "TrustPool",
    "ultimuspool": "ULTIMUSPOOL",
    "unknown": "Unknown",
    "unomp": "UNOMP",
    "viabtc": "ViaBTC",
    "waterhole": "Waterhole",
    "wayicn": "WAYI.CN",
    "whitepool": "WhitePool",
    "wiz": "wiz",
    "wk057": "wk057",
    "yourbtcnet": "Yourbtc.net",
    "zulupool": "Zulupool"
  });

  TERM_NAMES = /** @type {const} */ ({
    "short": {
      "id": "sth",
      "short": "STH",
      "long": "Short Term Holders"
    },
    "long": {
      "id": "lth",
      "short": "LTH",
      "long": "Long Term Holders"
    }
  });

  HALVING_EPOCH_NAMES = /** @type {const} */ ({
    "_0": {
      "id": "halving_epoch_0",
      "short": "0",
      "long": "Halving epoch 0"
    },
    "_1": {
      "id": "halving_epoch_1",
      "short": "1",
      "long": "Halving epoch 1"
    },
    "_2": {
      "id": "halving_epoch_2",
      "short": "2",
      "long": "Halving epoch 2"
    },
    "_3": {
      "id": "halving_epoch_3",
      "short": "3",
      "long": "Halving epoch 3"
    },
    "_4": {
      "id": "halving_epoch_4",
      "short": "4",
      "long": "Halving epoch 4"
    },
    "_5": {
      "id": "halving_epoch_5",
      "short": "5",
      "long": "Halving epoch 5"
    }
  });

  VINTAGE_NAMES = /** @type {const} */ ({
    "_2009": {
      "id": "vintage_2009",
      "short": "2009",
      "long": "Vintage 2009"
    },
    "_2010": {
      "id": "vintage_2010",
      "short": "2010",
      "long": "Vintage 2010"
    },
    "_2011": {
      "id": "vintage_2011",
      "short": "2011",
      "long": "Vintage 2011"
    },
    "_2012": {
      "id": "vintage_2012",
      "short": "2012",
      "long": "Vintage 2012"
    },
    "_2013": {
      "id": "vintage_2013",
      "short": "2013",
      "long": "Vintage 2013"
    },
    "_2014": {
      "id": "vintage_2014",
      "short": "2014",
      "long": "Vintage 2014"
    },
    "_2015": {
      "id": "vintage_2015",
      "short": "2015",
      "long": "Vintage 2015"
    },
    "_2016": {
      "id": "vintage_2016",
      "short": "2016",
      "long": "Vintage 2016"
    },
    "_2017": {
      "id": "vintage_2017",
      "short": "2017",
      "long": "Vintage 2017"
    },
    "_2018": {
      "id": "vintage_2018",
      "short": "2018",
      "long": "Vintage 2018"
    },
    "_2019": {
      "id": "vintage_2019",
      "short": "2019",
      "long": "Vintage 2019"
    },
    "_2020": {
      "id": "vintage_2020",
      "short": "2020",
      "long": "Vintage 2020"
    },
    "_2021": {
      "id": "vintage_2021",
      "short": "2021",
      "long": "Vintage 2021"
    },
    "_2022": {
      "id": "vintage_2022",
      "short": "2022",
      "long": "Vintage 2022"
    },
    "_2023": {
      "id": "vintage_2023",
      "short": "2023",
      "long": "Vintage 2023"
    },
    "_2024": {
      "id": "vintage_2024",
      "short": "2024",
      "long": "Vintage 2024"
    },
    "_2025": {
      "id": "vintage_2025",
      "short": "2025",
      "long": "Vintage 2025"
    },
    "_2026": {
      "id": "vintage_2026",
      "short": "2026",
      "long": "Vintage 2026"
    },
    "_2027": {
      "id": "vintage_2027",
      "short": "2027",
      "long": "Vintage 2027"
    },
    "_2028": {
      "id": "vintage_2028",
      "short": "2028",
      "long": "Vintage 2028"
    }
  });

  ENTRY_NAMES = /** @type {const} */ ({
    "discount": {
      "id": "discount",
      "short": "Discount",
      "long": "Bought at a Discount"
    },
    "premium": {
      "id": "premium",
      "short": "Premium",
      "long": "Bought at a Premium"
    }
  });

  SPENDABLE_TYPE_NAMES = /** @type {const} */ ({
    "p2pk": {
      "id": "p2pk",
      "short": "P2PK",
      "long": "Pay to Public Key"
    },
    "p2pkh": {
      "id": "p2pkh",
      "short": "P2PKH",
      "long": "Pay to Public Key Hash"
    },
    "p2ms": {
      "id": "p2ms",
      "short": "P2MS",
      "long": "Pay to Multisig"
    },
    "p2sh": {
      "id": "p2sh",
      "short": "P2SH",
      "long": "Pay to Script Hash"
    },
    "p2wpkh": {
      "id": "p2wpkh",
      "short": "P2WPKH",
      "long": "Pay to Witness Public Key Hash"
    },
    "p2wsh": {
      "id": "p2wsh",
      "short": "P2WSH",
      "long": "Pay to Witness Script Hash"
    },
    "p2tr": {
      "id": "p2tr",
      "short": "P2TR",
      "long": "Pay to Taproot"
    },
    "p2a": {
      "id": "p2a",
      "short": "P2A",
      "long": "Pay to Anchor"
    },
    "emptyScript": {
      "id": "empty_script",
      "short": "Empty",
      "long": "Empty Script"
    },
    "unknownScript": {
      "id": "unknown_script",
      "short": "Unknown",
      "long": "Unknown Script"
    }
  });

  AGE_RANGE_NAMES = /** @type {const} */ ({
    "under1h": {
      "id": "under_1h",
      "short": "<1h",
      "long": "Under 1 Hour Old"
    },
    "_1hTo1d": {
      "id": "1h_to_1d",
      "short": "1h-1d",
      "long": "1 Hour to 1 Day Old"
    },
    "_1dTo1w": {
      "id": "1d_to_1w",
      "short": "1d-1w",
      "long": "1 Day to 1 Week Old"
    },
    "_1wTo1m": {
      "id": "1w_to_1m",
      "short": "1w-1m",
      "long": "1 Week to 1 Month Old"
    },
    "_1mTo2m": {
      "id": "1m_to_2m",
      "short": "1m-2m",
      "long": "1 to 2 Months Old"
    },
    "_2mTo3m": {
      "id": "2m_to_3m",
      "short": "2m-3m",
      "long": "2 to 3 Months Old"
    },
    "_3mTo4m": {
      "id": "3m_to_4m",
      "short": "3m-4m",
      "long": "3 to 4 Months Old"
    },
    "_4mTo5m": {
      "id": "4m_to_5m",
      "short": "4m-5m",
      "long": "4 to 5 Months Old"
    },
    "_5mTo6m": {
      "id": "5m_to_6m",
      "short": "5m-6m",
      "long": "5 to 6 Months Old"
    },
    "_6mTo9m": {
      "id": "6m_to_9m",
      "short": "6m-9m",
      "long": "6 to 9 Months Old"
    },
    "_9mTo1y": {
      "id": "9m_to_1y",
      "short": "9m-1y",
      "long": "9 Months to 1 Year Old"
    },
    "_1yTo18m": {
      "id": "1y_to_18m",
      "short": "1y-18m",
      "long": "1 Year to 18 Months Old"
    },
    "_18mTo2y": {
      "id": "18m_to_2y",
      "short": "18m-2y",
      "long": "18 Months to 2 Years Old"
    },
    "_2yTo3y": {
      "id": "2y_to_3y",
      "short": "2y-3y",
      "long": "2 to 3 Years Old"
    },
    "_3yTo4y": {
      "id": "3y_to_4y",
      "short": "3y-4y",
      "long": "3 to 4 Years Old"
    },
    "_4yTo5y": {
      "id": "4y_to_5y",
      "short": "4y-5y",
      "long": "4 to 5 Years Old"
    },
    "_5yTo6y": {
      "id": "5y_to_6y",
      "short": "5y-6y",
      "long": "5 to 6 Years Old"
    },
    "_6yTo7y": {
      "id": "6y_to_7y",
      "short": "6y-7y",
      "long": "6 to 7 Years Old"
    },
    "_7yTo8y": {
      "id": "7y_to_8y",
      "short": "7y-8y",
      "long": "7 to 8 Years Old"
    },
    "_8yTo10y": {
      "id": "8y_to_10y",
      "short": "8y-10y",
      "long": "8 to 10 Years Old"
    },
    "_10yTo12y": {
      "id": "10y_to_12y",
      "short": "10y-12y",
      "long": "10 to 12 Years Old"
    },
    "_12yTo15y": {
      "id": "12y_to_15y",
      "short": "12y-15y",
      "long": "12 to 15 Years Old"
    },
    "over15y": {
      "id": "over_15y",
      "short": "15y+",
      "long": "15+ Years Old"
    }
  });

  AMOUNT_RANGE_NAMES = /** @type {const} */ ({
    "_0Sats": {
      "id": "0_sats",
      "short": "0 sats",
      "long": "0 Sats"
    },
    "_1To10Sats": {
      "id": "1_to_10_sats",
      "short": "1-10 sats",
      "long": "1-10 Sats"
    },
    "_10To100Sats": {
      "id": "10_to_100_sats",
      "short": "10-100 sats",
      "long": "10-100 Sats"
    },
    "_100To1kSats": {
      "id": "100_to_1k_sats",
      "short": "100-1k sats",
      "long": "100-1K Sats"
    },
    "_1kTo10kSats": {
      "id": "1k_to_10k_sats",
      "short": "1k-10k sats",
      "long": "1K-10K Sats"
    },
    "_10kTo100kSats": {
      "id": "10k_to_100k_sats",
      "short": "10k-100k sats",
      "long": "10K-100K Sats"
    },
    "_100kTo1mSats": {
      "id": "100k_to_1m_sats",
      "short": "100k-1M sats",
      "long": "100K-1M Sats"
    },
    "_1mTo10mSats": {
      "id": "1m_to_10m_sats",
      "short": "1M-10M sats",
      "long": "1M-10M Sats"
    },
    "_10mTo100mSats": {
      "id": "10m_to_100m_sats",
      "short": "0.1-1 BTC",
      "long": "0.1-1 BTC"
    },
    "_1To10Btc": {
      "id": "1_to_10_btc",
      "short": "1-10 BTC",
      "long": "1-10 BTC"
    },
    "_10To100Btc": {
      "id": "10_to_100_btc",
      "short": "10-100 BTC",
      "long": "10-100 BTC"
    },
    "_100To1kBtc": {
      "id": "100_to_1k_btc",
      "short": "100-1k BTC",
      "long": "100-1K BTC"
    },
    "_1kTo10kBtc": {
      "id": "1k_to_10k_btc",
      "short": "1k-10k BTC",
      "long": "1K-10K BTC"
    },
    "_10kTo100kBtc": {
      "id": "10k_to_100k_btc",
      "short": "10k-100k BTC",
      "long": "10K-100K BTC"
    },
    "over100kBtc": {
      "id": "over_100k_btc",
      "short": "100k+ BTC",
      "long": "100K+ BTC"
    }
  });

  PROFITABILITY_RANGE_NAMES = /** @type {const} */ ({
    "profitOver1000Percent": {
      "id": "profit_over_1000_percent",
      "short": "over +1000%",
      "long": "Over 1000% in Profit"
    },
    "profit500To1000Percent": {
      "id": "profit_500_to_1000_percent",
      "short": "+500 to 1000%",
      "long": "500-1000% in Profit"
    },
    "profit300To500Percent": {
      "id": "profit_300_to_500_percent",
      "short": "+300 to 500%",
      "long": "300-500% in Profit"
    },
    "profit200To300Percent": {
      "id": "profit_200_to_300_percent",
      "short": "+200 to 300%",
      "long": "200-300% in Profit"
    },
    "profit100To200Percent": {
      "id": "profit_100_to_200_percent",
      "short": "+100 to 200%",
      "long": "100-200% in Profit"
    },
    "profit90To100Percent": {
      "id": "profit_90_to_100_percent",
      "short": "+90 to 100%",
      "long": "90-100% in Profit"
    },
    "profit80To90Percent": {
      "id": "profit_80_to_90_percent",
      "short": "+80 to 90%",
      "long": "80-90% in Profit"
    },
    "profit70To80Percent": {
      "id": "profit_70_to_80_percent",
      "short": "+70 to 80%",
      "long": "70-80% in Profit"
    },
    "profit60To70Percent": {
      "id": "profit_60_to_70_percent",
      "short": "+60 to 70%",
      "long": "60-70% in Profit"
    },
    "profit50To60Percent": {
      "id": "profit_50_to_60_percent",
      "short": "+50 to 60%",
      "long": "50-60% in Profit"
    },
    "profit40To50Percent": {
      "id": "profit_40_to_50_percent",
      "short": "+40 to 50%",
      "long": "40-50% in Profit"
    },
    "profit30To40Percent": {
      "id": "profit_30_to_40_percent",
      "short": "+30 to 40%",
      "long": "30-40% in Profit"
    },
    "profit20To30Percent": {
      "id": "profit_20_to_30_percent",
      "short": "+20 to 30%",
      "long": "20-30% in Profit"
    },
    "profit10To20Percent": {
      "id": "profit_10_to_20_percent",
      "short": "+10 to 20%",
      "long": "10-20% in Profit"
    },
    "profit0To10Percent": {
      "id": "profit_0_to_10_percent",
      "short": "+0 to 10%",
      "long": "0-10% in Profit"
    },
    "loss0To10Percent": {
      "id": "loss_0_to_10_percent",
      "short": "-0 to -10%",
      "long": "0-10% in Loss"
    },
    "loss10To20Percent": {
      "id": "loss_10_to_20_percent",
      "short": "-10 to -20%",
      "long": "10-20% in Loss"
    },
    "loss20To30Percent": {
      "id": "loss_20_to_30_percent",
      "short": "-20 to -30%",
      "long": "20-30% in Loss"
    },
    "loss30To40Percent": {
      "id": "loss_30_to_40_percent",
      "short": "-30 to -40%",
      "long": "30-40% in Loss"
    },
    "loss40To50Percent": {
      "id": "loss_40_to_50_percent",
      "short": "-40 to -50%",
      "long": "40-50% in Loss"
    },
    "loss50To60Percent": {
      "id": "loss_50_to_60_percent",
      "short": "-50 to -60%",
      "long": "50-60% in Loss"
    },
    "loss60To70Percent": {
      "id": "loss_60_to_70_percent",
      "short": "-60 to -70%",
      "long": "60-70% in Loss"
    },
    "loss70To80Percent": {
      "id": "loss_70_to_80_percent",
      "short": "-70 to -80%",
      "long": "70-80% in Loss"
    },
    "loss80To90Percent": {
      "id": "loss_80_to_90_percent",
      "short": "-80 to -90%",
      "long": "80-90% in Loss"
    },
    "loss90To100Percent": {
      "id": "loss_90_to_100_percent",
      "short": "-90 to -100%",
      "long": "90-100% in Loss"
    }
  });

  OP_RETURN_KIND_NAMES = /** @type {const} */ ({
    "runes": "Runes",
    "witnessCommitment": "Witness commitment",
    "veriblock": "VeriBlock",
    "omni": "Omni",
    "stacks": "Stacks",
    "blockstack": "Blockstack",
    "colu": "Colu",
    "openAssets": "Open Assets",
    "komodo": "Komodo",
    "coinspark": "CoinSpark",
    "poet": "Po.et",
    "docproof": "DocProof",
    "factom": "Factom",
    "eternityWall": "Eternity Wall",
    "bitproof": "Bitproof",
    "ascribe": "Ascribe",
    "stampery": "Stampery",
    "bip47": "BIP-47",
    "bareHash": "Bare hash",
    "text": "Text",
    "empty": "Empty",
    "unknown": "Unknown"
  });

  /**
   * The UTC start of bucket `i`; throws for an index without a date calendar.
   * @param {Index} index
   * @param {number} i
   * @returns {globalThis.Date}
   */
  indexToDate(index, i) {
    return indexToDate(index, i);
  }

  /**
   * The floor index (latest index whose date is <= the given date); throws for dates before the
   * index's first date.
   * @param {Index} index
   * @param {globalThis.Date} d
   * @returns {number}
   */
  dateToIndex(index, d) {
    return dateToIndex(index, d);
  }


  /** @returns {SeriesTree} */
  get series() {
    return _lazy(this, 'series', () => _SeriesTree(this, ''));
  }

  /**
   * Compute the RapidHash v3 hash-prefix for raw address payload bytes.
   * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} payload
   * @param {number} nibbles
   * @returns {string}
   */
  static addressPayloadHashPrefix(payload, nibbles) {
    return addressPayloadHashPrefix(payload, nibbles);
  }

  /**
   * @param {AddressOutputType} addressType
   * @param {Uint8Array | ArrayBuffer | ArrayBufferView | number[]} payload - Raw payload bytes matching addressType length
   * @param {number} nibbles
   * @param {{ signal?: AbortSignal, onValue?: (value: Frozen<AddressHashPrefixMatches>) => void, cache?: boolean, memCache?: boolean }} [options]
   * @returns {Promise<Frozen<AddressHashPrefixMatches>>}
   */
  getAddressPayloadHashPrefixMatches(addressType, payload, nibbles, options = {}) {
    _validateAddressPayloadForType(addressType, payload);
    const prefix = addressPayloadHashPrefix(payload, nibbles);
    return this.getAddressHashPrefixMatches(addressType, prefix, options);
  }

  /**
   * A series by a name known only at runtime; `series` has the typed paths.
   * @template {Index} I
   * @param {string} series
   * @param {I} index - The index name; `slice` takes dates on a date index, `height` and the epochs
   * @returns {I extends DateIndex ? DateSeriesEndpoint<unknown> : SeriesEndpoint<unknown>}
   */
  seriesEndpoint(series, index) {
    return /** @type {any} */ (_endpoint(this, series, index));
  }

  /**
   * Health check
   *
   * Whether the server is up, with its version, its uptime, how many requests it answered since it started, and how far its data is behind the chain. That last part is the answer of `GET /api/server/sync`. No request asks the Bitcoin node. `status` says the server answers, whatever `blocks_behind` is, whether its node answers (`node_silent_since`) and whether that node has lost its connections (`node_alone_since`). While a block is being processed it reads the last published state; an empty index answers 503 `state_updating` at once. Answers are not cached.
   *
   * Endpoint: `GET /health`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Health>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Health>>}
   */
  async getHealth({ signal, onValue, cache, memCache } = {}) {
    const path = `/health`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * API version
   *
   * The version of Bitview the server runs: a release's number, or the short id of the commit it was built from.
   *
   * Endpoint: `GET /version`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<ServerVersion>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<ServerVersion>>}
   */
  async getVersion({ signal, onValue, cache, memCache } = {}) {
    const path = `/version`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Sync status
   *
   * How far the server's data is behind the Bitcoin chain: the last block it has indexed and the last one its node has seen. The server follows its node's tip by itself, and no request asks the node. The two heights differ while a new block is being indexed; the answer is one snapshot. `node_silent_since` says since when the node answers nothing, null while it answers. `node_alone_since` says since when it has been connected to no other node, so blocks may be missing from both heights.
   *
   * Endpoint: `GET /api/server/sync`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<SyncStatus>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<SyncStatus>>}
   */
  async getSyncStatus({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/server/sync`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Logs
   *
   * The server's last log lines, at most 1,000, oldest first: requests (status, method, path and duration; never who made them) and everything else it logs. To read on, send the answer's `next` back as `after`: the lines since, each once. A jump in `seq` shows lines that left memory before the next request; another `started_unix_ms` shows the server restarted, or another server answered, and that answer has every kept line. If an answer has a `bitview-origin` header, several servers share this address: send the next requests to the URL it names to stay on one. Answers are cached for a second.
   *
   * Endpoint: `GET /api/server/logs`
   *
   * @param {object} [options]
   * @param {string} [options.after] - The last answer's `next`: only the lines since. With none, or one from another process, every kept line.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Logs>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Logs>>}
   */
  async getLogs({ after, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (after != null) params.set('after', String(after));
    const query = params.toString();
    const path = `/api/server/logs${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Disk usage
   *
   * How much disk space Bitview's data and the Bitcoin node's block files take, in bytes. Bitview's total is its indexer stores' table files as the stores track them, plus the allocated bytes (file lengths on non-Unix platforms) of every other file in its data directory, the server's own logs left out, measured when the server starts and after each indexed block. The node's total is its own estimate (`getblockchaininfo`'s `size_on_disk`: block and undo files, without its block index), as of the node's last new tip. No request reads the filesystem or asks the node. The ETag is made from both totals.
   *
   * Endpoint: `GET /api/server/disk`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<DiskUsage>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<DiskUsage>>}
   */
  async getDiskUsage({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/server/disk`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Series catalog
   *
   * The available series as a tree of categories and subcategories. A series renamed since a release sits at its released place too, under its released id, which answers as an alias: its description opens with `Earlier id of` and the current id.
   *
   * Endpoint: `GET /api/series`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<TreeNode>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<TreeNode>>}
   */
  async getSeriesTree({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/series`;
    return this.getJson(path, { signal, onValue, cache, memCache }, true);
  }

  /**
   * Catalog front
   *
   * The sheets the Catalog page sorts every series into, in its order, each with how many series it holds and the one that stands for it.
   *
   * Endpoint: `GET /api/catalog`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Catalog>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Catalog>>}
   */
  async getCatalog({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/catalog`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Catalog sheet
   *
   * Every series of one sheet, under the names their own descriptions open with. Series that measure the same thing are one figure, whose id is its first series': `series` gives each its id and the words that tell it apart, as places in the sheet's `choices` laid end to end, the plainest first. The figures people ask for most stand first in their group, as of the release.
   *
   * Endpoint: `GET /api/catalog/{sheet}`
   *
   * @param {string} sheet - A sheet's name in lower case, such as `fees`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<CatalogSheet>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<CatalogSheet>>}
   */
  async getCatalogSheet(sheet, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/catalog/${encodeURIComponent(sheet)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Series count
   *
   * How many series Bitview has: `distinct` counts each current series id once, whatever its indexes, and leaves out the earlier ids that renamed series still answer to. It is the number of names in `/api/series/list`, and of those in `/api/series` whose description doesn't open with `Earlier id of`.
   *
   * Endpoint: `GET /api/series/count`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<DetailedSeriesCount>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<DetailedSeriesCount>>}
   */
  async getSeriesCount({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/series/count`;
    return this.getJson(path, { signal, onValue, cache, memCache }, { "by_db": true });
  }

  /**
   * List available indexes
   *
   * Every index a series can be read at, such as one row a day (`day1`) or one a block (`height`), by the name the series calls take.
   *
   * Endpoint: `GET /api/series/indexes`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Index[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Index[]>>}
   */
  async listIndexes({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/series/indexes`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Series list
   *
   * The names of the available series, a page at a time: all of them, or with `q` only those that contain that text as written. `q` takes at most 1024 UTF-8 bytes; to find series by words, use `GET /api/series/search`.
   *
   * Endpoint: `GET /api/series/list`
   *
   * @param {object} [options]
   * @param {number} [options.page] - Zero-based page number (default: 0)
   * @param {number} [options.per_page] - Results per page, 1 to 1,000 (default: 1000)
   * @param {string} [options.q] - Only the names that contain this text, as written: no words, case folding or wildcards (default: every name)
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<PaginatedSeries>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<PaginatedSeries>>}
   */
  async listSeries({ page, per_page, q, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (page != null) params.set('page', String(page));
    if (per_page != null) params.set('per_page', String(per_page));
    if (q != null) params.set('q', String(q));
    const query = params.toString();
    const path = `/api/series/list${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Search series
   *
   * The ids of the series that fit a question or a few plain words, best match first: those whose name, id or one sentence about them says every word ("bitcoin" goes without saying); when none fits them all, the closest. `GET /api/series/search/latest` says which they are, with what each is, its latest value and how much of the question it meets. A series is an on-chain metric: MVRV, realized price, SOPR, NUPL, supply held by long-term or short-term holders, coin age, addresses by balance, hashrate, fees, volume, and thousands more. Start here for any metric question, then read an id with `GET /api/series/{series}/{index}/latest` or `GET /api/series/{series}/{index}`. The first results are each of another figure, its series that fits the words best; the other series of those figures follow. A word counts for more in a name than in a description, and a rare word for more than a common one; a typing error and a word cut short are read as the nearest word there is. The decoded q parameter is limited to 1024 UTF-8 bytes.
   *
   * Endpoint: `GET /api/series/search`
   *
   * @param {object} options
   * @param {string} options.q - Words to find in series names and descriptions (`realized price`, `mvrv`), in any order
   * @param {number} [options.limit] - Maximum number of results, 1 to 1,000 (default: 100)
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<SeriesName[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<SeriesName[]>>}
   */
  // @ts-expect-error Missing options are checked at runtime.
  async searchSeries({ q, limit, signal, onValue, cache, memCache } = {}) {
    if (q == null) throw new TypeError('searchSeries: options.q is required');
    const params = new URLSearchParams();
    params.set('q', String(q));
    if (limit != null) params.set('limit', String(limit));
    const query = params.toString();
    const path = `/api/series/search${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Search series, with their latest values
   *
   * What is MVRV now, in one call: the series closest to a question or to a few plain words, best first, each with what it is, its latest value and its unit. `match` says whether a series is what was asked: `full` when its name, its id or one sentence about it says every word, `closest` when none does, or the question has a date or a "not", with `met` for how much of it the series says; `series` is empty when nothing is close. `searched_for` gives the words as they were read when one was a typing error or cut short. Every value is as of one block, whose `height` and `time` come once. A series that has no value per block is read at its current day, and `unfinished` says that this day isn't over. `value` is `null` where the series has none at that block, never 0. The decoded q parameter is limited to 1024 UTF-8 bytes.
   *
   * Endpoint: `GET /api/series/search/latest`
   *
   * @param {object} options
   * @param {string} options.q - Words to find in series names and descriptions (`realized price`, `mvrv`), in any order
   * @param {number} [options.limit] - Maximum number of results, 1 to 50 (default: 10)
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<SearchLatest>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<SearchLatest>>}
   */
  // @ts-expect-error Missing options are checked at runtime.
  async searchSeriesLatest({ q, limit, signal, onValue, cache, memCache } = {}) {
    if (q == null) throw new TypeError('searchSeriesLatest: options.q is required');
    const params = new URLSearchParams();
    params.set('q', String(q));
    if (limit != null) params.set('limit', String(limit));
    const query = params.toString();
    const path = `/api/series/search/latest${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache }, { "series": { "row": true, "unfinished": { "row": true }, "value": true } });
  }

  /**
   * Get series info
   *
   * What a series measures and how it can be read: its description, unit and value type, how its values combine over time (the accumulation), the indexes it is served at, and those where values can be null. The description and the unit are left out when a series has none. The decoded series name is limited to 1024 UTF-8 bytes.
   *
   * Endpoint: `GET /api/series/{series}`
   *
   * @param {SeriesName} series
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<SeriesInfo>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<SeriesInfo>>}
   */
  async getSeriesInfo(series, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/series/${encodeURIComponent(series)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Get series data
   *
   * The values of an on-chain metric (a series), all of them or a range, as JSON or CSV. The range is given as row numbers, dates (`2026-12-20`) or UTC times (`2026-12-20T00:00:00Z`), never as Unix seconds; `GET /api/series/search` finds the series' id. The values come with no dates beside them: `GET /api/series/{series}/{index}/table` answers the same rows, each with its date, and what the values measure. By a period of time (`day1`, `week1`, `month1`), the last value is the current period's: it stands at the latest block and changes until the period is over. `end=-1` leaves it out.
   *
   * Endpoint: `GET /api/series/{series}/{index}`
   *
   * @param {SeriesName} series
   * @param {Index} index
   * @param {object} [options]
   * @param {RangeIndex} [options.start] - Inclusive start: a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no UTC offset). On a date index, a year written as a position past the rows (`2024` on `year1`) is refused: write `2024-01-01`. A date or timestamp selects the time bucket that holds it; on `height`, the first block at or after it (a date is midnight UTC) by the running maximum of block times, so a block in range can be stamped a little before it; on `difficulty_epoch` and `halving_epoch`, the epoch holding that block.
   * @param {RangeIndex} [options.end] - Exclusive end: a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no UTC offset). A date or timestamp selects a row as `start` does, and that row is left out: on `month1`, `end=2025-02-28` still falls in February, so with `start=2025-02-01` nothing returns; `end=2025-03-01` includes February.
   * @param {Limit} [options.limit] - Maximum number of values to return; with `end` too, the tighter of the two applies. Omitted, the rest of the range.
   * @param {Format} [options.format]
   * @param {AbortSignal} [options.signal]
   * @param {(value: AnySeriesData | string) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<AnySeriesData | string>}
   */
  async getSeries(series, index, { start, end, limit, format, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (start != null) params.set('start', String(start));
    if (end != null) params.set('end', String(end));
    if (limit != null) params.set('limit', String(limit));
    if (format != null) params.set('format', String(format));
    const query = params.toString();
    const path = `/api/series/${encodeURIComponent(series)}/${encodeURIComponent(index)}${query ? '?' + query : ''}`;
    if (format === 'csv') return this.getText(path, { signal, onValue, cache, memCache });
    return _wrapSeriesData(await this._getSeriesJson(path, { signal, onValue: onValue && ((v) => onValue(_wrapSeriesData(v))), cache, memCache }));
  }

  /**
   * Get series as a table
   *
   * One or more series (comma-separated) as rows that can be read alone, each with its date: `/api/series/price,mvrv/day1/table?start=-7` is the last seven days of both. Beside the rows, JSON says what each column holds, which row isn't over yet (a week's total on its third day is not a fall), and, for values made with Bitview's own price, how far off that can be. CSV is the columns and rows alone. The range is given as row numbers, dates (`2026-12-20`) or UTC times (`2026-12-20T00:00:00Z`), `end` not included; `GET /api/series/search` finds a series' id. `date` and `timestamp` needn't be asked for: every row says its own.
   *
   * Endpoint: `GET /api/series/{series}/{index}/table`
   *
   * @param {SeriesList} series
   * @param {Index} index
   * @param {object} [options]
   * @param {RangeIndex} [options.start] - Inclusive start: a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no UTC offset). On a date index, a year written as a position past the rows (`2024` on `year1`) is refused: write `2024-01-01`. A date or timestamp selects the time bucket that holds it; on `height`, the first block at or after it (a date is midnight UTC) by the running maximum of block times, so a block in range can be stamped a little before it; on `difficulty_epoch` and `halving_epoch`, the epoch holding that block.
   * @param {RangeIndex} [options.end] - Exclusive end: a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no UTC offset). A date or timestamp selects a row as `start` does, and that row is left out: on `month1`, `end=2025-02-28` still falls in February, so with `start=2025-02-01` nothing returns; `end=2025-03-01` includes February.
   * @param {Limit} [options.limit] - Maximum number of values to return; with `end` too, the tighter of the two applies. Omitted, the rest of the range.
   * @param {Format} [options.format]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<SeriesTable> | string) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<SeriesTable> | string>}
   */
  async getSeriesTable(series, index, { start, end, limit, format, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (start != null) params.set('start', String(start));
    if (end != null) params.set('end', String(end));
    if (limit != null) params.set('limit', String(limit));
    if (format != null) params.set('format', String(format));
    const query = params.toString();
    const path = `/api/series/${encodeURIComponent(series)}/${encodeURIComponent(index)}/table${query ? '?' + query : ''}`;
    if (format === 'csv') return this.getText(path, { signal, onValue, cache, memCache });
    return this.getJson(path, { signal, onValue, cache, memCache }, { "rows": true, "unfinished": { "row": true }, "unit": true });
  }

  /**
   * Get raw series data
   *
   * The values of a series with no object around them, as a plain JSON array or as CSV. `GET /api/series/{series}/{index}` answers the same values inside an object that names their index, type and range, and takes the same parameters. By a period of time (`day1`, `week1`, `month1`), the last value is the current period's and changes until the period is over; `end=-1` leaves it out.
   *
   * Endpoint: `GET /api/series/{series}/{index}/data`
   *
   * @param {SeriesName} series
   * @param {Index} index
   * @param {object} [options]
   * @param {RangeIndex} [options.start] - Inclusive start: a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no UTC offset). On a date index, a year written as a position past the rows (`2024` on `year1`) is refused: write `2024-01-01`. A date or timestamp selects the time bucket that holds it; on `height`, the first block at or after it (a date is midnight UTC) by the running maximum of block times, so a block in range can be stamped a little before it; on `difficulty_epoch` and `halving_epoch`, the epoch holding that block.
   * @param {RangeIndex} [options.end] - Exclusive end: a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no UTC offset). A date or timestamp selects a row as `start` does, and that row is left out: on `month1`, `end=2025-02-28` still falls in February, so with `start=2025-02-01` nothing returns; `end=2025-03-01` includes February.
   * @param {Limit} [options.limit] - Maximum number of values to return; with `end` too, the tighter of the two applies. Omitted, the rest of the range.
   * @param {Format} [options.format]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<*[]> | string) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<*[]> | string>}
   */
  async getSeriesData(series, index, { start, end, limit, format, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (start != null) params.set('start', String(start));
    if (end != null) params.set('end', String(end));
    if (limit != null) params.set('limit', String(limit));
    if (format != null) params.set('format', String(format));
    const query = params.toString();
    const path = `/api/series/${encodeURIComponent(series)}/${encodeURIComponent(index)}/data${query ? '?' + query : ''}`;
    if (format === 'csv') return this.getText(path, { signal, onValue, cache, memCache });
    return this.getJson(path, { signal, onValue, cache, memCache }, true);
  }

  /**
   * Get latest series value
   *
   * The latest value of an on-chain metric (a series), alone rather than inside an object: a bare number has no unit, time or block beside it. By a period of time (`day1`, `week1`, `month1`), it is the current period's and changes until the period is over. The `unit` of `GET /api/series/{series}` says what it counts. `GET /api/series/search` finds the series' id.
   *
   * Endpoint: `GET /api/series/{series}/{index}/latest`
   *
   * @param {SeriesName} series
   * @param {Index} index
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: *) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<*>}
   */
  async getSeriesLatest(series, index, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/series/${encodeURIComponent(series)}/${encodeURIComponent(index)}/latest`;
    return this.getJson(path, { signal, onValue, cache, memCache }, true);
  }

  /**
   * Get series data length
   *
   * How many rows a series has at an index, the null ones included.
   *
   * Endpoint: `GET /api/series/{series}/{index}/len`
   *
   * @param {SeriesName} series
   * @param {Index} index
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<number>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<number>>}
   */
  async getSeriesLen(series, index, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/series/${encodeURIComponent(series)}/${encodeURIComponent(index)}/len`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Get series version
   *
   * A number that changes when the way a series is computed or stored changes, not when it gets new values. New blocks and reorganizations don't by themselves change it.
   *
   * Endpoint: `GET /api/series/{series}/{index}/version`
   *
   * @param {SeriesName} series
   * @param {Index} index
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Version>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Version>>}
   */
  async getSeriesVersion(series, index, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/series/${encodeURIComponent(series)}/${encodeURIComponent(index)}/version`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Bulk series data
   *
   * The values of several series at once, read at one index and over one range. JSON answers an array with one `SeriesData` object per series, in the order asked, CSV one table. In JSON, a name no series has gets `{"series", "error"}` in its place, and the others keep their values; CSV with such a name, or a request with no other, is refused with a 404. For a single series, use `GET /api/series/{series}/{index}`. For rows with their dates, use `GET /api/series/{series}/{index}/table`, which takes several series too. By a period of time (`day1`, `week1`, `month1`), each series' last value is the current period's and changes until the period is over; `end=-1` leaves it out.
   *
   * Endpoint: `GET /api/series/bulk`
   *
   * @param {object} options
   * @param {SeriesList} options.series
   * @param {Index} options.index
   * @param {RangeIndex} [options.start] - Inclusive start: a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no UTC offset). On a date index, a year written as a position past the rows (`2024` on `year1`) is refused: write `2024-01-01`. A date or timestamp selects the time bucket that holds it; on `height`, the first block at or after it (a date is midnight UTC) by the running maximum of block times, so a block in range can be stamped a little before it; on `difficulty_epoch` and `halving_epoch`, the epoch holding that block.
   * @param {RangeIndex} [options.end] - Exclusive end: a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no UTC offset). A date or timestamp selects a row as `start` does, and that row is left out: on `month1`, `end=2025-02-28` still falls in February, so with `start=2025-02-01` nothing returns; `end=2025-03-01` includes February.
   * @param {Limit} [options.limit] - Maximum number of values to return; with `end` too, the tighter of the two applies. Omitted, the rest of the range.
   * @param {Format} [options.format]
   * @param {AbortSignal} [options.signal]
   * @param {(value: AnySeriesData[] | string) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<AnySeriesData[] | string>}
   */
  // @ts-expect-error Missing options are checked at runtime.
  async getSeriesBulk({ series, index, start, end, limit, format, signal, onValue, cache, memCache } = {}) {
    if (series == null) throw new TypeError('getSeriesBulk: options.series is required');
    if (index == null) throw new TypeError('getSeriesBulk: options.index is required');
    const params = new URLSearchParams();
    params.set('series', String(series));
    params.set('index', String(index));
    if (start != null) params.set('start', String(start));
    if (end != null) params.set('end', String(end));
    if (limit != null) params.set('limit', String(limit));
    if (format != null) params.set('format', String(format));
    const query = params.toString();
    const path = `/api/series/bulk${query ? '?' + query : ''}`;
    if (format === 'csv') return this.getText(path, { signal, onValue, cache, memCache });
    return (await this._getSeriesJson(path, { signal, onValue: onValue && ((v) => onValue(v.map(_wrapSeriesItem))), cache, memCache })).map(_wrapSeriesItem);
  }

  /**
   * Compute a formula over series
   *
   * The result of a formula over series, such as `market_cap / realized_cap`, computed by the server: one value, or one per row. It reads the series, by their ids from `GET /api/series/search`, at one index and over one range (rows selected as `GET /api/series/{series}/{index}` selects them). Row by row: numbers, `+ - * / ^`, comparisons `< > <= >= == !=` (true or false; arithmetic reads true as 1) joined by `and` and `or`, `abs`, `log`, `log10`, `sqrt`, `exp`, `min(a, b)`, `max(a, b)`, `mod(a, b)` (what is left of `a` divided by `b`), `sma(x, n)`, `lag(x, n)`, `change(x, n)` (`n` rows back; earlier rows are read for them), `cumsum(x)` (from the range's start), `cummax(x)` and `cummin(x)` (the highest or lowest since the series began). Or one value over the range: `sum`, `mean`, `median`, `min`, `max`, `first`, `last`, `count` (rows present and not false, so `count(x > 3)` counts the rows where it holds), `argmax` or `argmin` (the highest or lowest value, its row, and on a calendar index its date, or its time where a row is shorter than a day). Only the rows where a condition holds: `mean(x / (y > 3))`, as a division by false is null. The last row where a condition held: `argmax(cumsum(x > 3))`; its value is how many rows did, 0 for none. Nulls stay null and are left out of reductions. Answers `{"value": …}`, or row by row `{"index", "start", "end", "data"}`; with a `note` when the range starts after the latest block, so holds no row. Examples: `count(price_close < realized_price)` on `day1` over 2024; `argmax(fees)` over a year of `height`; `market_cap / realized_cap` at a date; `mean(tx_count / (mod(timestamp - 172800, 604800) < 172800))` on `day1`, Saturdays and Sundays alone; `(5896.5 - 7037.9) / 7037.9 * 100` (numbers alone need no index). The highest or lowest rows of one series, over every block too: `GET /api/series/{series}/{index}/ranking`. Bounds: 1000 bytes, 64 terms, 10 levels of nesting, 8 series, and 3000000 units of work: rows read (earlier rows windows need included) × the formula's cost per row, where each number, series and operation costs 1 except ^ 16, mod 5, exp 8, log 6, log10 6, sma 4, median 4, and each distinct series read adds 6 (40 for a series read through its decimals: 32-bit floats, and exact BTC sums).
   *
   * Endpoint: `GET /api/series/compute`
   *
   * @param {object} options
   * @param {string} options.formula - The formula, over series ids: numbers, `+ - * / ^`, comparisons, `and`, `or` and
   *   functions. The first example names no series, so it answers alone; the others need
   *   `index`.
   * @param {Index} [options.index] - The index the formula's series are read at: needed when it names one.
   * @param {RangeIndex} [options.start] - Inclusive start: a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no UTC offset). On a date index, a year written as a position past the rows (`2024` on `year1`) is refused: write `2024-01-01`. A date or timestamp selects the time bucket that holds it; on `height`, the first block at or after it (a date is midnight UTC) by the running maximum of block times, so a block in range can be stamped a little before it; on `difficulty_epoch` and `halving_epoch`, the epoch holding that block.
   * @param {RangeIndex} [options.end] - Exclusive end: a row position (an integer; negative counts from the end), a date (YYYY-MM-DD), or a UTC timestamp (YYYY-MM-DDTHH:MM:SSZ, with an optional fraction of 1 to 9 digits before the Z, no UTC offset). A date or timestamp selects a row as `start` does, and that row is left out: on `month1`, `end=2025-02-28` still falls in February, so with `start=2025-02-01` nothing returns; `end=2025-03-01` includes February.
   * @param {Limit} [options.limit] - Maximum number of values to return; with `end` too, the tighter of the two applies. Omitted, the rest of the range.
   * @param {AbortSignal} [options.signal]
   * @param {(value: *) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<*>}
   */
  // @ts-expect-error Missing options are checked at runtime.
  async computeSeries({ formula, index, start, end, limit, signal, onValue, cache, memCache } = {}) {
    if (formula == null) throw new TypeError('computeSeries: options.formula is required');
    const params = new URLSearchParams();
    params.set('formula', String(formula));
    if (index != null) params.set('index', String(index));
    if (start != null) params.set('start', String(start));
    if (end != null) params.set('end', String(end));
    if (limit != null) params.set('limit', String(limit));
    const query = params.toString();
    const path = `/api/series/compute${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache }, true);
  }

  /**
   * Available URPD cohorts
   *
   * The groups of coins (cohorts) whose price distribution can be read: the URPD, how much bitcoin last moved at each price. The age aggregates come first (`all`, `sth`, `lth`, `age_under_4m`, ...), then the age bands from the youngest (`age_under_1h`, `age_1h_to_1d`, ...). The list is empty until a UTXO set is published, and on a chain without prices, as off mainnet, where every cohort answers no data.
   *
   * Endpoint: `GET /api/urpd`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<UrpdCohort[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<UrpdCohort[]>>}
   */
  async listUrpdCohorts({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/urpd`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Latest URPD
   *
   * How much bitcoin last moved at each price, for one group of coins (a cohort), as of the latest block: the URPD, or UTXO realized price distribution. `date` is the date served. Fields, units, price-grid rounding and weighting as in `GET /api/urpd/{cohort}/{point}`.
   *
   * Endpoint: `GET /api/urpd/{cohort}`
   *
   * @param {UrpdCohort} cohort
   * @param {object} [options]
   * @param {UrpdAggregation} [options.agg] - Aggregation strategy. Default: raw (no aggregation).
   * @param {UrpdWeight} [options.weight] - Supply weighting. Default: none (unweighted).
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Urpd>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Urpd>>}
   */
  async getUrpdLatest(cohort, { agg, weight, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (agg != null) params.set('agg', String(agg));
    if (weight != null) params.set('weight', String(weight));
    const query = params.toString();
    const path = `/api/urpd/${encodeURIComponent(cohort)}${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * URPD at block height or date
   *
   * How much bitcoin last moved at each price, for one group of coins (a cohort), at a block height or at the last block of a UTC day: the URPD, or UTXO realized price distribution. Returns `{ height, hash, date, cohort, weight, aggregation, close, supply, in_profit, in_loss, buckets }`. `buckets` is columns, `{ price, supply, realized_cap, unrealized_pnl }`, one entry per bucket in ascending price: the same block header and columnar layout as `GET /api/utxo-set/{point}`. `in_profit` and `in_loss`, each `{ supply, realized_cap, unrealized_pnl }`, are the coins created at or below `close` and those created above it: `agg` doesn't change these two, `weight` does. `close`, `price`, `realized_cap`, and `unrealized_pnl` are USD; `supply` is BTC. `unrealized_pnl` can be negative. Bucket `realized_cap` and `unrealized_pnl` value each coin at its creation price on the price grid (four significant digits of the price in cents, within 0.05% of the exact price), rounded to the cent per bucket, so the buckets need not sum to the realized cap series. With a `wakefulness` or `mobility` `weight`, `supply` is the weighted supply (whole satoshis) and the bucket values follow it.
   *
   * Endpoint: `GET /api/urpd/{cohort}/{point}`
   *
   * @param {UrpdCohort} cohort
   * @param {HeightOrDate} point - Confirmed block height (`840000`) or UTC calendar day (`YYYY-MM-DD`)
   * @param {object} [options]
   * @param {UrpdAggregation} [options.agg] - Aggregation strategy. Default: raw (no aggregation).
   * @param {UrpdWeight} [options.weight] - Supply weighting. Default: none (unweighted).
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Urpd>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Urpd>>}
   */
  async getUrpd(cohort, point, { agg, weight, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (agg != null) params.set('agg', String(agg));
    if (weight != null) params.set('weight', String(weight));
    const query = params.toString();
    const path = `/api/urpd/${encodeURIComponent(cohort)}/${encodeURIComponent(point)}${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Get the last time a series was like this
   *
   * Whether a value is unusual: the last day a series was as high and the last day it was as low, or never, and what the 90 days before were like, with a sentence that says it. For one series or several (comma-separated): `series=price,tx_count`. For the latest day (today so far, where a value is read at a block); for another, `at=2026-12-18`; for a figure of your own, `value=100000`: when was the price last at $100,000? The answer is a list, an item per series in the order asked. A series that can't be answered (no value that day, not served by day, unknown) has an `error` in its item and the others their answers; when none can, the request fails with the first one's error. Days are compared: a series read at a day's last block is compared there; where its days' highs and lows are series too, as the price's are, a figure is looked for in those.
   *
   * Endpoint: `GET /api/series/last-time`
   *
   * @param {object} options
   * @param {SeriesList} options.series
   * @param {Date} [options.at] - The day whose value is looked for in the days before it, UTC. Without it, the latest day: today so far for a value
   *   read at a block or over a window to it, yesterday for a day's total, high, low or median, which need the whole day.
   * @param {number} [options.value] - A figure to look for instead of a day's own, in the series' unit: `100000`. Not with `at`.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<LastTimeItem[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<LastTimeItem[]>>}
   */
  // @ts-expect-error Missing options are checked at runtime.
  async getSeriesLastTime({ series, at, value, signal, onValue, cache, memCache } = {}) {
    if (series == null) throw new TypeError('getSeriesLastTime: options.series is required');
    const params = new URLSearchParams();
    params.set('series', String(series));
    if (at != null) params.set('at', String(at));
    if (value != null) params.set('value', String(value));
    const query = params.toString();
    const path = `/api/series/last-time${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache }, { "unfinished": { "row": true } });
  }

  /**
   * Get a series' highest or lowest rows
   *
   * The most ever, and the least: a series' highest rows, or with `order=lowest` its lowest, each with its rank and when it was. The largest fee ever paid is the first of `tx_fee_max` by `height`, with its transaction; the longest wait for a block, of `block_interval` by `height` with `start=2011-01-01`, as block times before 2011 are too rough to rank waits by; the day with the most transactions, of `tx_count` by `day1`. With `at`, also where one row stands among all: `start=2011-01-01&end=977699&at=977698` says that the wait for block 977,698 was the 68th longest from 2011 up to that block. Of equal values the earlier comes first, and they share a rank. By day or longer, a row is what `unit` says. A block with only its coinbase has 0 as its highest and its lowest fee, though nobody paid one. Three kinds of row are left out: rows without a value; without a `start`, the zeros at the beginning, before what is counted existed; and a last period that isn't over, when its value depends on all its blocks. A running total, a series whose `accumulation` is `cumulative`, has no ranking: most only grow, so their highest rows are their latest. Up to 1.5 million rows a call.
   *
   * Endpoint: `GET /api/series/{series}/{index}/ranking`
   *
   * @param {SeriesName} series
   * @param {Index} index
   * @param {object} [options]
   * @param {RankingOrder} [options.order] - `highest` (default) or `lowest` first.
   * @param {number} [options.limit] - How many rows to list, 1 to 100 (default: 10).
   * @param {RangeIndex} [options.start] - The first row ranked. Without it, the first with a value other than 0: what didn't exist yet was counted 0.
   * @param {RangeIndex} [options.end] - The row after the last one ranked. Without it, all to the latest.
   * @param {RangeIndex} [options.at] - A row whose own rank is wanted, listed or not: `977698`, a day, or `-1` for the last one ranked.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<SeriesRanking>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<SeriesRanking>>}
   */
  async getSeriesRanking(series, index, { order, limit, start, end, at, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (order != null) params.set('order', String(order));
    if (limit != null) params.set('limit', String(limit));
    if (start != null) params.set('start', String(start));
    if (end != null) params.set('end', String(end));
    if (at != null) params.set('at', String(at));
    const query = params.toString();
    const path = `/api/series/${encodeURIComponent(series)}/${encodeURIComponent(index)}/ranking${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache }, { "at": { "row": true }, "rows": { "row": true }, "unfinished": { "row": true } });
  }

  /**
   * Difficulty adjustment
   *
   * Progress toward the next mining difficulty adjustment, with its estimated size and date. Every field is computed from the chain alone, so the answer changes only with a new block: elapsed time is measured to the tip block, and `estimatedRetargetDate` is the tip block's time plus `remainingTime`, where mempool.space counts both from its clock. That date is early by the tip's age and, with a block or two left in the epoch, can be before now; add `remainingTime` to your own clock for a date counted from now.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-difficulty-adjustment)*
   *
   * Endpoint: `GET /api/v1/difficulty-adjustment`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<DifficultyAdjustment>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<DifficultyAdjustment>>}
   */
  async getDifficultyAdjustment({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/difficulty-adjustment`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Current BTC price
   *
   * The current price of one bitcoin in US dollars, derived from the chain itself. It rests on the payments of the last 12 blocks, the newest counting most (the mempool's waiting ones take the oldest block's place), so after a sudden jump it can trail the exchanges by a few percent for 20 minutes or more. `time` is when the mempool was last read (without one, the tip block's time), not the age of those payments. No other currency is served; `USD` is null on a chain without prices, as off mainnet.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-price)*
   *
   * Endpoint: `GET /api/v1/prices`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<PricePoint>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<PricePoint>>}
   */
  async getPrices({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/prices`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Historical price
   *
   * The price of one bitcoin in US dollars every four hours since 16 August 2010, newest first. Each is the last price of a completed four-hour interval, stamped with the interval's end; intervals without a price are left out, the current one too. With a UNIX timestamp, the answer is the one price at or before it, or an empty list before the first. USD only (`currency` accepts `USD`); `exchangeRates` is empty.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-historical-price)*
   *
   * Endpoint: `GET /api/v1/historical-price`
   *
   * @param {object} [options]
   * @param {Timestamp} [options.timestamp] - UNIX timestamp: the latest close at or before it
   * @param {Currency} [options.currency] - Quote currency: USD, the only one served
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<HistoricalPrice>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<HistoricalPrice>>}
   */
  async getHistoricalPrice({ timestamp, currency, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (timestamp != null) params.set('timestamp', String(timestamp));
    if (currency != null) params.set('currency', String(currency));
    const query = params.toString();
    const path = `/api/v1/historical-price${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache }, { "exchangeRates": true });
  }

  /**
   * Latest addresses by balance
   *
   * How many addresses hold 1 BTC or more, or 0.1, 10, 100 or any power of ten, how much bitcoin that is and what share of the supply, as of the latest block. The layout is that of `GET /api/address/balances/{point}`.
   *
   * Endpoint: `GET /api/address/balances`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AddressBalances>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AddressBalances>>}
   */
  async getAddressBalancesLatest({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/address/balances`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Addresses by balance at block height or date
   *
   * How many addresses held 1 BTC or more, or any other power of ten, how much bitcoin that was and what share of the supply, after a block (`840000`) or the last block of a UTC day (`YYYY-MM-DD`). Returns `{ height, hash, date, count, supply, bands }`: `count` funded addresses hold `supply`, and `bands` has a row per band of balances, `{ min, max, within, at_least }`, from the lowest. `within` is the addresses holding `min` up to, not including, `max`; `at_least` those holding `min` or more, so the row whose `min` is 1 answers for 1 BTC or more. Each is `{ count, count_share, supply, supply_share }`, the shares in percent of all funded addresses and of what they hold. That is a little less than the circulating supply (99.99% of it at block 981,000): coins in outputs without an address, and pay-to-anchor ones, are left out. Pay-to-key outputs are counted, each public key as an address. The first row, `min` 0, is the addresses holding only zero-value outputs. Amounts are BTC. An address isn't a person: an exchange keeps many people's coins at one address, and one person can use many. Each band's history is in the series `balance_1_to_10_btc_address_count`, `balance_1_to_10_btc_supply` and so on.
   *
   * Endpoint: `GET /api/address/balances/{point}`
   *
   * @param {HeightOrDate} point - Confirmed block height (`840000`) or UTC calendar day (`YYYY-MM-DD`)
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AddressBalances>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AddressBalances>>}
   */
  async getAddressBalances(point, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/address/balances/${encodeURIComponent(point)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Funded addresses by type, exposure, last signed year and balance
   *
   * How many addresses hold bitcoin and how much they hold, split by address type, by whether their public key is exposed, by the year they last signed and by balance. It covers every address of the types below holding unspent outputs after the latest published block (pay-to-anchor ones are left out); each cell has its address count, the BTC and the unspent outputs these addresses hold. Summed, the cells give the funded address count, the bitcoin and the outputs addresses hold, overall or along any of these. Returns `{ height, hash, date, count, supply, outputs, edges, groups }`. `edges` are the balance bins' edges: bin `i` holds balances from `edges[i]` up to, not including, `edges[i + 1]`; bin 0 is a zero balance (only zero-value outputs held), the others cover 1 satoshi to the 21M BTC cap, 16 a decade: edges at 10^(k/16) satoshis rounded, each listed once, so every power of ten is one and the lowest bins are a satoshi or two wide. `groups` has one entry per type, exposure and year holding any address, `{ type, exposed, last_signed_year, count, supply, outputs, bins }`, its `bins` columns `{ bin, count, supply, outputs }` from the lowest balances. Types are p2pk (33- and 65-byte keys together), p2pkh, p2sh, p2wpkh, p2wsh and p2tr. An address is exposed once the chain shows its public key: a pay-to-key or Taproot address from its funding, any other once it spent. Counted per address, not per key: an address whose key was made public by another address counts as hidden until it shows the key itself. That left at least 2,832 BTC out of the whole exposed supply (0.04%) at block 979,786, in a search that didn't cover P2WSH addresses. The last-signed year is the UTC calendar year of the address's last spend, or of its first funding if it never spent: funding it more keeps the year, and an address emptied and funded again counts from that funding. Amounts are BTC.
   *
   * Endpoint: `GET /api/address/breakdown`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AddressBreakdown>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AddressBreakdown>>}
   */
  async getAddressBreakdown({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/address/breakdown`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Exposed addresses by balance
   *
   * How many addresses with a public key visible on the chain hold bitcoin, and how much, by balance. These are the pay-to-key and Taproot addresses, and any address once it spent, that hold more than zero after the latest published block. Returns `{ height, hash, date, count, supply, bins }` where `bins` is columns, `{ min, max, count, supply }`, one entry per balance bin holding any, from the lowest balances: each bin holds balances from `min` up to, not including, `max`, 1/64 of a decade (3.7%) wide, its edges 10^(i/64) satoshis rounded, from 1 satoshi to the 21M BTC cap. Amounts are BTC. Counted per address, not per key: an address whose key was made public by another address counts as hidden until it shows the key itself. That left at least 2,832 BTC out of the whole exposed supply (0.04%) at block 979,786, in a search that didn't cover P2WSH addresses.
   *
   * Endpoint: `GET /api/address/exposed-balances`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<ExposedBalances>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<ExposedBalances>>}
   */
  async getExposedBalances({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/address/exposed-balances`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Address hash-prefix matches
   *
   * The addresses whose hash starts with the given characters, so a wallet can look up its own without revealing them. The hash is RapidHash v3 over the raw address payload bytes, the prefix its first 1 to 16 hex characters, among addresses of one type: no raw address or xpub is sent. At most 100 are listed, and `truncated` says whether more match. Each match's balance is at `GET /api/address/{address}`.
   *
   * Endpoint: `GET /api/address/hash-prefix/{address_type}/{prefix}`
   *
   * @param {AddressOutputType} address_type
   * @param {string} prefix - First 1–16 hexadecimal nibbles of the RapidHash v3 hash over the raw
   *   address payload bytes.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AddressHashPrefixMatches>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AddressHashPrefixMatches>>}
   */
  async getAddressHashPrefixMatches(address_type, prefix, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/address/hash-prefix/${encodeURIComponent(address_type)}/${encodeURIComponent(prefix)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Address information
   *
   * An address's balance and transaction counts, confirmed and pending. Supports P2PKH, P2SH, P2WPKH, P2WSH, P2TR and P2A addresses, and P2PK public keys in hex (33 or 65 bytes). An output paid straight to a public key, as most block rewards of 2009 were, is listed under that key and not under the address made from it: the first block's 50 BTC are under its miner's key, not under `1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa`. Whether the address's public key is on show: `GET /api/address/{address}/exposed`.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address)*
   *
   * Endpoint: `GET /api/address/{address}`
   *
   * @param {Address} address
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AddressStats>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AddressStats>>}
   */
  async getAddress(address, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/address/${encodeURIComponent(address)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Address exposure
   *
   * Whether an address's public key has been shown, on the chain or in the mempool, and why. The answer is `{"exposed": true, "by": "type", "unchecked": []}`, or `{"exposed": false, "by": null, "unchecked": ["addresses", ...]}`. `by` is the first reason that applies, in this order: `type`, the address holds the key (`p2pk33`, `p2pk65` and `p2tr`); `spent`, a confirmed transaction spent from it (`p2pkh`, `p2sh`, `p2wpkh` and `p2wsh` show their key, or script, when they spend); `pending`, a transaction in the mempool spends from it; `sibling`, another address of the same key or script shows it. Siblings are every address that can be worked out from this one. For `p2pkh` and `p2wpkh`, which share their 20 bytes: each other, the `p2sh` address around the `p2wpkh` one (a "nested SegWit" address, starting with 3), the `p2sh` and `p2wsh` addresses of the `p2pkh` script, and a confirmed `p2pk33` or `p2pk65` output of the key, compressed or uncompressed. For `p2wsh`: the two `p2sh` addresses of its script. A `p2sh` address gives no other. A sibling's spend counts confirmed or pending.
   *
   * `exposed: false` is never a promise that the key is secret: it says Bitview found it in none of the places it looks. `unchecked` names the places it doesn't look, where the key may be on show all the same: `addresses`, spends from an address of the key that can't be worked out from this one (its other encoding's or, for `p2sh` and `p2wsh`, any other address of the key); `outputs`, bare multisig outputs listing the key and, for `p2sh` and `p2wsh`, pay-to-key ones; `scripts`, a multisig, Lightning or other script holding the key, shown by another address's spend; `taproot`, a Taproot address or spend using the key; `mempool`, transactions replaced or dropped before they confirmed, and keys in the outputs and scripts of waiting ones; `offchain`, an extended public key given to an app, a signed message, another chain, Lightning announcements. The list is empty when `exposed` is `true`, and for a `p2a` address, which has no key. An address that isn't valid answers as it does for `GET /api/address/{address}`.
   *
   * Endpoint: `GET /api/address/{address}/exposed`
   *
   * @param {Address} address
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AddressExposed>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AddressExposed>>}
   */
  async getAddressExposed(address, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/address/${encodeURIComponent(address)}/exposed`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Address history
   *
   * Every payment to and from an address, newest first, a row each: when, by which transaction, how much its balance changed, the balance after it, and what that change was worth in dollars by Bitview's own estimate of the price. For a year: `?start=2025-01-01&end=2026-01-01`; for a spreadsheet: `format=csv`, the columns and rows alone. `opening_sat` plus every `change_sat` is `closing_sat`. An answer holds at most 100 rows in blocks; more are read page by page with `limit=100`, then `after_txid`, the last row's `txid`, while `more` is `true`. When was an address first paid? The first row of `order=oldest&limit=1`: the oldest come first, and `after_txid` goes on to the newer ones. Newest first, the balance after a row is the balance after the row above it, less the change of that row above: further than about 200 payments from both ends of a long history, `balance_sat`, `opening_sat` and `closing_sat` are `null`, which is not zero, and whoever reads from the newest page goes on from the last balance they had by that sum; oldest first, by adding each row's own change. Payments not in a block yet come first, all on the first page, without a time, a height or dollars, and `unfinished` says how many; oldest first they come last, on the page whose `more` is `false`, and only that one counts those left out; while what one of them spends is still being looked up, its change and the balances from it on are `null`. Asking with an `end` leaves them out, and more than 100 of them are left out too: `waiting_left_out` says how many, and beside a CSV the header `Bitview-Waiting-Left-Out`. Dates pick blocks as they do in a series, so a block's own time can lie a little outside them. An address never used answers no rows and a balance of 0. Blockchain data only: which payments belong to one person, or what tax is due, it can't say.
   *
   * Endpoint: `GET /api/address/{address}/history`
   *
   * @param {Address} address
   * @param {object} [options]
   * @param {RangeIndex} [options.start] - From this block on: a height, a date (its first block, UTC) or a UTC time; a negative number counts back from the
   *   last block.
   * @param {RangeIndex} [options.end] - Up to this block, not included, written as `start`: `end=2026-01-01` ends with the last block of 2025. Payments not
   *   in a block yet are then left out.
   * @param {HistoryOrder} [options.order] - `newest` (default) or `oldest` first.
   * @param {Txid} [options.after_txid] - Only the payments older than this transaction, or with `order=oldest` the newer ones: one of the address's in a
   *   block, the last row's `txid` for the next page. Any other answers 422.
   * @param {number} [options.limit] - Rows to return, from the first in the order asked, at most 100, beside those of payments not in a block yet.
   *   Without it, everything asked for has to fit in 100, or the request is refused.
   * @param {Format} [options.format]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AddressHistory> | string) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AddressHistory> | string>}
   */
  async getAddressHistory(address, { start, end, order, after_txid, limit, format, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (start != null) params.set('start', String(start));
    if (end != null) params.set('end', String(end));
    if (order != null) params.set('order', String(order));
    if (after_txid != null) params.set('after_txid', String(after_txid));
    if (limit != null) params.set('limit', String(limit));
    if (format != null) params.set('format', String(format));
    const query = params.toString();
    const path = `/api/address/${encodeURIComponent(address)}/history${query ? '?' + query : ''}`;
    if (format === 'csv') return this.getText(path, { signal, onValue, cache, memCache });
    return this.getJson(path, { signal, onValue, cache, memCache }, { "rows": true, "unfinished": true, "unit": true });
  }

  /**
   * Address transactions
   *
   * An address's transactions, newest first: those waiting in the mempool, then the confirmed ones. Up to `max_txs` are answered (50 by default and at most). To continue, pass the last returned txid as `after_txid`, or request `GET /api/address/{address}/txs/chain/{after_txid}` for confirmed history. It gives no dollars: `GET /api/address/{address}/history` says what each payment was worth, and `GET /api/series/price_close/day1?start=2025-03-15&limit=1` a day's closing price. Two lists are far smaller, about 140 bytes a transaction, because they leave out inputs, outputs and fees. `GET /api/address/{address}/txs/brief` gives only the latest 50, those waiting in the mempool included: each one's ID, `value` (the satoshis the address received less those it spent), any look-alike addresses and, once it is in a block, the block's height and time. `GET /api/address/{address}/txs/summary` gives the whole confirmed history, up to 5,000 a page, without those waiting: each one's ID, `value`, block height and time, and place in the block.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions)*
   *
   * Endpoint: `GET /api/address/{address}/txs`
   *
   * @param {Address} address
   * @param {object} [options]
   * @param {Txid} [options.after_txid] - Continue after this transaction, a mempool or a confirmed one: the older ones (a confirmed
   *   cursor skips the mempool). One that is neither answers 422.
   * @param {number} [options.max_txs] - Transactions to return, at most 50 (the default); larger values return 50.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Transaction[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Transaction[]>>}
   */
  async getAddressTxs(address, { after_txid, max_txs, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (after_txid != null) params.set('after_txid', String(after_txid));
    if (max_txs != null) params.set('max_txs', String(max_txs));
    const query = params.toString();
    const path = `/api/address/${encodeURIComponent(address)}/txs${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Address confirmed transactions
   *
   * An address's newest confirmed transactions, up to `max_txs` (25 by default and at most). For the next page, request `GET /api/address/{address}/txs/chain/{after_txid}` with the last returned txid. Two lists are far smaller, about 140 bytes a transaction, because they leave out inputs, outputs and fees. `GET /api/address/{address}/txs/brief` gives only the latest 50, those waiting in the mempool included: each one's ID, `value` (the satoshis the address received less those it spent), any look-alike addresses and, once it is in a block, the block's height and time. `GET /api/address/{address}/txs/summary` gives the whole confirmed history, up to 5,000 a page, without those waiting: each one's ID, `value`, block height and time, and place in the block.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-chain)*
   *
   * Endpoint: `GET /api/address/{address}/txs/chain`
   *
   * @param {Address} address
   * @param {object} [options]
   * @param {number} [options.max_txs] - Transactions to return, at most 25 (the default); larger values return 25.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Transaction[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Transaction[]>>}
   */
  async getAddressConfirmedTxs(address, { max_txs, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (max_txs != null) params.set('max_txs', String(max_txs));
    const query = params.toString();
    const path = `/api/address/${encodeURIComponent(address)}/txs/chain${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Address confirmed transactions (paginated)
   *
   * An address's confirmed transactions older than `after_txid`, newest first: the next page of `GET /api/address/{address}/txs/chain`. Up to `max_txs` are answered (25 by default and at most); a txid outside the address's history answers `[]`. Esplora and mempool.space page the same way. Two lists are far smaller, about 140 bytes a transaction, because they leave out inputs, outputs and fees. `GET /api/address/{address}/txs/brief` gives only the latest 50, those waiting in the mempool included: each one's ID, `value` (the satoshis the address received less those it spent), any look-alike addresses and, once it is in a block, the block's height and time. `GET /api/address/{address}/txs/summary` gives the whole confirmed history, up to 5,000 a page, without those waiting: each one's ID, `value`, block height and time, and place in the block.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-chain)*
   *
   * Endpoint: `GET /api/address/{address}/txs/chain/{after_txid}`
   *
   * @param {Address} address
   * @param {Txid} after_txid - Last txid from the previous page (return transactions strictly older than this)
   * @param {object} [options]
   * @param {number} [options.max_txs] - Transactions to return, at most 25 (the default); larger values return 25.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Transaction[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Transaction[]>>}
   */
  async getAddressConfirmedTxsAfter(address, after_txid, { max_txs, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (max_txs != null) params.set('max_txs', String(max_txs));
    const query = params.toString();
    const path = `/api/address/${encodeURIComponent(address)}/txs/chain/${encodeURIComponent(after_txid)}${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Address transaction summary
   *
   * What each of an address's confirmed transactions did to its balance, newest first: the transaction's ID, its block's height and time, its place in the block, and `value`, the satoshis the address received less those it spent. Up to `max_txs` are answered (5,000 by default and at most). For the next page, request `GET /api/address/{address}/txs/summary/{last_seen_txid}` with the last returned txid. It gives no dollars: `GET /api/address/{address}/history` says what each payment was worth, and `GET /api/series/price_close/day1?start=2025-03-15&limit=1` a day's closing price.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-summary)*
   *
   * Endpoint: `GET /api/address/{address}/txs/summary`
   *
   * @param {Address} address
   * @param {object} [options]
   * @param {string} [options.max_txs] - Transactions to return, at most 5000 (the default); larger values return 5000, as does
   *   anything but a whole number, as mempool.space answers.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AddressTxSummary[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AddressTxSummary[]>>}
   */
  async getAddressTxsSummary(address, { max_txs, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (max_txs != null) params.set('max_txs', String(max_txs));
    const query = params.toString();
    const path = `/api/address/${encodeURIComponent(address)}/txs/summary${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Address transaction summary (paginated)
   *
   * What each of an address's confirmed transactions older than `last_seen_txid` did to its balance: the next page of `GET /api/address/{address}/txs/summary`. Up to `max_txs` are answered (5,000 by default and at most). A txid outside the address's history, or one waiting in the mempool, answers `[]`; one the server doesn't know answers 422.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-summary)*
   *
   * Endpoint: `GET /api/address/{address}/txs/summary/{last_seen_txid}`
   *
   * @param {Address} address
   * @param {string} last_seen_txid - Last txid from the previous page (return transactions strictly older than this). A value
   *   that isn't a txid is ignored, as mempool.space does.
   * @param {object} [options]
   * @param {string} [options.max_txs] - Transactions to return, at most 5000 (the default); larger values return 5000, as does
   *   anything but a whole number, as mempool.space answers.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AddressTxSummary[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AddressTxSummary[]>>}
   */
  async getAddressTxsSummaryAfter(address, last_seen_txid, { max_txs, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (max_txs != null) params.set('max_txs', String(max_txs));
    const query = params.toString();
    const path = `/api/address/${encodeURIComponent(address)}/txs/summary/${encodeURIComponent(last_seen_txid)}${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Address transactions in brief
   *
   * An address's latest 50 transactions, usually in a few KB: those `GET /api/address/{address}/txs` answers whole, the ones waiting in the mempool first, then the confirmed ones, newest first. Each has its ID, its block's height and time, and `value`: the satoshis the address received less those it spent. A waiting one has no height or time, and no `value` while what it spends is still being looked up. `paid_itself` is `true` where the address only paid itself: all the transaction spends and pays is its own, so the fee is `-value`. For the whole confirmed history: `GET /api/address/{address}/txs/summary`.
   *
   * `look_alikes` helps against address poisoning: a small payment sent so that an address made to resemble a familiar one is copied by mistake. It lists the addresses in the transaction that look like the one asked for, or like an address in another of these transactions, and is mostly `[]`. Of two such others each is listed as like the other: which one is genuine can't be told from here, and a likeness can be chance. Two addresses look alike when their last 4 characters agree and so do the first ones, past what every address of their type begins with (`1`, `3`, `bc1q`, `bc1p`): 2 of them against the address asked for, 3 between two others. Upper and lower case count as the same. One further back in the history isn't looked for, nor are two others compared that first appear in the same transaction: whoever made it chose both.
   *
   * Endpoint: `GET /api/address/{address}/txs/brief`
   *
   * @param {Address} address
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AddressTxBrief[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AddressTxBrief[]>>}
   */
  async getAddressTxsBrief(address, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/address/${encodeURIComponent(address)}/txs/brief`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Address mempool transactions
   *
   * An address's transactions still waiting in the mempool, newest first, up to `max_txs` (50 by default and at most).
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-transactions-mempool)*
   *
   * Endpoint: `GET /api/address/{address}/txs/mempool`
   *
   * @param {Address} address
   * @param {object} [options]
   * @param {number} [options.max_txs] - Transactions to return, at most 50 (the default); larger values return 50.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Transaction[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Transaction[]>>}
   */
  async getAddressMempoolTxs(address, { max_txs, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (max_txs != null) params.set('max_txs', String(max_txs));
    const query = params.toString();
    const path = `/api/address/${encodeURIComponent(address)}/txs/mempool${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Address UTXOs
   *
   * The outputs an address can still spend (UTXOs, unspent transaction outputs), unconfirmed ones included. Outputs that mempool transactions spend are left out. An address with more of them than `address_unspent_outputs` of `x-limits` (in `/openapi.json`; 500 by default) answers 400.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-utxo)*
   *
   * Endpoint: `GET /api/address/{address}/utxo`
   *
   * @param {Address} address
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Utxo[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Utxo[]>>}
   */
  async getAddressUtxos(address, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/address/${encodeURIComponent(address)}/utxo`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Validate address
   *
   * Whether a string is a valid Bitcoin address and, if so, its type and scriptPubKey. An invalid address answers `isvalid: false` with an error message; a string that isn't 2 to 130 letters and digits answers 400.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-address-validate)*
   *
   * Endpoint: `GET /api/v1/validate-address/{address}`
   *
   * @param {string} address - Bitcoin address to validate: 2 to 130 letters and digits (a P2PK public key in hex is 130);
   *   anything else answers 400, as mempool.space does
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AddressValidation>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AddressValidation>>}
   */
  async validateAddress(address, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/validate-address/${encodeURIComponent(address)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block information
   *
   * Details of a block by hash: height, time, transaction count, size, weight, and difficulty.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block)*
   *
   * Endpoint: `GET /api/block/{hash}`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockInfo>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockInfo>>}
   */
  async getBlock(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/block/${encodeURIComponent(hash)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block with extras
   *
   * A block's details with its fees, its reward and the mining pool that found it. It answers every field of `GET /api/block/{hash}`, plus `extras` and `stale`. `extras` holds the fees (total, median, percentiles), the reward, the pool, the coinbase, the input and output totals, the UTXO set's size, the bitcoin price in USD, the stale blocks at its height (`orphans`), and how the block matched the one this server expected from the mempool (`matchRate`, `expectedFees`; null without an audit). `stale` is always false: a block outside the best chain is not found.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-v1)*
   *
   * Endpoint: `GET /api/v1/block/{hash}`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockInfoV1>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockInfoV1>>}
   */
  async getBlockV1(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/block/${encodeURIComponent(hash)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block summary
   *
   * Every transaction of a block, in block order, as mempool.space summarises them.
   *
   * `vsize` is the weight / 4, unrounded, and `value` the sum of the outputs. `rate` is the effective feerate, unrounded: the fee over the virtual size Bitcoin Core's policy uses (larger for a transaction with many signature operations), as `GET /api/v1/cpfp/{txid}` measures it, or that of its chunk, the group of related transactions it was worth mining with. mempool.space's rates can differ: in many blocks it divides by the weight / 4 rounded up, which makes most of them slightly lower, and it groups transactions by a quicker approximation.
   *
   * `flags` takes mempool.space's bits. Some follow Bitview's own definition:
   * - `nonstandard`: Bitcoin Core's default policy at the block's height, as far as one transaction shows.
   * - `p2pk`: only when the key's first byte fits its length; mempool.space goes by the script's shape.
   * - `cpfp_parent`, `cpfp_child`: only where a transaction paid less, or more, than its share of its group's fee, by weight, by at least one satoshi and the price of one vbyte at the group's rate; mempool.space marks any relative in the block.
   * - `op_return`: only when nothing but data follows `OP_RETURN`.
   * - `inscription`: Ordinals envelopes only, not other protocols'.
   * - `fake_scripthash`: data that fills its scripts exactly counts only over two outputs or more, the last of at most 10,000 sats.
   * - `coinjoin`: no address may repeat, even among the inputs alone, and a bare public key counts as an address; mempool.space allows both. There is no `OP_RETURN` output and no inscription, and neither the inputs nor the outputs are five times as many as the other, or more. An amount found on both sides counts once, where mempool.space counts it on each.
   * - `batch_payout`: never the coinbase.
   * - `sighash_*`: from signatures read as a node reads them, where mempool.space goes by their sizes.
   * - `replacement`: never set, as the chain doesn't tell.
   *
   * Endpoint: `GET /api/v1/block/{hash}/summary`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockTxSummary[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockTxSummary[]>>}
   */
  async getBlockSummary(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/block/${encodeURIComponent(hash)}/summary`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block summary of one transaction
   *
   * One transaction of a block, as `GET /api/v1/block/{hash}/summary` shows it. 404 when the block doesn't hold it.
   *
   * Endpoint: `GET /api/v1/block/{hash}/tx/{txid}/summary`
   *
   * @param {BlockHash} hash
   * @param {Txid} txid
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockTxSummary>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockTxSummary>>}
   */
  async getBlockTxSummary(hash, txid, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/block/${encodeURIComponent(hash)}/tx/${encodeURIComponent(txid)}/summary`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * What a block's transactions sent
   *
   * Every transaction of a block but the coinbase in one answer, a list for each fact about them: how much it sent, who got it (others, only itself, or nobody), its fee, its size, how many outputs it spent, whether it has an `OP_RETURN` output (one that only holds data), and which of them have the same address on their first input. No address is named.
   *
   * What is sent is an upper limit, as in `GET /api/txs/day/{date}`: all that didn't go back to an address the transaction spent from, `OP_RETURN` outputs left out. Change to a new address counts too, as the chain doesn't tell it from a payment.
   *
   * Endpoint: `GET /api/block/{hash}/sent`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockSent>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockSent>>}
   */
  async getBlockSent(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/block/${encodeURIComponent(hash)}/sent`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * A block's notes by kind
   *
   * How many of a block's transactions carry a note, what an `OP_RETURN` output holds (an output that only carries data), and how many of each kind: minting a token (Runes, a way of putting tokens on Bitcoin), other Runes notes, words, other text, and the rest. Counts only: what a note says isn't given, nor which transaction carries it. The coinbase is left out.
   *
   * Each kind is told by a rule on the bytes, not by a guess of what they are for: an order to an exchange, or a note of another token protocol, is among the words, the text or the rest. The formats of single protocols are counted by block in the `op_return_*` series.
   *
   * Endpoint: `GET /api/block/{hash}/notes`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockNotes>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockNotes>>}
   */
  async getBlockNotes(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/block/${encodeURIComponent(hash)}/notes`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block header
   *
   * The block's 80-byte header, in hex.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-header)*
   *
   * Endpoint: `GET /api/block/{hash}/header`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Hex) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Hex>}
   */
  async getBlockHeader(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/block/${encodeURIComponent(hash)}/header`;
    return this.getText(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block hash by height
   *
   * The hash of the block at a height, as plain text.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-height)*
   *
   * Endpoint: `GET /api/block-height/{height}`
   *
   * @param {Height} height
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: BlockHash) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<BlockHash>}
   */
  async getBlockHashByHeight(height, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/block-height/${encodeURIComponent(height)}`;
    return this.getText(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block by timestamp
   *
   * The block whose timestamp is the closest at or before the given UNIX time. Of several with that timestamp, the lowest. For a time to come, that is the latest block.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-timestamp)*
   *
   * Endpoint: `GET /api/v1/mining/blocks/timestamp/{timestamp}`
   *
   * @param {Timestamp} timestamp
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockTimestamp>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockTimestamp>>}
   */
  async getBlockByTimestamp(timestamp, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/blocks/timestamp/${encodeURIComponent(timestamp)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Raw block
   *
   * The whole block, in its raw binary form.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-raw)*
   *
   * Endpoint: `GET /api/block/{hash}/raw`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Uint8Array) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Uint8Array>}
   */
  async getBlockRaw(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/block/${encodeURIComponent(hash)}/raw`;
    return this.getBytes(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block status
   *
   * Whether the block is in the best chain and, if so, its height and the hash of the next block. A block outside the best chain (orphaned or unknown) reports `in_best_chain: false`.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-status)*
   *
   * Endpoint: `GET /api/block/{hash}/status`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockStatus>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockStatus>>}
   */
  async getBlockStatus(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/block/${encodeURIComponent(hash)}/status`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block tip height
   *
   * Height of the latest block.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-tip-height)*
   *
   * Endpoint: `GET /api/blocks/tip/height`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Height) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Height>}
   */
  async getBlockTipHeight({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/blocks/tip/height`;
    return Number(await this.getText(path, { signal, onValue: onValue ? (v) => onValue(Number(v)) : undefined, cache, memCache }));
  }

  /**
   * Block tip hash
   *
   * Hash of the latest block.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-tip-hash)*
   *
   * Endpoint: `GET /api/blocks/tip/hash`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: BlockHash) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<BlockHash>}
   */
  async getBlockTipHash({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/blocks/tip/hash`;
    return this.getText(path, { signal, onValue, cache, memCache });
  }

  /**
   * Transaction ID at index
   *
   * The ID of the transaction at a position in the block (0 is the first), as plain text.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transaction-id)*
   *
   * Endpoint: `GET /api/block/{hash}/txid/{index}`
   *
   * @param {BlockHash} hash
   * @param {BlockTxIndex} index - Transaction index within the block (0-based)
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Txid) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Txid>}
   */
  async getBlockTxid(hash, index, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/block/${encodeURIComponent(hash)}/txid/${encodeURIComponent(index)}`;
    return this.getText(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block transaction IDs
   *
   * The IDs of the block's transactions, in block order.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transaction-ids)*
   *
   * Endpoint: `GET /api/block/{hash}/txids`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Txid[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Txid[]>>}
   */
  async getBlockTxids(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/block/${encodeURIComponent(hash)}/txids`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block transactions
   *
   * The block's first transactions, up to 25. The next ones are at `GET /api/block/{hash}/txs/{start_index}`.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transactions)*
   *
   * Endpoint: `GET /api/block/{hash}/txs`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Transaction[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Transaction[]>>}
   */
  async getBlockTxs(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/block/${encodeURIComponent(hash)}/txs`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block transactions (paginated)
   *
   * Up to 25 of the block's transactions, from position `start_index` on, a multiple of 25.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-transactions)*
   *
   * Endpoint: `GET /api/block/{hash}/txs/{start_index}`
   *
   * @param {BlockHash} hash
   * @param {BlockTxIndex} start_index - Starting transaction index within the block (0-based)
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Transaction[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Transaction[]>>}
   */
  async getBlockTxsFromIndex(hash, start_index, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/block/${encodeURIComponent(hash)}/txs/${encodeURIComponent(start_index)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Recent blocks
   *
   * The last 10 blocks.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks)*
   *
   * Endpoint: `GET /api/blocks`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockInfo[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockInfo[]>>}
   */
  async getBlocks({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/blocks`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Blocks from height
   *
   * Up to 10 blocks, from the given height down. For example, height=100 returns blocks 100, 99, 98, ..., 91. Height=0 returns only block 0. A height past the tip is not found.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks)*
   *
   * Endpoint: `GET /api/blocks/{height}`
   *
   * @param {Height} height
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockInfo[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockInfo[]>>}
   */
  async getBlocksFromHeight(height, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/blocks/${encodeURIComponent(height)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Recent blocks with extras
   *
   * The last 15 blocks, each with its fees, its reward and the mining pool that found it. Each row is as `GET /api/v1/block/{hash}` answers it.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks-v1)*
   *
   * Endpoint: `GET /api/v1/blocks`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockInfoV1[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockInfoV1[]>>}
   */
  async getBlocksV1({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/blocks`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Blocks from height with extras
   *
   * Up to 15 blocks, from the given height down, each with its fees, its reward and the mining pool that found it. Each row is as `GET /api/v1/block/{hash}` answers it. They are the published blocks among the 15 heights ending at the given one, so fewer (or none) past the tip.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-blocks-v1)*
   *
   * Endpoint: `GET /api/v1/blocks/{height}`
   *
   * @param {Height} height
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockInfoV1[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockInfoV1[]>>}
   */
  async getBlocksV1FromHeight(height, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/blocks/${encodeURIComponent(height)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Chain tips
   *
   * The last block of every chain the server's node knows: the best chain and each fork off it. They are listed as the node lists them (bitcoind's `getchaintips`, read at each new block). Only what this node saw: a resynced one knows few forks. 503 until the node's first answer is read.
   *
   * Endpoint: `GET /api/v1/chain-tips`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<ChainTip[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<ChainTip[]>>}
   */
  async getChainTips({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/chain-tips`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Stale tips
   *
   * The latest stale blocks, mined but left out of the best chain, highest first: the last block of each of the 25 highest forks. This is no record of all there have been: a node only learns of a fork while it runs, so there are none here from before this server's node was set up, and earlier ones have been longer. They are the forks the server's node holds as valid (`valid-fork` or `valid-headers` in `getchaintips`); every fork at the last height listed comes along, so a page ends between heights. Each fork's other blocks are listed in `extras.orphans` of the block rows at their heights. mempool.space's `stale`, `canonical`, `resolvedBy` and `txOverlap` are left out: the stale block's own details aren't indexed, and the canonical blocks at the tip's height and the next are rows of `/api/v1/blocks/{height}`. 503 until the node's first answer is read.
   *
   * Endpoint: `GET /api/v1/stale-tips`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<ChainTip[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<ChainTip[]>>}
   */
  async getStaleTips({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/stale-tips`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Stale tips below a height
   *
   * Stale blocks below a height, highest first: the next page of `GET /api/v1/stale-tips`. It lists the last blocks of 25 forks and of every other at the last height listed; empty past the last, about where this server's node was set up, not where forks began.
   *
   * Endpoint: `GET /api/v1/stale-tips/{height}`
   *
   * @param {Height} height
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<ChainTip[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<ChainTip[]>>}
   */
  async getStaleTipsBelow(height, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/stale-tips/${encodeURIComponent(height)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Blocks likely mined by Satoshi
   *
   * The blocks `is_patoshi` marks, about 21,000 from 2009 and 2010, by UTC day, with which of their coins have moved, when, and how much never has. It is an estimate: they share one early miner's pattern (Sergio Lerner's 'Patoshi'), often taken to be Satoshi Nakamoto's; the chain shows a way of mining, not who mined. The series `is_patoshi` says how it is read and how far to trust it.
   *
   * Amounts are in sats. Each block mined `value`, except those in `other_values`; block 0 is there at 0, as its 50 BTC can never be spent. The blocks' amounts less those in `moved` add up to `unmoved`, which is `patoshi_supply` at the latest block.
   *
   * Beside them, `unmarked_blocks` counts the other blocks up to the last marked one, and `unmarked_unmoved_blocks` those of them whose coins have never moved. Nearly all of the first are other miners'. Of the second, about 1,100 are likely the pattern's own, which the method leaves out (their nonces say how many, not which), so other miners' are nearer 3,800.
   *
   * The answer changes only when coins of the chain's first 70,000 blocks move: some months never, some days many times. A client that has it gets 304 until then. The `Bitview-Height` header, sent with the 304 too, is the latest block it was checked against. About 136 KB. 404 off mainnet, and until the chain holds block 70,000.
   *
   * Endpoint: `GET /api/blocks/patoshi`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<PatoshiBlocks>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<PatoshiBlocks>>}
   */
  async getPatoshiBlocks({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/blocks/patoshi`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block audits as a text file
   *
   * How 100 blocks compared with the ones this server expected from the mempool (their audits), from `start`, a multiple of 100. Each block is one line of tab-separated text, with its `observer`: this server's `--publicurl`, or `local` without one. A transaction the block left out is named by the later block that mined it (`+2:7,12-15` is positions 7 and 12 to 15 of the block two heights up), or by its txid when none of the next 36 blocks did. So a block's line appears about seven hours after it, and never changes. Only the audits this server recorded itself are here. Another server takes the file, as it is, in its `<bitviewdir>/mempool/audit-imports/` folder, for the blocks it has no audit of.
   *
   * Endpoint: `GET /api/server/audits/{start}`
   *
   * @param {Height} start - The first of the file's 100 heights, a multiple of 100.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: string) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<string>}
   */
  async getBlockAuditFile(start, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/server/audits/${encodeURIComponent(start)}`;
    return this.getText(path, { signal, onValue, cache, memCache });
  }

  /**
   * Audited heights
   *
   * Which blocks this server compared with the ones it expected from the mempool (their audits), as runs of heights, both ends included. The runs are `[first, last]` in ascending order, such as `[[976752, 978502], [978716, 979120]]`. They count the audits taken from other servers' files too; `GET /api/server/audits/{start}` gives only this server's own.
   *
   * Endpoint: `GET /api/server/audits`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<[Height, Height][]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<[Height, Height][]>>}
   */
  async getAuditedHeights({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/server/audits`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block health of a block
   *
   * How closely a block matched the one a server expected from its mempool (the transactions waiting to be mined), with the fees and weight expected. `matchRate` is the percent of the expected block's counted transactions the block included, as mempool.space computes block health (extra transactions don't lower it; ones too fresh, conflicting, under 1 sat/vB or displaced by better-paying extras aren't counted). With it come the expected fees and weight, the block's height and time, and `observer`, the server that expected it: this one, or another whose audits it took. A block with no audit answers 404.
   *
   * Endpoint: `GET /api/v1/block/{hash}/audit-summary`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AuditSummary>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AuditSummary>>}
   */
  async getBlockAuditSummary(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/block/${encodeURIComponent(hash)}/audit-summary`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Transactions a block left out of or added to its expected template
   *
   * Which transactions a block left out of, or added to, the one a server expected from its mempool, with how closely the two matched (`matchRate`). The lists are `missingTxs` (expected at 1 sat/vB or more, not mined, and not displaced by better-paying extras), `freshTxs` (expected, their package first seen within 3 minutes of the block, so not counted), `fullrbfTxs` (expected ones the block double-spent, with their descendants, and the mined ones that did it), `addedTxs` (mined, known but not expected) and `unseenTxs` (mined, not in the mempool before); `prioritizedTxs`, `sigopTxs` and `acceleratedTxs` are always empty here. `observer` is the server that expected it: this one, or another whose audits it took. A block with no audit answers 204 with no body, as mempool.space does, which the MCP tool reads as `null`.
   *
   * A 204 (no content) fails; the same name ending in "or null" reads it as null.
   *
   * Endpoint: `GET /api/v1/mining/blocks/audit/{hash}`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AuditDetail>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AuditDetail>>}
   */
  async getBlockAudit(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/blocks/audit/${encodeURIComponent(hash)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Transactions a block left out of or added to its expected template
   *
   * Which transactions a block left out of, or added to, the one a server expected from its mempool, with how closely the two matched (`matchRate`). The lists are `missingTxs` (expected at 1 sat/vB or more, not mined, and not displaced by better-paying extras), `freshTxs` (expected, their package first seen within 3 minutes of the block, so not counted), `fullrbfTxs` (expected ones the block double-spent, with their descendants, and the mined ones that did it), `addedTxs` (mined, known but not expected) and `unseenTxs` (mined, not in the mempool before); `prioritizedTxs`, `sigopTxs` and `acceleratedTxs` are always empty here. `observer` is the server that expected it: this one, or another whose audits it took. A block with no audit answers 204 with no body, as mempool.space does, which the MCP tool reads as `null`.
   *
   * A 204 (no content) reads as null.
   *
   * Endpoint: `GET /api/v1/mining/blocks/audit/{hash}`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<?AuditDetail>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<?AuditDetail>>}
   */
  async getBlockAuditOrNull(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/blocks/audit/${encodeURIComponent(hash)}`;
    return this.getJsonOrNull(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block health score of a block
   *
   * The same block health as `GET /api/v1/block/{hash}/audit-summary`, in the shape mempool.space gives a block's score. It says how closely the block matched the one this server expected from the mempool, with the expected fees and weight. `matchRate` is in percent. A block with no audit returns the JSON string "null".
   *
   * Endpoint: `GET /api/v1/mining/blocks/audit/score/{hash}`
   *
   * @param {BlockHash} hash
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AuditScoreResponse>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AuditScoreResponse>>}
   */
  async getBlockAuditScore(hash, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/blocks/audit/score/${encodeURIComponent(hash)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block health of the latest 16 blocks
   *
   * How closely each of the latest 16 blocks matched the one this server expected from the mempool, in percent. `matchRate` is mempool.space's block health, as `GET /api/v1/block/{hash}/audit-summary` defines it; each row names its block by hash, and blocks with no audit are left out.
   *
   * Endpoint: `GET /api/v1/mining/blocks/audit/scores`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AuditScore[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AuditScore[]>>}
   */
  async getRecentAuditScores({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/blocks/audit/scores`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block health of the 16 blocks through a height
   *
   * How closely each of the 16 blocks ending at `height` matched the one this server expected from the mempool, in percent. `matchRate` is mempool.space's block health, as `GET /api/v1/block/{hash}/audit-summary` defines it; each row names its block by hash, and blocks with no audit are left out.
   *
   * Endpoint: `GET /api/v1/mining/blocks/audit/scores/{height}`
   *
   * @param {Height} height
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<AuditScore[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<AuditScore[]>>}
   */
  async getAuditScores(height, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/blocks/audit/scores/${encodeURIComponent(height)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block health over time
   *
   * How closely blocks matched the ones this server expected from the mempool, one block for each stretch of a period. The rows are `[timestamp, height, matchRate]` (in percent, as `GET /api/v1/block/{hash}/audit-summary` defines it): one per time bucket, its first audited block. Over HTTP, the `x-total-count` header counts the period's audited blocks.
   *
   * Endpoint: `GET /api/v1/mining/blocks/predictions/{time_period}`
   *
   * @param {TimePeriod} time_period - Lookback period: `24h`, `3d`, `1w`, `1m`, `3m`, `6m`, `1y`, `2y`, `3y`, `4y` or `all`.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<[number, Height, number][]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<[number, Height, number][]>>}
   */
  async getAuditPredictions(time_period, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/blocks/predictions/${encodeURIComponent(time_period)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Whether a mined transaction was expected
   *
   * Whether one of a block's transactions was in the block this server expected from the mempool. `expected` says it was, `seen` that it was in the mempool before the block, and `conflict` that it double-spent an expected transaction; `added`, `prioritized` and `accelerated` are always false here.
   *
   * Endpoint: `GET /api/v1/block/{hash}/tx/{txid}/audit`
   *
   * @param {BlockHash} hash
   * @param {Txid} txid
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<TxAudit>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<TxAudit>>}
   */
  async getTransactionAudit(hash, txid, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/block/${encodeURIComponent(hash)}/tx/${encodeURIComponent(txid)}/audit`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Soft-fork deployments
   *
   * Every soft fork (a tightening of Bitcoin's rules) that mainnet's miners signalled for in the blocks they mined, oldest first. Each has its signal (a block version number, or one of version bits 0 to 12), counting window, threshold, start and timeout, activation height and the source of each value. Empty on other chains, whose heights and thresholds differ. The series `version_bit_{bit}_block_count_*` and `version_{number}_or_higher_block_count_*` count the blocks signalling each.
   *
   * Endpoint: `GET /api/deployments`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Deployment[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Deployment[]>>}
   */
  async getDeployments({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/deployments`;
    return this.getJson(path, { signal, onValue, cache, memCache }, { "signal": true });
  }

  /**
   * List all mining pools
   *
   * Every known mining pool, by today's name, with the names it had before.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pools)*
   *
   * Endpoint: `GET /api/v1/mining/pools`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<PoolInfo[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<PoolInfo[]>>}
   */
  async getPools({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/pools`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Mining pool statistics
   *
   * Mining pools ranked by the blocks they mined over a period, with each one's share of all blocks. Each also has its count of empty blocks and how its blocks matched the ones expected from the mempool; the answer adds the network's estimated hashrate over the last 24 hours, 3 days and 7 days.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pools)*
   *
   * Endpoint: `GET /api/v1/mining/pools/{time_period}`
   *
   * @param {TimePeriod} time_period - Lookback period: `24h`, `3d`, `1w`, `1m`, `3m`, `6m`, `1y`, `2y`, `3y`, `4y` or `all`.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<PoolsSummary>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<PoolsSummary>>}
   */
  async getPoolRanking(time_period, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/pools/${encodeURIComponent(time_period)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Mining pool details
   *
   * Block counts and mining shares by time period for one pool.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool)*
   *
   * Endpoint: `GET /api/v1/mining/pool/{slug}`
   *
   * @param {PoolSlug} slug
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<PoolDetail>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<PoolDetail>>}
   */
  async getPool(slug, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/pool/${encodeURIComponent(slug)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * All pools hashrate (all time)
   *
   * Each mining pool's estimated hashrate (the computing power it mines with), week by week over the whole chain. Only the pools that mined in the last week are listed, by time and then by their rank over that last week. `share` is the pool's part of a week's blocks, `avgHashrate` that part of the network's hashrate over the week. Weeks end on Mondays at 00:00 UTC.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-hashrates)*
   *
   * Endpoint: `GET /api/v1/mining/hashrate/pools`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<PoolHashrateEntry[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<PoolHashrateEntry[]>>}
   */
  async getPoolsHashrate({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/hashrate/pools`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * All pools hashrate
   *
   * Each mining pool's estimated hashrate (the computing power it mines with), week by week over a period. The rows are as in `GET /api/v1/mining/hashrate/pools`. Only completed weeks that end in the period are listed, so `24h` and `3d` are often empty.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-hashrates)*
   *
   * Endpoint: `GET /api/v1/mining/hashrate/pools/{time_period}`
   *
   * @param {TimePeriod} time_period - Lookback period: `24h`, `3d`, `1w`, `1m`, `3m`, `6m`, `1y`, `2y`, `3y`, `4y` or `all`.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<PoolHashrateEntry[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<PoolHashrateEntry[]>>}
   */
  async getPoolsHashrateByPeriod(time_period, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/hashrate/pools/${encodeURIComponent(time_period)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Mining pool hashrate
   *
   * One mining pool's estimated hashrate (the computing power it mines with), week by week over the whole chain. Weeks in which it found no block are left out.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-hashrate)*
   *
   * Endpoint: `GET /api/v1/mining/pool/{slug}/hashrate`
   *
   * @param {PoolSlug} slug
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<PoolHashrateEntry[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<PoolHashrateEntry[]>>}
   */
  async getPoolHashrate(slug, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/pool/${encodeURIComponent(slug)}/hashrate`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Mining pool blocks
   *
   * The latest blocks a mining pool found, up to 100, newest first.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-blocks)*
   *
   * Endpoint: `GET /api/v1/mining/pool/{slug}/blocks`
   *
   * @param {PoolSlug} slug
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockInfoV1[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockInfoV1[]>>}
   */
  async getPoolBlocks(slug, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/pool/${encodeURIComponent(slug)}/blocks`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Mining pool blocks before height
   *
   * Up to 100 blocks a mining pool found below the given height, newest first. Pass the last height of a page to get the next one.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mining-pool-blocks)*
   *
   * Endpoint: `GET /api/v1/mining/pool/{slug}/blocks/{height}`
   *
   * @param {PoolSlug} slug
   * @param {Height} height
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockInfoV1[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockInfoV1[]>>}
   */
  async getPoolBlocksFromHeight(slug, height, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/pool/${encodeURIComponent(slug)}/blocks/${encodeURIComponent(height)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Network hashrate (all time)
   *
   * The network's estimated hashrate (all miners' computing power) day by day, and every difficulty adjustment, since the first block. The answer also has the current hashrate, over the last 7 days, and the current difficulty.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-hashrate)*
   *
   * Endpoint: `GET /api/v1/mining/hashrate`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<HashrateSummary>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<HashrateSummary>>}
   */
  async getHashrate({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/hashrate`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Network hashrate
   *
   * The network's estimated hashrate (all miners' computing power) day by day over a period, with its difficulty adjustments. The answer also has the current hashrate, over the last 7 days, and the current difficulty.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-hashrate)*
   *
   * Endpoint: `GET /api/v1/mining/hashrate/{time_period}`
   *
   * @param {TimePeriod} time_period - Lookback period: `24h`, `3d`, `1w`, `1m`, `3m`, `6m`, `1y`, `2y`, `3y`, `4y` or `all`.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<HashrateSummary>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<HashrateSummary>>}
   */
  async getHashrateByPeriod(time_period, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/hashrate/${encodeURIComponent(time_period)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Difficulty adjustments (all time)
   *
   * Every difficulty adjustment in the chain's history.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-difficulty-adjustments)*
   *
   * Endpoint: `GET /api/v1/mining/difficulty-adjustments`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<DifficultyAdjustmentEntry[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<DifficultyAdjustmentEntry[]>>}
   */
  async getDifficultyAdjustments({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/difficulty-adjustments`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Difficulty adjustments
   *
   * The difficulty adjustments of a period, newest first. Each is `[timestamp, height, difficulty, adjustment]`, `adjustment` being the new difficulty divided by the one before.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-difficulty-adjustments)*
   *
   * Endpoint: `GET /api/v1/mining/difficulty-adjustments/{time_period}`
   *
   * @param {TimePeriod} time_period - Lookback period: `24h`, `3d`, `1w`, `1m`, `3m`, `6m`, `1y`, `2y`, `3y`, `4y` or `all`.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<DifficultyAdjustmentEntry[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<DifficultyAdjustmentEntry[]>>}
   */
  async getDifficultyAdjustmentsByPeriod(time_period, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/difficulty-adjustments/${encodeURIComponent(time_period)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Mining reward statistics
   *
   * What miners earned over the last `block_count` blocks: the total reward and the fees in it, with the number of transactions. Amounts are in sats.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-reward-stats)*
   *
   * Endpoint: `GET /api/v1/mining/reward-stats/{block_count}`
   *
   * @param {number} block_count - Number of recent blocks to include
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<RewardStats>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<RewardStats>>}
   */
  async getRewardStats(block_count, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/reward-stats/${encodeURIComponent(block_count)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block fees
   *
   * The average total of the fees in a block, point by point over a period. A point averages the blocks of a stretch of time that grows with the period: one block a point for `24h` and `3d`, 5 minutes for `1w`, up to a day for `all`. Fees are in sats, with the stretch's average bitcoin price in USD.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-fees)*
   *
   * Endpoint: `GET /api/v1/mining/blocks/fees/{time_period}`
   *
   * @param {TimePeriod} time_period - Lookback period: `24h`, `3d`, `1w`, `1m`, `3m`, `6m`, `1y`, `2y`, `3y`, `4y` or `all`.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockFeesEntry[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockFeesEntry[]>>}
   */
  async getBlockFees(time_period, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/blocks/fees/${encodeURIComponent(time_period)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block rewards
   *
   * The average reward a block paid its miner (new bitcoin plus fees), point by point over a period. The points are spaced as in `GET /api/v1/mining/blocks/fees/{time_period}`. Rewards are in sats, with the stretch's average bitcoin price in USD.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-rewards)*
   *
   * Endpoint: `GET /api/v1/mining/blocks/rewards/{time_period}`
   *
   * @param {TimePeriod} time_period - Lookback period: `24h`, `3d`, `1w`, `1m`, `3m`, `6m`, `1y`, `2y`, `3y`, `4y` or `all`.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockRewardsEntry[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockRewardsEntry[]>>}
   */
  async getBlockRewards(time_period, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/blocks/rewards/${encodeURIComponent(time_period)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block fee rates
   *
   * The spread of the fee rates paid in blocks, from the lowest to the highest, point by point over a period. Each point has the minimum, the 10th, 25th, 50th (median), 75th and 90th percentiles and the maximum, in whole sat/vB (satoshis per virtual byte); `GET /api/v1/mining/blocks/fee-rates/{time_period}/precise` has 3 decimals.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-feerates)*
   *
   * Endpoint: `GET /api/v1/mining/blocks/fee-rates/{time_period}`
   *
   * @param {TimePeriod} time_period - Lookback period: `24h`, `3d`, `1w`, `1m`, `3m`, `6m`, `1y`, `2y`, `3y`, `4y` or `all`.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockFeeRatesEntry[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockFeeRatesEntry[]>>}
   */
  async getBlockFeeRates(time_period, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/blocks/fee-rates/${encodeURIComponent(time_period)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block fee rates (precise)
   *
   * The spread of the fee rates paid in blocks, from the lowest to the highest, point by point over a period, to 3 decimals. Each point has the minimum, the 10th, 25th, 50th (median), 75th and 90th percentiles and the maximum, in sat/vB (satoshis per virtual byte).
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-block-feerates)*
   *
   * Endpoint: `GET /api/v1/mining/blocks/fee-rates/{time_period}/precise`
   *
   * @param {TimePeriod} time_period - Lookback period: `24h`, `3d`, `1w`, `1m`, `3m`, `6m`, `1y`, `2y`, `3y`, `4y` or `all`.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockFeeRatesPreciseEntry[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockFeeRatesPreciseEntry[]>>}
   */
  async getBlockFeeRatesPrecise(time_period, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/blocks/fee-rates/${encodeURIComponent(time_period)}/precise`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block sizes and weights
   *
   * The average size (in bytes) and weight (in weight units) of blocks, point by point over a period. The points are spaced as in `GET /api/v1/mining/blocks/fees/{time_period}`.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-sizes-weights)*
   *
   * Endpoint: `GET /api/v1/mining/blocks/sizes-weights/{time_period}`
   *
   * @param {TimePeriod} time_period - Lookback period: `24h`, `3d`, `1w`, `1m`, `3m`, `6m`, `1y`, `2y`, `3y`, `4y` or `all`.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockSizesWeights>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockSizesWeights>>}
   */
  async getBlockSizesWeights(time_period, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/mining/blocks/sizes-weights/${encodeURIComponent(time_period)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Projected mempool blocks
   *
   * The next blocks as they'd be mined from the transactions waiting now, each with its size, transaction count and fees. Up to eight are projected, as mempool.space does. Every block, block 0 the next, is packed much as Bitcoin Core packs a block (whole CPFP chunks by feerate, in dependency order, within Core's default weight and sigop budgets), ranked by the node's signed modified fees (including `prioritisetransaction`), with paid fees in the statistics. One thing differs from Core: a large transaction, or group of linked ones, that just misses takes the place of the last smaller ones when it pays more than they do together. The last block holds whatever is left: more than a block when the mempool is busy. `GET /api/mempool-blocks/{index}` serves each with its transactions, except such a last one.
   *
   * Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-blocks-fees)*
   *
   * Endpoint: `GET /api/v1/fees/mempool-blocks`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<MempoolBlock[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<MempoolBlock[]>>}
   */
  async getMempoolBlocks({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/fees/mempool-blocks`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Recommended fees
   *
   * The fee rate to pay for a transaction to confirm in the next block, within half an hour or within an hour, in whole sat/vB (satoshis per virtual byte). `economyFee` is for one that can wait, and `minimumFee` is the lowest rate the mempool takes, rounded up to a whole sat/vB, so at least 1. `hourFee` is no promise of an hour: it is worked out from the middle rates of the next three projected blocks, and is lower when they aren't full. When the third block's middle rate is under `minimumFee`, it is `minimumFee`, so it can be 1 here and 1.6 in `GET /api/v1/fees/precise`, whose `minimumFee` can be far under 1. From 19 November to 17 December 2026 it was enough for a block within the hour 82.8% of the time.
   *
   * Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-recommended-fees)*
   *
   * Endpoint: `GET /api/v1/fees/recommended`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<RecommendedFees>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<RecommendedFees>>}
   */
  async getRecommendedFees({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/fees/recommended`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Recommended fee rates (precise)
   *
   * The fee rate to pay for a transaction to confirm in the next block, within half an hour or within an hour, in sat/vB (satoshis per virtual byte) to three decimals. The fields are those of `GET /api/v1/fees/recommended`, but, as mempool.space does it, `fastestFee` has 0.5 sat/vB added and is at least 1, and `halfHourFee` has 0.25 added and is at least 0.5; the others can be under 1 sat/vB. `hourFee` is no promise of an hour: it is worked out from the middle rates of the next three projected blocks, and is lower when they aren't full. From 19 November to 17 December 2026 it was enough for a block within the hour 70.6% of the time; the one of `GET /api/v1/fees/recommended`, never under 1 and most often the higher of the two, 82.8%.
   *
   * Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-recommended-fees-precise)*
   *
   * Endpoint: `GET /api/v1/fees/precise`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<PreciseRecommendedFees>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<PreciseRecommendedFees>>}
   */
  async getPreciseFees({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/fees/precise`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Fee estimates by blocks to wait
   *
   * The fee rate to pay, in sat/vB (satoshis per virtual byte), by how many blocks a payment can wait: 1 to 25, 144 (about a day), 504 (about three and a half days) and 1008 (about a week). None of them is a promise. The form is Esplora's, for wallets and libraries written for it. The rates are those of `GET /api/v1/fees/precise`, shared out over the blocks: 1 and 2 are its `fastestFee`, 3 to 5 its `halfHourFee`, 6 to 25 its `hourFee`, 144 and 504 its `economyFee`, 1008 its `minimumFee`. A far target is no forecast: it says what is low now, down to the least the mempool takes, and can be too little if fees rise while the payment waits. `GET /api/fees/now` has prices of its own, and says how often those were enough.
   *
   * Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.
   *
   * *[Esplora docs](https://github.com/Blockstream/esplora/blob/master/API.md#get-fee-estimates)*
   *
   * Endpoint: `GET /api/fee-estimates`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<FeeEstimates>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<FeeEstimates>>}
   */
  async getFeeEstimates({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/fee-estimates`;
    return this.getJson(path, { signal, onValue, cache, memCache }, true);
  }

  /**
   * What to pay now, and how soon each fee rate would get into a block
   *
   * What to pay for a place in a block now: `within_hour` for the next hour, `within_day` when a day is soon enough, each in sat/vB with how often it was enough lately. `rates` then says what any other fee rate gets.
   *
   * `within_hour` is just over the rate in the middle of the next block's room, and never under what half of the last 48 blocks took; while less than half a block waits, those 48 alone say it. `within_day` is just over what one in four of those blocks took, so never more. What a block took is the rate its cheapest tenth paid at most. The `Bitview-Height` header is the last of those blocks. Neither is a promise: `in_time` is the share of past minutes, over the last four weeks, at which a block took as little as the price said then, in time, and `minutes_counted` is how many minutes that rests on. Minutes close together share the same blocks: over a single day the share swings by some ten points. When fees climb fast, both miss more often than `in_time` says. `in_time` is null until 1,440 minutes are counted. For the hour these are minutes the server followed the mempool in, so a new server says null for its first day.
   *
   * `rates` is what a payment of 140 vbytes made now would get, at each of up to a few dozen fee rates, the dearest first: the projected block it would stand in, what is ahead of it, and in how many minutes it should be in a block. A larger payment waits a little longer. `GET /api/tx/{txid}/progress` says the same of a payment that already waits; one made now stands behind all who pay the same, one that waits behind half of them.
   *
   * The rates are chosen from the mempool. They lie closest together near the front of the queue, where little is ahead, and where the payments at one rate by themselves fill a large stretch of the queue, that rate and the one 0.001 sat/vB above it each have a row. For a rate between two, take the cheaper one's row: it gets that or better. The last is the least the server's node takes.
   *
   * `minutes` is a range, `early` to `late`, then the `likely` time. It is given for the next three blocks only (`block` 0 to 2), and null there too when the range would be over 6 hours wide. If it is null on the first row, no time can be told for now: the server hasn't followed the mempool for the whole of the last hour, because it has just started or its node stopped answering for a while. `late` is a stricter mark than `within_hour`: a row at that price can say over 60 minutes. `GET /api/tx/{txid}/progress` says how often such times were right and where they are weakest.
   *
   * For the moment between a new block and the mempool following it, the answer is a 503 with the code `state_updating`: ask again a second later. It is the same until a server just started has its first mempool.
   *
   * Once the server's Bitcoin node hasn't given its mempool for 5 minutes, the answer is a 503 with the code `state_updating` rather than old rates. That can last: `node_silent_since` of `GET /api/server/sync` says whether the node is silent, and since when.
   *
   * Endpoint: `GET /api/fees/now`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<FeesNow>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<FeesNow>>}
   */
  async getFeesNow({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/fees/now`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Usual fees by hour and day
   *
   * When it has usually been cheaper to pay for a place in a block, by hour of the day and for Sunday against the other days, in UTC. Each figure is the median, over the blocks found then in the last 8 weeks of whole days, of the low end of what a block took (`tx_effective_fee_rate_low_estimate`, in sat/vB); it changes once a day. The figures rank the hours and aren't rates to pay: of the payments waiting at a block's low end or up to 10% over it, only about 60% were in that block. `GET /api/fees/now` says what to pay now. Usually cheaper, never a promise: on the blocks since 2017, waiting from the afternoon (15:00 to 19:00) for the usually cheapest hour cost 37% less in all, though about one in four who waited paid more, and waiting from the night saved little. The other days are one figure because no order among them has held.
   *
   * Endpoint: `GET /api/fees/usual`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<UsualFees>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<UsualFees>>}
   */
  async getUsualFees({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/fees/usual`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Mempool statistics
   *
   * Current mempool backlog: transaction count, total virtual size, total fees, and fee histogram.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool)*
   *
   * Endpoint: `GET /api/mempool`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<MempoolInfo>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<MempoolInfo>>}
   */
  async getMempool({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/mempool`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Mempool transaction IDs
   *
   * The IDs of all the transactions in the mempool, waiting to be mined.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-transaction-ids)*
   *
   * Endpoint: `GET /api/mempool/txids`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Txid[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Txid[]>>}
   */
  async getMempoolTxids({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/mempool/txids`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Recent mempool transactions
   *
   * The last 10 transactions to enter the mempool. Each `value` is the sum of the inputs (outputs plus `fee`).
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-mempool-recent)*
   *
   * Endpoint: `GET /api/mempool/recent`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<MempoolTxSummary[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<MempoolTxSummary[]>>}
   */
  async getMempoolRecent({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/mempool/recent`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Recent RBF replacements
   *
   * The latest transactions replaced, while waiting to be mined, by a version paying more (RBF, replace-by-fee), up to 25. Each comes as the tree of its versions, in the shape of `replacements` in `GET /api/v1/tx/{txid}/rbf`.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-replacements)*
   *
   * Endpoint: `GET /api/v1/replacements`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<ReplacementNode[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<ReplacementNode[]>>}
   */
  async getReplacements({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/replacements`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Recent full-RBF replacements
   *
   * The latest replacements (RBF, replace-by-fee) of a transaction that hadn't signalled it could be replaced, up to 25. They are the trees of `GET /api/v1/replacements` where at least one replaced version hadn't (full RBF), in the same shape.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-fullrbf-replacements)*
   *
   * Endpoint: `GET /api/v1/fullrbf/replacements`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<ReplacementNode[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<ReplacementNode[]>>}
   */
  async getFullrbfReplacements({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/fullrbf/replacements`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Projected mempool block
   *
   * One of the next blocks as projected from the mempool, with its statistics and its transactions in block order. Each transaction is in esplora's light shape as `GET /api/mempool/recent` lists them (`txid`, `fee`, `vsize`, `value`, here the sum of the outputs: the whole body is at `GET /api/tx/{txid}`), with `value_returned` beside: the part of `value` that goes back to an address the transaction was spent from, so most likely change, or somebody paying themselves. Change sent to a fresh address can't be told apart and counts as sent. `value_returned` is left out while an output the transaction spends isn't known yet. `index` is the block's position in `GET /api/v1/fees/mempool-blocks`: 0 is the next block, packed by Bitview as the rest are. The last one answers 404 while it holds more than a block (what's left of a busy mempool: only its stats are served), as does a block past the projection. The returned `hash` is an opaque content token: poll `GET /api/mempool-blocks/{index}/diff/{since}` with it as `since` to follow changes instead of refetching the block.
   *
   * Endpoint: `GET /api/mempool-blocks/{index}`
   *
   * @param {MempoolBlockIndex} index
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<MempoolBlockContent>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<MempoolBlockContent>>}
   */
  async getMempoolBlock(index, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/mempool-blocks/${encodeURIComponent(index)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Projected mempool block changes
   *
   * What changed in one of the next blocks projected from the mempool since the copy you hold, whose `hash` you pass as `since`. `order` is the new block in order: each entry is either `[start, count]`, the client's transactions `start..start + count` kept in order, or a transaction in the same light shape as the block's, to place there, replacing what was known of its txid. Walk `order` once to rebuild, replace the cached `stats` with the response's, and evict what was cached for the txids in `removed`. Use the response `hash` as the next `since`; with `If-None-Match` an unchanged block answers 304. A `since` this server doesn't hold (aged out, another server's, or from before a restart) is answered from no copy, with `since` `"0"`: every entry is new and `removed` is empty, so replace the copy and drop what was cached for txids not in `order`. If the block's answer had a `bitview-origin` header, several servers share this address: ask for the changes at the URL it names, the server that holds your copy.
   *
   * Endpoint: `GET /api/mempool-blocks/{index}/diff/{since}`
   *
   * @param {MempoolBlockIndex} index
   * @param {MempoolBlockHash} since - The `hash` of the client's copy, from the block or a previous diff
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<MempoolBlockDiff>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<MempoolBlockDiff>>}
   */
  async getMempoolBlockDiff(index, since, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/mempool-blocks/${encodeURIComponent(index)}/diff/${encodeURIComponent(since)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Payments in the next seven blocks and who signed them
   *
   * Every payment waiting in the next seven blocks, block by block, and everybody who signed one, as a list of one step from nothing: `GET /api/mempool/queue/diff/{since}` then gives the steps after it, a new one every 5 seconds, so ask for this once and follow. A payment is known by its number, not its ID: `GET /api/mempool/queue/{version}/{payment}` turns one into the other. A person is a key that signed: one in the script, or handed in beside it, for which a signature in the payment holds. Of a 2-of-3 those are the two who signed. The first who signs for a script's address (`3…` or a long `bc1q…`) is that address instead: so two keys can be one person, and one key several. No key or address is told, only what a picture of somebody needs: the last two bytes of what the key's own address carries, or that script's, how old the address is that they signed for, and how many coins it still holds. A payment is told once that was looked up for everybody who signed it: at once nearly always, and some steps later after a start with a very full mempool. The same two bytes are the same key or address, or chance, never proof of the same person. One to two megabytes, a tenth of it or less where a proxy compresses it.
   *
   * Endpoint: `GET /api/mempool/queue`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<MempoolQueueStep[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<MempoolQueueStep[]>>}
   */
  async getMempoolQueue({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/mempool/queue`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Changes to the payments in the next seven blocks
   *
   * Every step after the one you hold, oldest first; pass its `to` as `since`. An empty list if there is none yet, with `304` for `If-None-Match`. There is a new one every 5 seconds, if anything changed. On mainnet something always does: no step for more than 30 seconds means that this server has lost its node or is behind the chain, and what you hold grows old. The last 60 are kept: for an older `since`, another server's or one from before a restart, the answer is the one step of `GET /api/mempool/queue`, which has no `from` and replaces all you hold. After each step compare its `sum` with yours: if they differ, ask for the whole again. `behind` as `since` gives all who wait behind the seventh block, those that look alike in one pile, as one step from nothing whose `to` begins with `behind`: go on with that. What follows `behind-` is the `to` of the queue at the same moment. Some of the queue's steps have none there, more of them the more wait. If the answer had a `bitview-origin` header, several servers share this address: go on at the URL it names, as numbers and versions are one server's own.
   *
   * Endpoint: `GET /api/mempool/queue/diff/{since}`
   *
   * @param {string} since - The `to` of the last step the client holds, or `behind`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<MempoolQueueStep[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<MempoolQueueStep[]>>}
   */
  async getMempoolQueueDiff(since, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/mempool/queue/diff/${encodeURIComponent(since)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Payment by its number in the queue, or its ID
   *
   * A payment of the queue by its `number` in the version you hold (the `to` of your last step), or by its transaction ID: both, to turn one into the other. Of a pile behind the seventh block only the one that came first is known. `404` if that version has no such payment, and once three newer ones are out: take the steps since, then ask with the number it has now. The version just before a step with `found` is answered until two more such steps are out after that one, as a payment that left with a block has no newer number.
   *
   * Endpoint: `GET /api/mempool/queue/{version}/{payment}`
   *
   * @param {string} version - The `to` of the last step the client holds
   * @param {NumberOrTxid} payment - The payment's number in that version, or its transaction ID
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<MempoolQueuePayment>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<MempoolQueuePayment>>}
   */
  async getMempoolQueuePayment(version, payment, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/mempool/queue/${encodeURIComponent(version)}/${encodeURIComponent(payment)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Next block template
   *
   * A template for the next block, ready for a miner to complete (BIP 22), built by Bitview from the mempool. Its transactions are projected block 0's in its order, as `GET /api/mempool-blocks/0` serves them, every parent before its children. It holds `version`, `previousblockhash`, `transactions` (each with `data`, `txid`, `hash`, `depends`, `fee`, `sigops`, `weight`), `coinbasevalue` (the subsidy plus the transactions' fees), `target`, `bits`, `curtime`, `mintime` (the tip's median time past plus one, raised by BIP 94 and BIP 54 at a retarget's edges, as Bitcoin Core computes it), `height`, `default_witness_commitment` and the rest, the format pools and mining software read. A complete block once a miner adds a coinbase paying `coinbasevalue` and carrying `default_witness_commitment`. Built once per projection of block 0 and dated as the request arrives (`curtime`), always on the current tip: `503` for the moment after a new block, until block 0 is projected on it. Bitcoin Core doesn't validate it first: check it as any template from a third party. Only on mainnet and regtest: 404 elsewhere.
   *
   * *[BIP 22](https://github.com/bitcoin/bips/blob/master/bip-0022.mediawiki)*
   *
   * Endpoint: `GET /api/block-template`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlockTemplate>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlockTemplate>>}
   */
  async getBlockTemplate({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/block-template`;
    return this.getJson(path, { signal, onValue, cache, memCache }, { "coinbaseaux": true, "vbavailable": true });
  }

  /**
   * Txid by index
   *
   * The ID of the transaction at a position in the whole chain's order (0 is the first ever), as plain text.
   *
   * Endpoint: `GET /api/tx-index/{index}`
   *
   * @param {TxIndex} index - Global transaction index across the chain
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Txid) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Txid>}
   */
  async getTxidByIndex(index, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/tx-index/${encodeURIComponent(index)}`;
    return this.getText(path, { signal, onValue, cache, memCache });
  }

  /**
   * Transactions of a kind
   *
   * The confirmed transactions of one kind, such as `coinjoin` or `inscription`, in full, up to 25 at a time. They are numbered from the oldest: `start` to `end` as in a series, the latest 25 without them. A kind is any the series both flag on each transaction (`has_{kind}` or `is_{kind}`, by `tx_index`) and count (`{kind}_tx_count_cumulative`, by `height`), such as `post_quantum_script`, `p2pk`, `inscription` or `coinjoin`; an unknown one answers 404, with a message that lists every kind. That count is also each block's place in the list: a block's transactions are numbered from the count through the block before it to its own.
   *
   * Endpoint: `GET /api/txs/kind/{kind}`
   *
   * @param {string} kind - Kind of transaction
   * @param {object} [options]
   * @param {number} [options.start] - Inclusive start: a number from 0, the oldest. Negative numbers count from the end. Omitted, `kind_txs_per_request` of `x-limits` (in `/openapi.json`) before `end`.
   * @param {number} [options.end] - Exclusive end. Negative numbers count from the end. Omitted, `kind_txs_per_request` after `start`, or the latest of them without one.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<KindTxs>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<KindTxs>>}
   */
  async getKindTxs(kind, { start, end, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (start != null) params.set('start', String(start));
    if (end != null) params.set('end', String(end));
    const query = params.toString();
    const path = `/api/txs/kind/${encodeURIComponent(kind)}${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * CPFP info
   *
   * A transaction's ancestors and descendants, waiting with it or mined in its block, and the effective fee rate they give it (CPFP, child pays for parent: a child paying more lifts its parent). A mempool transaction answers its live package; a confirmed one its package among its block's transactions; an unknown transaction, or a confirmed one without relatives in its block, `{"ancestors":[]}`.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-children-pay-for-parent)*
   *
   * Endpoint: `GET /api/v1/cpfp/{txid}`
   *
   * @param {Txid} txid
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Cpfp>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Cpfp>>}
   */
  async getCpfp(txid, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/cpfp/${encodeURIComponent(txid)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * RBF replacement history
   *
   * The versions of a transaction that replaced one another before confirming (RBF, replace-by-fee), as a tree. Both `replacements` and `replaces` are null when the server knows of no replacement within the time it keeps them. A history past 63 versions or 4,096 transactions comes cut to its newest part, its root marked `"truncated": true`.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-rbf-history)*
   *
   * Endpoint: `GET /api/v1/tx/{txid}/rbf`
   *
   * @param {Txid} txid
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<RbfResponse>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<RbfResponse>>}
   */
  async getTxRbf(txid, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/v1/tx/${encodeURIComponent(txid)}/rbf`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Transaction information
   *
   * Full details of a transaction by txid: inputs, outputs, fee, size, and confirmation status.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction)*
   *
   * Endpoint: `GET /api/tx/{txid}`
   *
   * @param {Txid} txid
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Transaction>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Transaction>>}
   */
  async getTx(txid, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/tx/${encodeURIComponent(txid)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Transaction hex
   *
   * The raw transaction, as hex text.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-hex)*
   *
   * Endpoint: `GET /api/tx/{txid}/hex`
   *
   * @param {Txid} txid
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Hex) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Hex>}
   */
  async getTxHex(txid, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/tx/${encodeURIComponent(txid)}/hex`;
    return this.getText(path, { signal, onValue, cache, memCache });
  }

  /**
   * Transaction merkleblock proof
   *
   * Proof that a transaction is in its block, as a `merkleblock` message in hex (BIP 37).
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-merkleblock-proof)*
   *
   * Endpoint: `GET /api/tx/{txid}/merkleblock-proof`
   *
   * @param {Txid} txid
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Hex) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Hex>}
   */
  async getTxMerkleblockProof(txid, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/tx/${encodeURIComponent(txid)}/merkleblock-proof`;
    return this.getText(path, { signal, onValue, cache, memCache });
  }

  /**
   * Transaction merkle proof
   *
   * Proof that a confirmed transaction is in its block: the hashes that link it to the block's merkle root. With them come the block's height and the transaction's position in it.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-merkle-proof)*
   *
   * Endpoint: `GET /api/tx/{txid}/merkle-proof`
   *
   * @param {Txid} txid
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<MerkleProof>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<MerkleProof>>}
   */
  async getTxMerkleProof(txid, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/tx/${encodeURIComponent(txid)}/merkle-proof`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Output spend status
   *
   * Whether one output of a transaction has been spent and, if so, by which transaction. An output no known transaction holds is unspent.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-outspend)*
   *
   * Endpoint: `GET /api/tx/{txid}/outspend/{vout}`
   *
   * @param {Txid} txid
   * @param {Vout} vout - Output index
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<TxOutspend>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<TxOutspend>>}
   */
  async getTxOutspend(txid, vout, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/tx/${encodeURIComponent(txid)}/outspend/${encodeURIComponent(vout)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * All output spend statuses
   *
   * Whether each of a transaction's outputs has been spent and, if so, by which transaction, in output order.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-outspends)*
   *
   * Endpoint: `GET /api/tx/{txid}/outspends`
   *
   * @param {Txid} txid
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<TxOutspend[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<TxOutspend[]>>}
   */
  async getTxOutspends(txid, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/tx/${encodeURIComponent(txid)}/outspends`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Where a payment stands
   *
   * Whether a payment waits, is in a block, was replaced or was dropped, and what that means for it: its place in the line, when it should be in a block, what a new version of it would have to pay, the block it is in, or what replaced it.
   *
   * `minutes` is a range first, `early` to `late`, then the `likely` time. It is given for the next three blocks only (`position.block` 0 to 2): further back there is just the place. Of 21,000 payments first seen from 4 to 17 December 2026, 78% were given a time, and 88% of those were in a block within it; most of the rest came later or never. The other 22% stood further back, or their range was over 6 hours wide. Asked while they wait, the times hold less often: of all that waited in the next three blocks at any hour from 4 to 16 December 2026, however long already, 61% were given a time, and 79% of those were in a block within it. A payment that ten blocks have passed over, taking others as cheap or cheaper, is given none: a time told then was wrong more often than right. It can still be mined. The times are weakest for payments under 0.21 sat/vB that stand in the second or third block: 76% of those were in a block within theirs. Those days held no jam. None is given either until the server has followed the mempool for an hour.
   *
   * `fee` and the amounts in `bump` are whole fees in sats, not rates: over `vsize` they are sat/vB. Only whoever sent the payment can make a new version.
   *
   * The chain comes first: a payment replaced in the mempool but mined after all is `mined`. One this server hasn't seen yet, or no longer remembers, is `unknown`: it remembers a payment for an hour after it left the mempool, and a replaced one for a day after its last version did.
   *
   * Endpoint: `GET /api/tx/{txid}/progress`
   *
   * @param {Txid} txid
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<TxProgress>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<TxProgress>>}
   */
  async getTransactionProgress(txid, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/tx/${encodeURIComponent(txid)}/progress`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Output spend statuses of several transactions
   *
   * Whether each output of up to 50 transactions has been spent and, if so, by which transaction: one array per transaction, in the order asked, each as `GET /api/tx/{txid}/outspends` answers it. A transaction not found, or a value that isn't a transaction ID, gets an empty array. Together they may have 50000 outputs.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-outspends)*
   *
   * Endpoint: `GET /api/txs/outspends`
   *
   * @param {object} options
   * @param {string} options.txids - Transaction IDs, separated by commas: at most `outspends_txids_per_request` of `x-limits`
   *   (in `/openapi.json`)
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<TxOutspend[][]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<TxOutspend[][]>>}
   */
  // @ts-expect-error Missing options are checked at runtime.
  async getTxsOutspends({ txids, signal, onValue, cache, memCache } = {}) {
    if (txids == null) throw new TypeError('getTxsOutspends: options.txids is required');
    const params = new URLSearchParams();
    params.set('txids', String(txids));
    const query = params.toString();
    const path = `/api/txs/outspends${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Transaction raw
   *
   * The raw transaction, as binary data.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-raw)*
   *
   * Endpoint: `GET /api/tx/{txid}/raw`
   *
   * @param {Txid} txid
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Uint8Array) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Uint8Array>}
   */
  async getTxRaw(txid, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/tx/${encodeURIComponent(txid)}/raw`;
    return this.getBytes(path, { signal, onValue, cache, memCache });
  }

  /**
   * Transaction status
   *
   * Whether a transaction is confirmed and, if so, its block's height, hash and time. A transaction not in the chain, pending or unknown, is `{"confirmed":false}`.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-status)*
   *
   * Endpoint: `GET /api/tx/{txid}/status`
   *
   * @param {Txid} txid
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<TxStatus>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<TxStatus>>}
   */
  async getTxStatus(txid, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/tx/${encodeURIComponent(txid)}/status`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Transaction first-seen times
   *
   * When each of the given transactions was first seen in the mempool, as UNIX times in seconds, in the order asked. Known for those in the mempool and those that recently left it other than by replacement (mined ones included); 0 otherwise.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#get-transaction-times)*
   *
   * Endpoint: `GET /api/v1/transaction-times`
   *
   * @param {object} options
   * @param {Txid[]} options.txids - Transaction IDs to look up (at most `txids_per_request` of `x-limits` in `/openapi.json`).
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Timestamp[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Timestamp[]>>}
   */
  // @ts-expect-error Missing options are checked at runtime.
  async getTransactionTimes({ txids, signal, onValue, cache, memCache } = {}) {
    if (txids == null) throw new TypeError('getTransactionTimes: options.txids is required');
    const params = new URLSearchParams();
    for (const _v of txids) params.append('txId[]', String(_v));
    const query = params.toString();
    const path = `/api/v1/transaction-times${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Broadcast transaction
   *
   * Sends a signed transaction to the Bitcoin network, through the server's node, and answers its ID as plain text. The body is the raw transaction as hexadecimal text (at most 800000 request bytes, including whitespace: a standard transaction's largest size). No responses are cached. Cancellation or a transport error after dispatch may leave the submission outcome unknown; do not automatically retry.
   *
   * *[Mempool.space docs](https://mempool.space/docs/api/rest#post-transaction)*
   *
   * Endpoint: `POST /api/tx`
   *
   * @param {string} body
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @returns {Promise<Txid>}
   */
  async postTx(body, { signal } = {}) {
    const path = `/api/tx`;
    return this.postText(path, body, { signal, contentType: 'text/plain; charset=utf-8' });
  }

  /**
   * The oldest coin that moved each day
   *
   * For every UTC day since 1 January 2009, the oldest coin that moved: the block it moved in, the block it had last moved in and when, how much it held, and how much of that had never moved since it was mined (all or nothing). A coin is a transaction output, and the oldest is the one created first. Entries line up with the series at `day1`; the last is today's so far, and the `Bitview-Height` header is the last block read. The largest gap between the two blocks is, to within a day, the longest any coin was ever still. How much moved each day by age is in the `age_*_transfer_volume` series.
   *
   * Endpoint: `GET /api/old-coins/days`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<OldestCoins>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<OldestCoins>>}
   */
  async getOldestCoins({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/old-coins/days`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Old coins that moved lately
   *
   * The coins that moved in the past 24 hours (the blocks the `_24h` series cover) after staying still for at least an age. The layout is that of `GET /api/old-coins/{age}/{date}`.
   *
   * Endpoint: `GET /api/old-coins/{age}`
   *
   * @param {string} age - How long the coins had been still, at least: an age the `age_*` series start at, such as `10y`, `1y` or `6m`; `0` for every coin
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<OldCoins>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<OldCoins>>}
   */
  async getOldCoinsLatest(age, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/old-coins/${encodeURIComponent(age)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Old coins that moved on a day
   *
   * The coins that moved on a UTC day after staying still for at least an age, such as 10 years, by the block each had last moved in. An entry is the coins that had come in with one block and moved that day, in whichever payments; `origins` counts them. `longest` has the 100 oldest, oldest first; when `origins` is more, the rest are left out. `largest_by_month` has the largest of each month they had last moved in, oldest month first. `value` and `coins` are the totals of every entry, listed or not, and equal the sums of the day's `age_*` series from that age up.
   *
   * Each entry says how much of it had never moved since it was mined (the block's coinbase), and what it was worth in US dollars then and on moving (null before the first price). A coin is a transaction output. One made and spent on the same day counts if it was still for the age asked, at `0` even within one block; bitcoin that moves twice counts each time.
   *
   * The ages are `0`, `1h`, `1d`, `1w`, `1m`, `2m`, `3m`, `4m`, `5m`, `6m`, `9m`, `1y`, `18m`, `2y`, `3y`, `4y`, `5y`, `6y`, `7y`, `8y`, `10y`, `12y`, `15y`, in years of 365 days. Days and ages are on the running maximum of block times, as in the series, since a block can be dated before the one it follows; `last_moved_time` is the block's own date. For a day not over, `last` is the latest block. The chain shows that coins moved, not who moved them or why, nor that they were sold. 404 for a day without a block yet.
   *
   * Endpoint: `GET /api/old-coins/{age}/{date}`
   *
   * @param {string} age - How long the coins had been still, at least: an age the `age_*` series start at, such as `10y`, `1y` or `6m`; `0` for every coin
   * @param {Date} date - UTC day, on the running maximum of block times, as the series by day have it
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<OldCoins>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<OldCoins>>}
   */
  async getOldCoins(age, date, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/old-coins/${encodeURIComponent(age)}/${encodeURIComponent(date)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * A day's transactions
   *
   * What a UTC day's transactions were for and what they sent at most: totals of four kinds (tokens, inscriptions, other `OP_RETURN` data, plain ones), an even sample of up to 4,000, and the 150 whose `sent_least` is largest, each with the others of them it spends from. `sent` is an upper limit: all that didn't go back to an address the transaction spent from, so change to a new address counts too, as the chain doesn't tell it from a payment. It can be most of the figure. Only where several people spend in one transaction can it be too low: what comes back to any address spent from is left out, also when another of them paid it. `sent_least` is a careful low figure: if at most a hundredth of what addresses received came back and two or more others got something, the largest share is left out too, as it may be the sender's change. It isn't a guarantee, as the chain doesn't say who owns an address. `all_to_one_address` marks those that sent everything to one address: the sender may be moving their own.
   *
   * Days are on the running maximum of block times, as in the series by day, so a block's own `time` can fall in the day before, or be earlier than the block before it. A closed day always gives the same rows; while a day isn't over, `last` is the latest block and the sample changes with each one. Coinbases are left out. Each kind is counted after the ones before it, so `inscription` and `op_return` can be below `inscription_tx_count` and `op_return_tx_count`, which counts coinbases too, while `plain` equals `plain_tx_count` over the day. Planned for January 2027: the kind `inscription` splits into `inscription_token` (an inscription that is text with the keys `p` and `tick`, as BRC-20's are) and `inscription_other`, and `inscription` goes away. 404 for a day without a block yet.
   *
   * Endpoint: `GET /api/txs/day/{date}`
   *
   * @param {Date} date - UTC day, on the running maximum of block times, as the series by day have it
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<DayTxs>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<DayTxs>>}
   */
  async getDayTxs(date, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/txs/day/${encodeURIComponent(date)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Latest UTXO set
   *
   * What is still unspent of each block's outputs (the UTXO set), how many and how much bitcoin, as of the latest block. The layout is that of `GET /api/utxo-set/{point}`. `?index=day1` gives it by the UTC day the coins last moved, each day named in `origins.date`, about 200 KB instead of 12.6 MB.
   *
   * Endpoint: `GET /api/utxo-set`
   *
   * @param {object} [options]
   * @param {Index} [options.index] - Sums `origins` by the period each coin was created in, numbered as the series at this index
   *   are: a time period (`day1`, `week1`, `month1`, `year1`, ...), `halving_epoch` or
   *   `difficulty_epoch`. Without it, one entry per block.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<UtxoSet>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<UtxoSet>>}
   */
  async getUtxoSetLatest({ index, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (index != null) params.set('index', String(index));
    const query = params.toString();
    const path = `/api/utxo-set${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * UTXO set at block height or date
   *
   * What was still unspent of each block's outputs (the UTXO set), how many and how much bitcoin, after a given block or day. The point is a block (`840000`) or a UTC day (`YYYY-MM-DD`), read after its last published block. Returns `{ height, hash, date, count, supply, origins }`; entry `i` of `origins.count` and `origins.supply` (BTC) is what remains unspent of block `i`'s outputs: about 12.6 MB. With `index`, entry `i` is what remains of the outputs created in period `i` instead, 0 for a period without any, and entry `i` of `origins.date` is that period's first day (UTC): at `day1` (about 200 KB), 1 January 2009 first, two days before the first block, and last the point's own day so far. Epochs are numbered from 0 and have no `date`, nor do periods shorter than a day, counted from 1 January 2009, 00:00 UTC. Two dates at the same `index` show what a rise or fall is made of: between 22 December 2024 and 23 December 2026 the set fell from 188.0 to 161.0 million outputs. At `year1`, those made in 2023 and 2024 fell by 63.2 million, those of earlier years by 8.1 million, and 44.3 million made in 2025 and 2026 are still there.
   *
   * Endpoint: `GET /api/utxo-set/{point}`
   *
   * @param {HeightOrDate} point - Confirmed block height (`840000`) or UTC calendar day (`YYYY-MM-DD`)
   * @param {object} [options]
   * @param {Index} [options.index] - Sums `origins` by the period each coin was created in, numbered as the series at this index
   *   are: a time period (`day1`, `week1`, `month1`, `year1`, ...), `halving_epoch` or
   *   `difficulty_epoch`. Without it, one entry per block.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<UtxoSet>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<UtxoSet>>}
   */
  async getUtxoSet(point, { index, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (index != null) params.set('index', String(index));
    const query = params.toString();
    const path = `/api/utxo-set/${encodeURIComponent(point)}${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * UTXO set changes of a block or date
   *
   * The outputs a block or a UTC day created and spent: what it changed in the UTXO set, the outputs still unspent. The point is a block (`840000`) or a day's published blocks (`YYYY-MM-DD`). Returns `{ first, last, hash, date, created, spent }`: `created` has one row per block, `spent` one row per creation height, each as columnar `height`, `count` and `supply` (BTC). The set after block `first - 1` plus `created` minus `spent` is the set after block `last`.
   *
   * Endpoint: `GET /api/utxo-set/{point}/diff`
   *
   * @param {HeightOrDate} point - Confirmed block height (`840000`) or UTC calendar day (`YYYY-MM-DD`)
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<UtxoSetDiff>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<UtxoSetDiff>>}
   */
  async getUtxoSetDiff(point, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/utxo-set/${encodeURIComponent(point)}/diff`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Where the coins of a block or date went, by type
   *
   * Which types of output (such as Taproot) the spent coins came from and which they went to, the same type included, for a block (`840000`) or a UTC day (`YYYY-MM-DD`), in BTC. Do coins leave Taproot, and for what? What went back to an address it was spent from is apart, in `returned`, and is often most of the money. Change sent to a new address can't be told from a payment, so it counts in `to`. Fees have a line of their own, and `coinbase` is what miners were paid.
   *
   * A payment of several types of input doesn't say which of them paid which output: what each gives is shared among all it pays, in proportion. A type's `spent` is its `*_transfer_volume`. Its `*_output_value` is its own `returned`, plus every type's `to` for it, plus `coinbase` for it (`op_return_value` for `op_return`). A closed day always gives the same answer; the last day is its blocks so far.
   *
   * Endpoint: `GET /api/utxo-set/{point}/flows`
   *
   * @param {HeightOrDate} point - Confirmed block height (`840000`) or UTC calendar day (`YYYY-MM-DD`)
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<UtxoSetFlows>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<UtxoSetFlows>>}
   */
  async getUtxoSetFlows(point, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/utxo-set/${encodeURIComponent(point)}/flows`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Coins that match a rule
   *
   * How much bitcoin matches a rule of your own, by when it last moved and the price then, at any block or day. A rule compares, for each coin still unspent, `age` (days since the coin last moved), `paid` (the dollar price of a bitcoin when it last moved), `price` (the dollar price at the block asked about), `block` (the height it last moved at). `age >= 210 and paid > 2 * price` is the coins that haven't moved for 210 days and are worth less than half of what was paid. In profit is `paid < price`, in loss `paid > price`, every coin `age >= 0`. `paid` is 0 for coins that last moved before the first price, 16 August 2010. It is a formula as `GET /api/series/compute` takes: numbers, `+ - * / ^`, comparisons `< > <= >= == !=`, `and`, `or`, parentheses, `abs`, `log`, `log10`, `sqrt`, `exp`, `min(a, b)`, `max(a, b)` and `mod(a, b)`. Returns the rule and the block with the matching BTC, its share of all bitcoin, the average price paid, its cost, worth and profit in dollars, the number of outputs, and `undecided_btc`: the BTC the rule has no answer for, such as where it divides by a price of 0, in none of the sums. For a share of a group, ask twice and divide. To see how much of an old group has moved since, ask for the same blocks at two dates: `block <= 209581` is the bitcoin that had lain still for five years on 25 November 2017, 2,807,015 BTC `at=2017-11-25` and 2,373,382 `at=2026-12-23`, so 433,634 (15.4%) moved in between. Moving proves a coin wasn't lost; lying still proves nothing. A rule takes 1000 bytes, 10 levels of nesting and a cost of 32 a coin, where each number, field and operation costs 1 except ^ 16, mod 5, exp 8, log 6, log10 6, sma 4, median 4.
   *
   * Endpoint: `GET /api/coins`
   *
   * @param {object} options
   * @param {string} options.where - The rule, true or false for each coin: comparisons over `age`, `paid`, `price` and `block`,
   *   joined by `and`, `or` and parentheses.
   * @param {HeightOrDate} [options.at] - A block height (`840000`) or a UTC day (`YYYY-MM-DD`, its last block). The latest block when
   *   absent.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Coins>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Coins>>}
   */
  // @ts-expect-error Missing options are checked at runtime.
  async getCoins({ where, at, signal, onValue, cache, memCache } = {}) {
    if (where == null) throw new TypeError('getCoins: options.where is required');
    const params = new URLSearchParams();
    params.set('where', String(where));
    if (at != null) params.set('at', String(at));
    const query = params.toString();
    const path = `/api/coins${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Server info
   *
   * What this silent payments server covers: its network, its last indexed block and the kinds of tweaks it serves. The kinds are the full index and cut-through (without fully spent transactions), both taking a dust limit.
   *
   * Endpoint: `GET /blindbit/mainnet/info`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlindbitInfo>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlindbitInfo>>}
   */
  async getBlindbitInfo({ signal, onValue, cache, memCache } = {}) {
    const path = `/blindbit/mainnet/info`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Last indexed block
   *
   * The height of the last indexed block.
   *
   * Endpoint: `GET /blindbit/mainnet/block-height`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlindbitBlockHeight>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlindbitBlockHeight>>}
   */
  async getBlindbitBlockHeight({ signal, onValue, cache, memCache } = {}) {
    const path = `/blindbit/mainnet/block-height`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block hash
   *
   * The hash of the block at a height.
   *
   * Endpoint: `GET /blindbit/mainnet/block-hash/{height}`
   *
   * @param {Height} height
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlindbitBlockHash>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlindbitBlockHash>>}
   */
  async getBlindbitBlockHash(height, { signal, onValue, cache, memCache } = {}) {
    const path = `/blindbit/mainnet/block-hash/${encodeURIComponent(height)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Tweak index
   *
   * What a light wallet needs to find silent payments in a block: one public value (a tweak) for each transaction that could hold one. Those are the block's eligible transactions with a Taproot output of at least `dustLimit` sats; tweaks are compressed points in hex, in block order. A light wallet multiplies each by its scan key and tests the resulting output keys against the block's new outputs (`GET /blindbit/mainnet/filter/{kind}/{height}`, kind `new-utxos`). `dustLimit` is optional and takes any value, as BlindBit takes it (0 when left out), but transactions whose Taproot outputs all hold less than 600 sats aren't held, so any limit below 600 answers as 600.
   *
   * Endpoint: `GET /blindbit/mainnet/tweak-index/{height}`
   *
   * @param {Height} height
   * @param {object} [options]
   * @param {number} [options.dustLimit] - Minimum Taproot output value in sats. Defaults to 0.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Tweak[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Tweak[]>>}
   */
  async getBlindbitTweakIndex(height, { dustLimit, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (dustLimit != null) params.set('dustLimit', String(dustLimit));
    const query = params.toString();
    const path = `/blindbit/mainnet/tweak-index/${encodeURIComponent(height)}${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Cut-through tweaks
   *
   * The tweaks of a block's transactions that may still hold an unspent silent payment, leaving out the fully spent ones. They are those of `GET /blindbit/mainnet/tweak-index/{height}` whose transaction still has an unspent Taproot output of at least `dustLimit` sats, as of the last indexed block: what a wallet restoring its balance alone scans. The wallet's limit applies to unspent outputs even below 600 sats.
   *
   * Endpoint: `GET /blindbit/mainnet/tweaks/{height}`
   *
   * @param {Height} height
   * @param {object} [options]
   * @param {number} [options.dustLimit] - Minimum Taproot output value in sats. Defaults to 0.
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<Tweak[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<Tweak[]>>}
   */
  async getBlindbitTweaks(height, { dustLimit, signal, onValue, cache, memCache } = {}) {
    const params = new URLSearchParams();
    if (dustLimit != null) params.set('dustLimit', String(dustLimit));
    const query = params.toString();
    const path = `/blindbit/mainnet/tweaks/${encodeURIComponent(height)}${query ? '?' + query : ''}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Block filter
   *
   * A compact filter that tells a wallet whether a block may pay to or spend one of the wallet's own Taproot outputs, without downloading the block. It is a BIP158 Golomb-coded set (P = 19, M = 784,931, keyed by the block hash) of the block's new Taproot output keys (`new-utxos`, the x-only keys) or of its spends of Taproot outputs (`spent`, hashed as in `GET /blindbit/mainnet/spent-index/{height}`). Repeated elements count once, as in BIP158 (BlindBit repeats them), which leaves every membership test's answer the same.
   *
   * Endpoint: `GET /blindbit/mainnet/filter/{kind}/{height}`
   *
   * @param {BlindbitFilterKind} kind
   * @param {Height} height
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlindbitFilter>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlindbitFilter>>}
   */
  async getBlindbitFilter(kind, height, { signal, onValue, cache, memCache } = {}) {
    const path = `/blindbit/mainnet/filter/${encodeURIComponent(kind)}/${encodeURIComponent(height)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Spent index
   *
   * Short hashes of the Taproot outputs a block spends, so a wallet can tell whether any was its own. Each is the first 8 bytes of `sha256(txid ‖ vout ‖ block hash)` in hex (the txid and this block's hash in internal byte order, the vout little-endian): a wallet hashes its own outpoints to find which this block spends. Always an object, even when empty (BlindBit then answers `[]`, which spdk can't read).
   *
   * Endpoint: `GET /blindbit/mainnet/spent-index/{height}`
   *
   * @param {Height} height
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlindbitSpentIndex>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlindbitSpentIndex>>}
   */
  async getBlindbitSpentIndex(height, { signal, onValue, cache, memCache } = {}) {
    const path = `/blindbit/mainnet/spent-index/${encodeURIComponent(height)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Taproot outputs
   *
   * The Taproot outputs of a block's transactions that could hold a silent payment, each marked spent or not. The transactions are those `GET /blindbit/mainnet/tweak-index/{height}` lists, in block order; spent is as of the last indexed block. `block_height` and `timestamp` are the block's (BlindBit sends 0 for the height, and for the time of spent outputs). An output whose key isn't a point on the curve is left out: it can't be a payment, and spdk refuses a whole block over one.
   *
   * Endpoint: `GET /blindbit/mainnet/utxos/{height}`
   *
   * @param {Height} height
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<BlindbitUtxo[]>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<BlindbitUtxo[]>>}
   */
  async getBlindbitUtxos(height, { signal, onValue, cache, memCache } = {}) {
    const path = `/blindbit/mainnet/utxos/${encodeURIComponent(height)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * Broadcast transaction
   *
   * Sends a signed transaction to the Bitcoin network through the server's node, as `POST /api/tx` does. The body is `{"data": "<hex>"}`, the raw transaction in hex; the answer is its txid as a JSON string. No responses are cached.
   *
   * Endpoint: `POST /blindbit/mainnet/forward-tx`
   *
   * @param {ForwardTx} body
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @returns {Promise<Txid>}
   */
  async postBlindbitForwardTx(body, { signal } = {}) {
    const path = `/blindbit/mainnet/forward-tx`;
    return this.postJson(path, JSON.stringify(body), { signal, contentType: 'application/json' });
  }

  /**
   * Live BTC/USD price
   *
   * The current price of one bitcoin in US dollars, as a number alone, derived from the chain's own payments with no exchange data. It comes from the round-dollar amounts among the outputs of the oracle's recent blocks, with the mempool's outputs blended in when available, to the cent: `price` of `GET /api/oracle/live`. Confirmed per-height history is available at `GET /api/series/price/height`. Not found before the oracle's first prices; null on a chain without prices, as off mainnet. It rests on the payments of the last 12 blocks, the newest counting most (the mempool's waiting ones take the oldest block's place), so after a sudden jump it can trail the exchanges by a few percent for 20 minutes or more.
   *
   * Endpoint: `GET /api/oracle/price`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<?Dollars>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<?Dollars>>}
   */
  async getLivePrice({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/oracle/price`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * The oracle now
   *
   * How Bitview's price oracle reads the chain right now: the payments it counts, the prices it considers and the one it picks. It reads as `GET /api/oracle/blocks/{height}` reads a block: with the mempool's outputs blended in as the next block (`mempool` true, `height` the next block's, `outputs` the mempool's), its search from the tip's answer, `price` the live price; without a mempool at the tip, the tip block's own. One snapshot: its parts never from two moments, `hash` the confirmed tip it was read at. Its `price` rests on payments made over several blocks, so after a sudden jump it can trail the exchanges by a few percent for 20 minutes or more. Not found before the oracle's first prices, nor until the chain is past height 508,000.
   *
   * Endpoint: `GET /api/oracle/live`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<OracleBlock>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<OracleBlock>>}
   */
  async getOracleLive({ signal, onValue, cache, memCache } = {}) {
    const path = `/api/oracle/live`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * The oracle at a block
   *
   * How Bitview's price oracle found the price at a confirmed block: the payments it counted, the prices it considered and the one it picked. Blocks after height 508,000 are served. The answer holds what it counted (the smoothed histogram of the payments of the block and the 11 before it, by amount on its log scale; the block's outputs as its filter judged them, each skipped one under the first rule that skips it), where it looked (every candidate bin in its window, 12 below the block before's answer to 11 above, with its score), what it found (the bin it picked and its price) and how well its stencil fits around that answer (every bin within 120 of it, with its score), with the stencil's 19 round-dollar amounts. Bins: 200 a decade, a bin `round(log10(sats) * 200)`; as where $100 lands, a bin is the price `10^(10 - bin / 200)` dollars. A settled block's never changes.
   *
   * Endpoint: `GET /api/oracle/blocks/{height}`
   *
   * @param {Height} height
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<OracleBlock>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<OracleBlock>>}
   */
  async getOracleBlock(height, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/oracle/blocks/${encodeURIComponent(height)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * The oracle's payments, 144 blocks at a time
   *
   * The payments behind the oracle's prices, for 144 blocks from `start`, counted by the bitcoin price each would imply if it were a round dollar amount. `start` is a multiple of 144 (any other is a bad request) from 508,032 on (earlier ones are out of range). For each block, its payments as the oracle filters them, each read as each of its 19 round-dollar amounts ($1 to $10,000) at its exact amount in sats, counted by the price each reading implies, in buckets a tenth of a bin wide (0.115% of price) over the block's search window: finer than the oracle's bins, the evidence behind its prices. The chunk at the tip holds its blocks so far, `hash` its last block's; a whole, settled chunk never changes.
   *
   * Endpoint: `GET /api/oracle/payments/{start}`
   *
   * @param {Height} start - The first block's height: a multiple of 144, from 508,032.
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: Frozen<OraclePayments>) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<Frozen<OraclePayments>>}
   */
  async getOraclePayments(start, { signal, onValue, cache, memCache } = {}) {
    const path = `/api/oracle/payments/${encodeURIComponent(start)}`;
    return this.getJson(path, { signal, onValue, cache, memCache });
  }

  /**
   * OpenAPI specification
   *
   * Full OpenAPI 3.1 specification for this API. Build tools from this document.
   *
   * Endpoint: `GET /openapi.json`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: *) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<*>}
   */
  async getOpenapi({ signal, onValue, cache, memCache } = {}) {
    const path = `/openapi.json`;
    return this.getJson(path, { signal, onValue, cache, memCache }, true);
  }

  /**
   * Compact API summary
   *
   * Compact custom summary of the OpenAPI specification for LLM reading: types instead of schemas, `returns` instead of responses, no examples; parameters keep their enum, default and bounds. Not valid OpenAPI: build tools from `GET /openapi.json`.
   *
   * Endpoint: `GET /api.json`
   * @param {object} [options]
   * @param {AbortSignal} [options.signal]
   * @param {(value: *) => void} [options.onValue]
   * @param {boolean} [options.cache]
   * @param {boolean} [options.memCache]
   * @returns {Promise<*>}
   */
  async getApi({ signal, onValue, cache, memCache } = {}) {
    const path = `/api.json`;
    return this.getJson(path, { signal, onValue, cache, memCache }, true);
  }

}

export { BitviewClient, BitviewError, addressPayloadHashPrefix };
