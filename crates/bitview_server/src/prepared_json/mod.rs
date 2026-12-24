use std::{
    fs::{File, remove_file},
    io::{Result, Write},
    path::Path,
};

use axum::body::Bytes;
use bitview_primitives::tag_hash;
use memmap2::Mmap;

use crate::{
    answer::{Answer, Content, JSON},
    etag::Etag,
};

/// Server-lifetime JSON, named once by its bytes: `c{hash:x}`.
pub struct PreparedJson {
    bytes: Bytes,
    tag: Etag,
}

impl PreparedJson {
    pub fn new(value: impl serde::Serialize) -> Self {
        Self::from_bytes(Bytes::from(serde_json::to_vec(&value).unwrap()))
    }

    pub fn from_bytes(bytes: Bytes) -> Self {
        let tag = format!("c{:x}", tag_hash(&bytes)).into();
        Self { bytes, tag }
    }

    /// The same, its bytes in a file of `folder` in place of memory: for tens of MB that are rarely asked for, which the
    /// system then keeps in its cache while there is room. The file has no name, so it goes with the process.
    pub fn on_disk(self, folder: &Path) -> Result<Self> {
        let path = folder.join("prepared.json");
        let mut file = File::options().read(true).write(true).create(true).truncate(true).open(&path)?;
        remove_file(&path)?;
        file.write_all(&self.bytes)?;
        // SAFETY: without a name no other process opens it, and this one writes it no more.
        let bytes = Bytes::from_owner(unsafe { Mmap::map(&file)? });
        Ok(Self { bytes, ..self })
    }

    pub fn answer(&self) -> Answer {
        Answer::ready(self.tag.clone(), Content::new(JSON, self.bytes.clone())).settled(true)
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}
