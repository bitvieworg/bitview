/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("price", "It says how much a bitcoin is worth today: what it costs to buy, sells for or trades at. Other names for it are the bitcoin rate, quote or value.\n\nThe chart says what it was worth on any past date."),
    ("price_high", "This is bitcoin's highest price of the day: how high it went.\n\nBy month or year, it is the highest of those."),
    ("price_low", "This is bitcoin's lowest price of the day: how low it went.\n\nBy month or year, it is the lowest of those, the bottom of the period."),
    ("price_open", "This is the price bitcoin started the day at.\n\nBy month or year, it is the one it started those at."),
    ("price_close", "This is the price bitcoin ended the day at.\n\nBy month or year, it is the one it ended those at."),
    ("sats_per_dollar", "It says how much bitcoin $1 buys."),
    ("price_ohlc", "This is the candlestick chart of bitcoin: open, high, low and close."),
];
