use bitview_primitives::leads;

/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("mobile_cost_basis_by_coin_p*", "This is a mobile cost basis percentile."),
    ("*supply_delta_1m*", leads::NET_POSITION_CHANGE),
];
