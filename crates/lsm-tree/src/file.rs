// Copyright (c) 2024-present, fjall-rs
// This source code is licensed under both the Apache 2.0 and MIT License
// (found in the LICENSE-* files in the repository)

use std::{
    fs::File,
    io::{Error, ErrorKind, Result},
    os::fd::AsRawFd,
    slice,
};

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
        libc::fcntl(file.as_raw_fd(), libc::F_NOCACHE, 1);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = file;
}

/// Reads bytes from a file using `pread`.
pub fn read_exact(file: &File, offset: u64, size: usize) -> Result<Slice> {
    let fd = file.as_raw_fd();
    Slice::try_init(size, |buffer| {
        let mut read = 0usize;
        while read < size {
            let cur_offset = u64::try_from(read)
                .ok()
                .and_then(|r| offset.checked_add(r))
                .and_then(|pos| libc::off_t::try_from(pos).ok())
                .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "pread offset overflow"))?;
            // SAFETY: `buffer` has length `size` and `read < size`, so `add(read)` points to
            // `size - read` writable bytes in the allocation, and `fd` stays open for this call.
            let n = unsafe {
                libc::pread(
                    fd,
                    buffer.as_mut_ptr().add(read).cast::<libc::c_void>(),
                    size - read,
                    cur_offset,
                )
            };
            let Ok(n) = usize::try_from(n) else {
                let err = Error::last_os_error();
                if err.kind() == ErrorKind::Interrupted {
                    continue;
                }
                return Err(err);
            };
            if n == 0 {
                break;
            }
            read += n;
        }
        check_read(file, offset, size, read)?;
        // SAFETY: `check_read` verified `read == size`, so all `size` bytes were initialized.
        Ok(unsafe { slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), size) })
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
