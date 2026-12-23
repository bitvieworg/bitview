use std::{fs, io::ErrorKind, path::Path};

use bitview_error::{Error, IoAt, Result};
use derive_more::Deref;

const XOR_LEN: usize = 8;

#[derive(Debug, Default, Clone, Copy, Deref, PartialEq, Eq)]
pub struct XORBytes([u8; XOR_LEN]);

#[cfg(test)]
impl From<[u8; XOR_LEN]> for XORBytes {
    fn from(mask: [u8; XOR_LEN]) -> Self {
        Self(mask)
    }
}

impl XORBytes {
    /// Decodes `bytes`, read at `offset` of a block file, in place.
    pub(crate) fn decode(self, bytes: &mut [u8], offset: usize) {
        // The mask as one word, its low byte the one for `offset`. (As eight bytes it took twice as long.)
        let mask = u64::from_le_bytes(self.0).rotate_right(8 * (offset % XOR_LEN) as u32);
        // Nodes without `xor.dat` write their blocks plain.
        if mask == 0 {
            return;
        }
        let (chunks, rest) = bytes.as_chunks_mut::<XOR_LEN>();
        for chunk in chunks {
            *chunk = (u64::from_le_bytes(*chunk) ^ mask).to_le_bytes();
        }
        for (byte, mask) in rest.iter_mut().zip(mask.to_le_bytes()) {
            *byte ^= mask;
        }
    }

    /// The mask in `<dir>/xor.dat`: `None` when the file is missing, an error when it is
    /// unreadable or not `XOR_LEN` bytes long.
    pub fn read(dir: &Path) -> Result<Option<Self>> {
        let path = dir.join("xor.dat");
        let bytes = match fs::read(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            read => read.at(&path)?,
        };
        <[u8; XOR_LEN]>::try_from(bytes)
            .map(|mask| Some(Self(mask)))
            .map_err(|bytes| Error::WrongLength {
                expected: XOR_LEN,
                received: bytes.len(),
            })
    }
}
