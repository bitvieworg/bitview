use vecdb::StorageMode;

use crate::Vecs;

pub trait HasHolders<M: StorageMode> {
    fn holders(&self) -> &Vecs<M>;
}
