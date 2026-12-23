/// Blocks from the tip a reorg may still replace: what depends only on older blocks is settled.
pub const SETTLED_DEPTH: u32 = 6;
/// Blocks of in-place state kept undoable: a reorg up to this deep rolls back in place, a
/// deeper one rebuilds the plugin that cannot.
pub const UNDO_DEPTH: u32 = 10;
const _: () = assert!(UNDO_DEPTH >= SETTLED_DEPTH, "a settled answer must never be undone");
