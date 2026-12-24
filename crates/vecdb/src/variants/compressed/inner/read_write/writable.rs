use super::{super::CompressionStrategy, ReadWriteCompressedVec};

impl_read_write_storage!(ReadWriteCompressedVec, CompressionStrategy);
