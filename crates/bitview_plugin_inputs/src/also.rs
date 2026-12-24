/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("p2tr_input_tx_share_*", "Also called Taproot adoption."),
    ("spent_txout_height", "It tells when a spent coin was last received."),
    ("within_2016_blocks_spent_utxo_count", "It says how many inputs spend outputs of the last two weeks of blocks.\n\nWhat part of new inputs could be checked by remembering only recent blocks, and no old outputs: `sum(within_2016_blocks_spent_utxo_count) / sum(spent_utxo_count)`, or the same with 144 blocks, 6 or 1."),
    ("input_count", "Each transaction spends one or more."),
];
