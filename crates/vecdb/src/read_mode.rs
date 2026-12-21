use crate::{Error, Result};

/// Whether a read may wait for a lock or the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadMode {
    Blocking,
    /// Never waits, so an async worker can run it: errs with [`Error::WouldBlock`] instead.
    Resident,
}

impl ReadMode {
    /// Errs in [`Self::Resident`] unless `ready` says that what follows won't wait.
    #[inline]
    pub fn ready(self, ready: impl FnOnce() -> bool) -> Result<()> {
        if self == Self::Resident && !ready() {
            return Err(Error::WouldBlock);
        }
        Ok(())
    }
}
