use bitview_primitives::{BlockHash, tag_hash};

/// Identity and provenance of one resolved representation.
#[derive(Debug, Clone, Copy)]
pub enum RepresentationId {
    Content(u64),
    Block(BlockHash),
}

impl RepresentationId {
    /// Identify a representation by its exact serialized bytes.
    pub fn content(bytes: &[u8]) -> Self {
        Self::Content(tag_hash(bytes))
    }

    /// `value` serialized once, to be shared, with its content identity.
    #[cfg(feature = "full-api")]
    pub(crate) fn json(value: &impl serde::Serialize) -> (std::sync::Arc<[u8]>, Self) {
        let bytes = serde_json::to_vec(value).expect("published values serialize");
        let identity = Self::content(&bytes);
        (bytes.into(), identity)
    }
}
