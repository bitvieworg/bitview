/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("top_*_pools_block_count", "The hashrate distribution, each pool's own share, is in the `pool_<name>_block_share_1m` series."),
    ("top_pool", "This is the largest mining pool of the day, the biggest by blocks: who mines the most bitcoin."),
    ("block_pool", "It says who mined a block."),
    ("top_3_pools_block_count", "People ask it to see how centralized mining is."),
    ("stratum_v2_tagged_block_count", "It shows how far Stratum V2 (SV2), the newer protocol between pools and miners, is used."),
];
