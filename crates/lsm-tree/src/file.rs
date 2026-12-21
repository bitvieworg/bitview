// Copyright (c) 2024-present, fjall-rs
// This source code is licensed under both the Apache 2.0 and MIT License
// (found in the LICENSE-* files in the repository)

use std::{
    fs::File,
    io::{Error, ErrorKind, Result},
};

use rustix::io::pread;

use crate::{FORMAT_VERSION, Slice};

pub const MAGIC_BYTES: [u8; 4] = [b'L', b'S', b'M', FORMAT_VERSION];

pub const TABLES_FOLDER: &str = "tables";
pub const CURRENT_VERSION_FILE: &str = "current";

/// Marks `file` so sequential I/O bypasses the OS page cache on macOS without
/// evicting hot lookup blocks. No-op on other platforms.
pub fn set_nocache(file: &File) {
    #[cfg(target_os = "macos")]
    // SAFETY: `F_NOCACHE` is an advisory flag on an open file descriptor; failure only leaves
    // OS caching enabled.
    unsafe {
        libc::fcntl(std::os::fd::AsRawFd::as_raw_fd(file), libc::F_NOCACHE, 1);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = file;
}

/// Reads bytes from a file using `pread`.
pub fn read_exact(file: &File, offset: u64, size: usize) -> Result<Slice> {
    Slice::try_init(size, |buffer| {
        let (initialized, _) = pread(file, buffer, offset)?;
        check_read(file, offset, size, initialized.len())?;
        Ok(initialized)
    })
}

fn check_read(file: &File, offset: u64, size: usize, bytes_read: usize) -> Result<()> {
    if bytes_read != size {
        return Err(Error::new(
            ErrorKind::UnexpectedEof,
            format!(
                "read_exact({bytes_read}) at {offset} did not read enough bytes {size}; file has length {}",
                file.metadata()?.len()
            ),
        ));
    }
    Ok(())
}
