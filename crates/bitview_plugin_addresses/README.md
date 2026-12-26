# Addresses

Owns address records and the address metrics, members first: every address type together
at the root, each type under `types` (P2PK one type; P2A, one fixed script, is not an
address type), each balance band under `balances`. A member holds funded, empty, total and
new counts, activity, the average balance, reuse, respending and exposure, each predicate with
its outputs, inputs and active addresses; a band holds its address count, supply, unspent
outputs, transfer volume, realized cap and profit/loss, and its exposed addresses and supply.
A member also splits its exposed supply by the calendar year its addresses last signed, from a
height each funded record keeps. The root alone holds the exposed supply's flows, where they land
included, and by first funding year its part at addresses that never spent. It also ranks the
exposed addresses by balance, in bins 1/64 of a decade wide saved with the bands' caps: what the
largest 1 to 1M hold and how few hold half, the addresses in the bin a rank falls in counting at
its average; and it splits what addresses spent between exposed ones and hidden ones, which the
spend exposes.
Each member also tracks the supply its addresses hold and the outputs and inputs they move,
its shares' and average balance's denominators. Computation reads the indexer, mappings,
input values and prices; the root's lazy shares also read UTXO Set's supply and Age's capital.
`ComputePlugin::compute_state()` resumes or rolls back the plugin's database and state.

A block is applied in the chain's order: transaction by transaction, each one's inputs before its
outputs. An input counts by what its address held, and had done, just before the transaction that
spends it, whichever of the transaction's inputs it is: that gives its band, and whether it comes
from a reused, respent or exposed address. An output counts as reused, respent or exposed by what
its address had done just before it: what a hashed address's first spending transaction and later
ones pay it arrives exposed, the change back from that spend included. New, reactivated and empty
addresses, and those meeting a condition, compare where an address stood when the block began with
where it ends: one that spends everything and is paid again in the block, its own change included,
was never empty.

The genesis output, which Bitcoin Core never adds to the UTXO set, is in no supply or count here;
only the address API (`Query::addr`) adds it back to its address, as explorers do.

Where the exposed coins go is read in the same order, over each batch of blocks once its
receipts and spends are applied. A spend leaves an exposed address when the address was exposed
before the spending transaction, and it lands on a hidden one when the paid address is hashed and
had not spent, in that transaction included: a chain of payments within a block counts at its
first step alone.

This plugin stores its records and scalar checkpoints in `addresses`.

The crate holds a second plugin, `Exposed`, with a folder of its own, `exposed`.
