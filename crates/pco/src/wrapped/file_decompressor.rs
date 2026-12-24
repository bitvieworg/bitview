use std::fmt::Debug;

use crate::bit_reader::BitReaderBuilder;
use crate::data_types::{LatentType, Number};
use crate::errors::PcoResult;
use crate::metadata::chunk::ChunkMeta;
use crate::metadata::format_version::FormatVersion;
use crate::wrapped::chunk_decompressor::ChunkDecompressor;

/// Top-level entry point for decompressing wrapped pco files.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct FileDecompressor {}

impl FileDecompressor {
  /// Reads a short header and returns a `FileDecompressor` and the remaining
  /// input.
  ///
  /// Will return an error if any corruptions or insufficient data are found.
  pub fn new(src: &[u8]) -> PcoResult<(Self, &[u8])> {
    let mut reader_builder = BitReaderBuilder::new(src);
    reader_builder.with_reader(
      FormatVersion::MAX_ENCODED_SIZE,
      FormatVersion::read_from,
    )?;
    Ok((Self {}, reader_builder.into_inner()))
  }

  /// Reads a chunk's metadata and returns a `ChunkDecompressor` and the
  /// remaining input.
  ///
  /// Will return an error if corruptions or insufficient data are found.
  pub fn chunk_decompressor<'a, T: Number>(
    &self,
    src: &'a [u8],
  ) -> PcoResult<(ChunkDecompressor<T>, &'a [u8])> {
    let latent_type = LatentType::new::<T::L>();
    let (chunk_meta, rest) = ChunkMeta::read_from(src, latent_type)?;
    let cd = ChunkDecompressor::new(chunk_meta)?;
    Ok((cd, rest))
  }

  /// Reads a chunk's metadata and reuses `cd`'s buffers in place, returning
  /// the remaining input.
  ///
  /// Will return an error if any corruptions or insufficient data are found.
  pub fn reset_chunk_decompressor<'a, T: Number>(
    &self,
    src: &'a [u8],
    cd: &mut ChunkDecompressor<T>,
  ) -> PcoResult<&'a [u8]> {
    let latent_type = LatentType::new::<T::L>();
    let (chunk_meta, rest) = ChunkMeta::read_from(src, latent_type)?;
    cd.reset(chunk_meta)?;
    Ok(rest)
  }
}
