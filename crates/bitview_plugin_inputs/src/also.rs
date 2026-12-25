/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("p2tr_input_tx_share_*", "Also called Taproot adoption."),
    ("spent_txout_height", "It tells when a spent coin was last received."),
    ("input_count", "Each transaction spends one or more."),
];
