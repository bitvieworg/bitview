/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("circulating_supply", "This is bitcoin's total supply: how many bitcoins exist, or are in circulation, out of the 21 million there will ever be. All that have been mined are in it, but for the few that can never be spent."),
    ("utxo_count", "It says how many UTXOs there are: the size of the UTXO set.\n\nThe block space it would take to spend, move or consolidate the whole UTXO set, every coin of it, in full blocks and with inputs of the usual size: `last((p2pkh_utxo_count * 148 + p2wpkh_utxo_count * 68 + p2sh_utxo_count * 91 + p2wsh_utxo_count * 105) + (p2tr_utxo_count * 57.5 + p2ms_utxo_count * 115 + p2pk_utxo_count * 114 + p2a_utxo_count * 41)) / 1000000`."),
];
