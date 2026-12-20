use std::marker::PhantomData;

use super::super::inner::{COMPRESSED_PAGE_SIZE, CompressionStrategy};
use crate::{BytesVecValue, EncodedChunk, Format, Result};

/// Value stored in a [`crate::PackedVec`]: encodes one 8 KiB page of values into a compact
/// single-page byte payload and decodes at least `needed_len` values from the start of a page
/// without building any chunk header or entropy-coding tables.
pub trait PackedPageValue: BytesVecValue {
    fn encode_page(values: &[Self], out: &mut Vec<u8>) -> Result<()>;

    fn decode_page_prefix(
        body: &[u8],
        expected_len: usize,
        needed_len: usize,
        dst: &mut Vec<Self>,
    ) -> Result<()>;
}

#[derive(Debug, Clone, Copy)]
pub struct PackedStrategy<T>(PhantomData<T>);

impl_bytes_value_strategy!(PackedStrategy, PackedPageValue);

impl<T> CompressionStrategy<T> for PackedStrategy<T>
where
    T: PackedPageValue,
{
    type Encoder = ();
    type Decoder = ();

    const FORMAT: Format = Format::Packed;

    const MAX_UNCOMPRESSED_CHUNK_SIZE: usize = COMPRESSED_PAGE_SIZE;

    fn compress_chunk(
        _encoder: &mut Self::Encoder,
        values: &[T],
        _values_per_page: usize,
    ) -> Result<EncodedChunk> {
        let mut bytes = Vec::with_capacity(values.len() * 3);
        T::encode_page(values, &mut bytes)?;
        EncodedChunk::single_page(bytes)
    }

    fn reset_decoder(_decoder: &mut Self::Decoder, _header: &[u8]) -> Result<()> {
        Ok(())
    }

    #[inline]
    fn decompress_page_append(
        _decoder: &mut Self::Decoder,
        body: &[u8],
        expected_len: usize,
        needed_len: usize,
        dst: &mut Vec<T>,
    ) -> Result<()> {
        T::decode_page_prefix(body, expected_len, needed_len, dst)
    }
}
