use vecdb::StorageMode;

use crate::Vecs;

pub trait HasPatoshi<M: StorageMode> {
    fn patoshi(&self) -> &Vecs<M>;
}
