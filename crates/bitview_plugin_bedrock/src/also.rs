/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("bedrock_plan_step", "It is the step of what Stack calls the smart plan: unlike plain DCA (buying a set amount at set times), the plan waits for low prices before it buys."),
    ("bedrock_plan_spend_share", "It is the share of the savings the Stack page's smart plan spends that day: unlike plain DCA (buying a set amount at set times), it waits for low prices."),
    ("bedrock_*_bottom_2018", "It is the 2018 bear market's low restated for each day: the price that would stand as low among Bedrock's floors that day."),
    ("bedrock_*_bottom_2022", "It is the 2022 bear market's low restated for each day: the price that would stand as low among Bedrock's floors that day."),
    ("bedrock_*_bottom_2026", "It is the low so far of the bear market whose first day under Bedrock's floors was in 2026, restated for each day."),
    ("price_close_ath", "It is the all-time high by daily close, the highest close ever."),
];
