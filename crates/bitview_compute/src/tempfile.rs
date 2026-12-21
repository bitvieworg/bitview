use std::{
    fs::{self, File, OpenOptions},
    io,
    path::Path,
    process,
    sync::atomic::{AtomicU64, Ordering},
};

/// Creates an unlinked read-write temporary file in `dir`.
///
/// Unlinking right after creation ensures cancellation or process exit leaves no file behind;
/// the kernel keeps the inode alive until the returned `File` is dropped.
pub fn unlinked_tempfile_in(dir: &Path) -> io::Result<File> {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    let pid = process::id();
    loop {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(".tmp-{pid}-{id}"));
        match OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => {
                fs::remove_file(&path)?;
                return Ok(file);
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }
}
