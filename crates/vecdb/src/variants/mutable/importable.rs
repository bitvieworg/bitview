use std::collections::BTreeSet;

use super::MutableVec;
use crate::{
    Bytes, Error, ImportOptions, ImportableVec, RawStrategy, ReadWriteRawVec, Result, VecIndex,
    VecValue, log_reset,
};

impl<I, T, S> MutableVec<ReadWriteRawVec<I, T, S>>
where
    I: VecIndex,
    T: VecValue,
    S: RawStrategy<T>,
{
    pub(crate) fn import_strict_with(options: ImportOptions) -> Result<Self> {
        let holes = options
            .db
            .region(&Self::holes_region_name_with(options.name))
            .map(|region| {
                let reader = region.create_reader();
                let bytes = reader.read_all();
                if !bytes.len().is_multiple_of(size_of::<usize>()) {
                    return Err(Error::CorruptedRegion {
                        name: Self::holes_region_name_with(options.name),
                        region_len: bytes.len(),
                    });
                }
                bytes
                    .chunks(size_of::<usize>())
                    .map(usize::from_bytes)
                    .collect::<Result<BTreeSet<usize>>>()
            })
            .transpose()?;
        let has_stored_holes = holes.is_some();
        Ok(Self::from_parts(
            ReadWriteRawVec::import_strict_with(options)?,
            holes.unwrap_or_default(),
            has_stored_holes,
        ))
    }
}

impl<I, T, S> ImportableVec for MutableVec<ReadWriteRawVec<I, T, S>>
where
    I: VecIndex,
    T: VecValue,
    S: RawStrategy<T>,
{
    fn import_with(options: ImportOptions) -> Result<Self> {
        match Self::import_strict_with(options) {
            Err(error) if error.is_schema_mismatch() => {
                let holes_region = Self::holes_region_name_with(options.name);
                log_reset(
                    options.db,
                    &error,
                    format_args!(
                        "{}: discarding holes region {holes_region} ({} bytes)",
                        options.name,
                        options
                            .db
                            .region(&holes_region)
                            .map_or(0, |region| region.meta().byte_len())
                    ),
                );
                options.db.remove_region_if_exists(&holes_region)?;
                Ok(Self::from_parts(
                    ReadWriteRawVec::import_with(options)?,
                    BTreeSet::new(),
                    false,
                ))
            }
            result => result,
        }
    }
}
