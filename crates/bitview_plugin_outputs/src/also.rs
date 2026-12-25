/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("spending_txin_height", "It tells when a coin was spent, and whether it still hasn't been."),
    ("output_count", "Each transaction pays one or more: the recipient, and often the sender's own change."),
];
