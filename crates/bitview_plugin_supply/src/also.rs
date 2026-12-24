/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("burned_cumulative*", "This is the bitcoin certain to be lost forever: burned, destroyed or unspendable.\n\nWhat some sites call provably lost supply is far more bitcoin: it includes what was sent to addresses that no one is thought to hold a key for. Those aren't counted here, as nothing on the chain proves that no key exists."),
    ("unspendable_script_supply", "It is bitcoin lost by mistake: sent to broken or invalid scripts, so no one can ever spend it. Most of it is from one block of October 2011."),
    ("unmined_supply", "It says how many bitcoins are left, still to be mined or not yet mined. When the last bitcoin is mined, bitcoin will be fully mined: mining goes on, for the fees, but no new bitcoins come."),
    ("inflation_rate", "It is the yearly issuance: how fast the supply grows, or how much new supply a year brings. Bitcoin is inflationary, not deflationary, but each halving cuts the rate in half, down to zero after the last one."),
    ("velocity_btc", "It says how often a bitcoin changes hands in a year, on average."),
    ("market_cap_delta_24h_percent", "It is how much bitcoin's total value went up or down in a day."),
    ("market_cap_delta_1m", "It is how much bitcoin's total value went up or down in a month."),
    ("nvt", "People call it bitcoin's price-to-earnings (P/E) ratio: high when the network is expensive for what moves on it."),
    ("nvt_signal", "People use it to tell whether bitcoin is overvalued or undervalued for what moves on the network."),
];
