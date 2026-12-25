use std::{
    fs,
    path::{Path, PathBuf},
};

use bitview_error::{Error, Result};
use bitview_primitives::Version;
use fjall::{FORMAT_VERSION, Keyspace};

const MARKER: &str = "version";

/// Opens the keyspace and checks its version marker: a fresh keyspace gets one, an existing one
/// must match it. An unreadable marker, or data without one, is an error.
pub fn checked_open(
    path: &Path,
    name: &str,
    version: Version,
    open_keyspace: impl FnOnce() -> Result<Keyspace>,
) -> Result<Keyspace> {
    let (path, version) = (&folder(path, name), marked(version));
    fs::create_dir_all(path).map_err(|error| Error::from(error).opening_storage(path))?;

    let keyspace = open_keyspace()?;
    check_marker(path, version, &keyspace).map_err(|error| error.opening_storage(path))?;
    Ok(keyspace)
}

/// The marker's version of a store of that version: the database's format counts too.
fn marked(version: Version) -> Version {
    Version::new(u32::from(FORMAT_VERSION)) + version
}

fn folder(path: &Path, name: &str) -> PathBuf {
    path.join(format!("meta/{name}"))
}

/// Whether the store `name` in `path` is there and of that version. Opens nothing.
pub fn is_of_version(path: &Path, name: &str, version: Version) -> bool {
    Version::try_from(folder(path, name).join(MARKER).as_path()).is_ok_and(|found| found == marked(version))
}

fn check_marker(path: &Path, version: Version, keyspace: &Keyspace) -> Result<()> {
    let marker = path.join(MARKER);

    if !marker.try_exists()? {
        if !keyspace.is_empty()? {
            return Err(Error::MissingVersion {
                path: path.to_path_buf(),
            });
        }
        version.write(&marker)?;
        return Ok(());
    }

    let found = Version::try_from(marker.as_path())?;
    if found != version {
        return Err(Error::VersionMismatch {
            path: path.to_path_buf(),
            expected: usize::from(version),
            found: usize::from(found),
        });
    }

    Ok(())
}
