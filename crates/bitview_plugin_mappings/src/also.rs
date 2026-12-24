/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("halving_epoch", "It says how many halvings there have been, and which one bitcoin is on. The halving schedule is fixed in blocks, one every 210,000, about four years.\n\nWhere the value goes up are the dates of past halvings."),
    ("date", "It is the day, month or year a row stands for."),
    ("p2wpkh_address", "These addresses start with bc1q: native SegWit, what most wallets give today."),
    ("p2wsh_address", "These longer addresses also start with bc1q, and are often multisig."),
    ("p2sh_address", "These addresses start with 3; many are multisig or older SegWit wallets."),
    ("p2pkh_address", "These addresses start with 1: the legacy kind, bitcoin's first address format."),
];
