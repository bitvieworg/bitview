use std::io::Write;

use crate::data_types::Number;
use crate::dyn_slices::DynNumberSlice;
use crate::errors::PcoResult;
use crate::metadata::format_version::FormatVersion;
use crate::wrapped::chunk_compressor::{ChunkCompressor, EncodeScratch};
use crate::ChunkConfig;

/// The top-level struct for compressing wrapped pco files.
///
/// The one requirement for a wrapping format is that it saves the count of
/// numbers in each page; this will be needed for decompression.
/// Otherwise, you may write anything else you like in your wrapping file!
#[derive(Clone, Debug, Default)]
pub struct FileCompressor {
  pub(crate) format_version: FormatVersion,
}

impl FileCompressor {
  /// Writes a short header to the destination.
  ///
  /// Will return an error if the provided `Write` errors.
  pub fn write_header<W: Write>(&self, dst: W) -> PcoResult<W> {
    self.format_version.write_to(dst)
  }

  /// Creates a `ChunkCompressor` that can be used to write chunk metadata
  /// and pages, reusing scratch buffers across chunks.
  pub fn chunk_compressor_with_scratch<T: Number>(
    &self,
    src: &[T],
    config: &ChunkConfig,
    scratch: &mut EncodeScratch,
  ) -> PcoResult<ChunkCompressor> {
    ChunkCompressor::new(DynNumberSlice::new(src), config, scratch)
  }
}
