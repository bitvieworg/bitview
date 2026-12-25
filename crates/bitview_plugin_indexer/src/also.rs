/// What people call its series or ask of them (see [`Plugin::also`](bitview_plugin::Plugin::also)).
pub const ALSO: &[(&str, &str)] = &[
    ("block_size", "It tells how big a block is; a million bytes is a megabyte."),
    ("inscription_tx_count", "Ordinals inscriptions carry images and text, among them bitcoin's NFTs and BRC-20 tokens."),
    ("timestamp", "It says when a block was mined: its date and time."),
    ("blockhash", "This is the block's ID, which starts with a row of zeros."),
    ("txid", "It is what a wallet or an explorer shows as the transaction hash, to look a payment up."),
    ("output_value", "It is the amount sent to one output."),
    ("input_value", "It is the amount one input brings to a transaction."),
    ("output_type", "It says what type of address was paid: legacy, SegWit or Taproot."),
    ("post_quantum_script_tx_count", "It tells whether people have begun to use quantum-resistant, or quantum-proof, addresses on bitcoin."),
    ("op_return_tx_count", "It counts the transactions that store data on the blockchain: messages, text, tokens or, to some, spam."),
    ("rbf_signaling_tx_count", "These say that they may be replaced by one that pays more, to speed up a stuck payment."),
    ("block_weight", "It is how blocks have been measured since SegWit: a full block weighs 4 million."),
    ("p2tr_tx_count", "It says how many transactions use Taproot."),
    ("segwit_tx_count", "It says how many transactions use SegWit."),
];
