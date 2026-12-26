/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("age_*_supply_share", "The supply shares of all the age ranges together are the HODL waves."),
    ("age_*_capital_share", "The capital shares of all the age ranges together are the realized cap HODL waves, also called RHODL waves."),
    ("age_*_transfer_volume*", "Other sites' spent volume age bands (SVAB) split volume by age too, as shares of the total and often leaving out change, the bitcoin that comes back to its sender."),
    ("age_*_spent_utxo_count*", "Other sites' spent output age bands (SOAB) show these counts as shares of all spent outputs, or show the bitcoin in those outputs instead."),
    ("age_1y_to_18m_supply", "It is bitcoin that hasn't moved in a year, but has in the last 18 months.\n\nAll old coins held over a year are `age_over_1y_supply`."),
    ("age_5y_to_6y_supply", "It is bitcoin that hasn't moved in five years, but has in the last six.\n\nAll coins held over five years are `age_over_5y_supply`."),
    ("age_10y_to_12y_supply", "It is bitcoin that hasn't moved in ten years, but has in the last twelve: ancient coins, some of them sleeping or lost.\n\nAll coins untouched for over ten years are `age_over_10y_supply`."),
    ("age_over_15y_transfer_volume*", "Bitcoin that moves after lying unmoved for 15 years or more is also called revived supply."),
    ("age_over_1y_realized_profit*", "This is the profit taken after holding for at least a year, or long-term gains, if every coin spent was sold."),
    ("age_over_1y_realized_loss*", "This is the loss taken after holding for at least a year, or long-term losses, if every coin spent was sold."),
    ("received_unspent_after_*_share", "Together they are the survival curve of bitcoin: how long it is held before it moves."),
    ("rhodl_ratio", "High when much of the money is in coins bought within the week, which past cycle tops had in common; low near past bottoms."),
];
