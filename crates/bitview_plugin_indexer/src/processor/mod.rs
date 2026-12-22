pub mod block;
pub mod buffer;
mod post_quantum;
pub mod rows;
pub mod transaction;
pub mod txin;
pub mod txout;

pub use buffer::BlockBuffers;

use bitview_primitives::{Height, ReadBlock};

use crate::{Lengths, Readers, Stores, Vecs};

pub struct BlockProcessor<'a> {
    pub block: &'a ReadBlock,
    pub height: Height,
    pub lengths: &'a mut Lengths,
    pub vecs: &'a mut Vecs,
    pub stores: &'a mut Stores,
    pub readers: &'a Readers,
}
