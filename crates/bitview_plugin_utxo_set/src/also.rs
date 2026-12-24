/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("circulating_supply", "This is bitcoin's total supply: how many bitcoins exist, or are in circulation, out of the 21 million there will ever be. All that have been mined are in it, but for the few that can never be spent."),
    ("utxo_count", "It says how many UTXOs there are: the size of the UTXO set."),
];
