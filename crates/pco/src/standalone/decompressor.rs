use crate::bit_reader::{BitReader, BitReaderBuilder};
use crate::constants::{Bitlen, OVERSHOOT_PADDING};
use crate::data_types::{Number, NumberType};
use crate::dyn_slices::DynNumberSliceMut;
use crate::errors::{PcoError, PcoResult};
use crate::progress::Progress;
use crate::standalone::constants::*;
use crate::wrapped;

unsafe fn read_varint(reader: &mut BitReader) -> PcoResult<u64> {
  let power = 1 + reader.read_uint::<Bitlen>(BITS_TO_ENCODE_VARINT_POWER);
  let res = reader.read_uint(power);
  reader.drain_empty_byte("standalone size hint")?;
  Ok(res)
}

/// Top-level entry point for decompressing standalone .pco files.
#[derive(Clone, Debug)]
pub struct FileDecompressor {
  inner: wrapped::FileDecompressor,
}

/// The outcome of starting a new chunk of a standalone file.
#[allow(clippy::large_enum_variant)]
pub enum DecompressorItem<'a, T: Number> {
  /// We get a `ChunkDecompressor` when there is another chunk as evidenced
  /// by the number type byte.
  Chunk(ChunkDecompressor<'a, T>),
  /// We are at the end of the pco data if we encounter a null byte instead of
  /// a number type byte.
  EndOfData(&'a [u8]),
}

impl FileDecompressor {
  /// Reads a short header and returns a `FileDecompressor` and the
  /// remaining input.
  ///
  /// Will return an error if any corruptions or insufficient data are found.
  pub fn new(src: &[u8]) -> PcoResult<(Self, &[u8])> {
    let mut reader_builder = BitReaderBuilder::new(src);
    // Do this part first so we check for insufficient data before returning a
    // confusing corruption error.
    let header = reader_builder.with_reader(MAGIC_HEADER.len(), |reader| {
      Ok(reader.read_aligned_bytes(MAGIC_HEADER.len())?.to_vec())
    })?;
    if header != MAGIC_HEADER {
      return Err(PcoError::corruption(format!(
        "magic header does not match {:?}; instead found {:?}",
        MAGIC_HEADER, header,
      )));
    }

    reader_builder.with_reader(STANDALONE_HEADER_PADDING, |reader| unsafe {
      let standalone_version = reader.read_usize(BITS_TO_ENCODE_STANDALONE_VERSION);
      reader.check_in_bounds()?;
      if standalone_version != CURRENT_STANDALONE_VERSION {
        return Err(PcoError::corruption(format!(
          "unsupported standalone version {} (expected {})",
          standalone_version, CURRENT_STANDALONE_VERSION,
        )));
      }
      let _ = reader.read_aligned_bytes(1)?;
      let _ = read_varint(reader)?;
      Ok(())
    })?;

    let (inner, rest) = wrapped::FileDecompressor::new(reader_builder.into_inner())?;
    Ok((Self { inner }, rest))
  }

  // returns (n_if_not_terminated, rest)
  fn chunk_preamble(src: &[u8], expected_type_byte: u8) -> PcoResult<(Option<usize>, &[u8])> {
    let mut reader_builder = BitReaderBuilder::new(src);
    let type_or_termination_byte = reader_builder.with_reader(1, |reader| {
      Ok(reader.read_aligned_bytes(1)?[0])
    })?;
    if type_or_termination_byte == MAGIC_TERMINATION_BYTE {
      return Ok((None, reader_builder.into_inner()));
    }

    if type_or_termination_byte != expected_type_byte {
      // This is most likely user error, but since we can't be certain
      // of that, we call it a corruption.
      return Err(PcoError::corruption(format!(
        "requested chunk decompression with {:?} does not match chunk's number type of {:?}",
        NumberType::from_descriminant(expected_type_byte),
        type_or_termination_byte,
      )));
    }

    let n = reader_builder.with_reader(
      BITS_TO_ENCODE_N_ENTRIES as usize + OVERSHOOT_PADDING,
      |reader| unsafe { Ok(reader.read_usize(BITS_TO_ENCODE_N_ENTRIES) + 1) },
    )?;
    Ok((Some(n), reader_builder.into_inner()))
  }

  /// Reads a chunk's metadata and returns either a `ChunkDecompressor` or
  /// the rest of the source if at the end of the pco file.
  ///
  /// Will return an error if corruptions or insufficient
  /// data are found.
  pub fn chunk_decompressor<'a, T: Number>(
    &self,
    src: &'a [u8],
  ) -> PcoResult<DecompressorItem<'a, T>> {
    let (maybe_n, src) = Self::chunk_preamble(src, T::NUMBER_TYPE_BYTE)?;
    let Some(n) = maybe_n else {
      return Ok(DecompressorItem::EndOfData(src));
    };

    let (inner_cd, src) = self.inner.chunk_decompressor::<T>(src)?;
    let inner_pd = wrapped::PageDecompressorState::new(src, &inner_cd.inner, n)?;

    let res = ChunkDecompressor {
      inner_cd,
      page_state: inner_pd,
    };
    Ok(DecompressorItem::Chunk(res))
  }
}

/// Holds metadata about a chunk and supports decompression.
pub struct ChunkDecompressor<'a, T: Number> {
  inner_cd: wrapped::ChunkDecompressor<T>,
  page_state: wrapped::PageDecompressorState<'a>,
}

impl<'a, T: Number> ChunkDecompressor<'a, T> {
  /// Returns the count of numbers not yet read from the chunk.
  pub(crate) fn n_remaining(&self) -> usize {
    self.page_state.n_remaining()
  }

  /// Reads the next decompressed numbers into the destination, returning
  /// progress into the chunk and advancing along the compressed data.
  ///
  /// Will return an error if corruptions or insufficient data are found.
  ///
  /// `dst` must have length either a multiple of 256 or be at least the count
  /// of numbers remaining in the chunk.
  pub fn read(&mut self, dst: &mut [T]) -> PcoResult<Progress> {
    self.page_state.read(
      &mut self.inner_cd.inner,
      DynNumberSliceMut::from_initialized(dst),
    )
  }

  /// Returns the rest of the compressed data source.
  pub fn into_src(self) -> &'a [u8] {
    self.page_state.into_src()
  }
}
