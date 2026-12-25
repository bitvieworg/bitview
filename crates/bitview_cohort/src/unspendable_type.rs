#[cfg(feature = "storage")]
use bitview_primitives::leads;
#[cfg(feature = "storage")]
use bitview_traversable::Traversable;

#[derive(Default, Clone, Debug)]
#[cfg_attr(feature = "storage", derive(Traversable), traversable(choice = "Kind of output"))]
pub struct UnspendableType<T> {
    /// Uses outputs of type `op_return`: `OP_RETURN` and then only pushes, Core's nulldata.
    #[cfg_attr(feature = "storage", traversable(lead = leads::OP_RETURN_OUTPUTS, choice = "OP_RETURN"))]
    pub op_return: T,
}
