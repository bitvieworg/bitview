/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("difficulty", "It tells how hard it is to mine bitcoin."),
    ("difficulty_adjustment", "It tells how much harder or easier mining got at the last difficulty adjustment, or retarget. That is its value just after one; between two, it still compares with 2,016 blocks before."),
    ("blocks_to_retarget", "It says how many blocks are left until the difficulty changes."),
    ("days_to_retarget", "It says when the next difficulty adjustment is, and how many days are left until the difficulty changes next."),
    ("days_to_halving", "This is the halving countdown: when the next halving is and how long is left until it. Its exact date isn't known before, as blocks come a little faster or slower than every ten minutes."),
    ("blocks_to_halving", "This is how many blocks are left until the next halving, which comes every 210,000 blocks."),
    ("block_interval", "This is the block time: how long blocks take to be mined, or how often they come, ten minutes on average by design.\n\nThe highest and the lowest of these values are the longest and the shortest time between two blocks."),
    ("block_interval_avg_24h", "This is the average block time of the day: how long it takes to mine a block today."),
    ("block_count_sum_24h", "These are the blocks mined per day: how many are found, 144 when they come every ten minutes."),
    ("block_count_cumulative", "This is the number of blocks: how many blocks there are, or how long the chain is. The block height is one less, as the first block is block 0."),
    ("block_size_cumulative", "This running total is the blockchain size: how big the blockchain, bitcoin's ledger, is, the bytes of every block so far. A full node needs that much disk space for the blocks, and more for its own indexes."),
    ("block_fullness", "It says how full blocks are, in percent."),
    ("difficulty_hashrate", "It is the hash rate at which blocks would come every ten minutes."),
];
