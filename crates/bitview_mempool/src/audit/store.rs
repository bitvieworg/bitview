use std::{ffi::OsString, fs, io, path::Path, sync::Arc};

use bitcoin::hashes::Hash;

use bitview_error::{Error, Result};
use bitview_exit::Exit;
use bitview_store::{ByteStore, open_database};
use bitview_primitives::{BlockHash, Version};
use rustc_hash::FxHashSet;
use tracing::warn;

use super::{Audit, Difference, Summary};

/// The daemon's sole audit writer, outside chain checkpoint and rollback ownership. The update
/// loop's own thread opens it and writes, between updates and holding no guard, so a stop parks it
/// there: returned as an error, it would be logged as a failed write and tried again.
pub struct AuditStore {
    reader: AuditReader,
    exit: Exit,
    /// The import folder's entries that could not be removed or renamed: warned about once, then
    /// left alone until a restart.
    stuck: FxHashSet<OsString>,
    /// Whether the last import failed, so a failure that lasts is warned about once.
    failing: bool,
}

/// The records by block hash: this server's own, and those taken from other servers' files.
#[derive(Clone)]
pub struct AuditReader {
    records: ByteStore<33>,
    observer: Arc<str>,
}

/// An audit read from a file, and the server that observed it.
pub struct ImportedAudit {
    pub observer: String,
    pub audit: Audit,
}

/// The kind of a summary's key, whose difference's is the next one. An imported summary's value
/// ends with its observer's name, and has a kind of its own so that an earlier release, which reads
/// only the first, still opens the store.
const OWN: u8 = 0;
const IMPORTED: u8 = 2;

fn key(kind: u8, hash: BlockHash) -> [u8; 33] {
    let mut key = [kind; 33];
    key[1..].copy_from_slice(&*hash);
    key
}

impl AuditStore {
    pub fn open(path: &Path, observer: String, exit: &Exit) -> Result<Self> {
        exit.park_if_shutting_down();
        let _guard = exit.lock();
        let records = ByteStore::import(&open_database(path)?, path, "audits", Version::ONE)?;
        let reader = AuditReader { records, observer: observer.into() };
        Ok(Self { reader, exit: exit.clone(), stuck: FxHashSet::default(), failing: false })
    }

    pub fn reader(&self) -> AuditReader { self.reader.clone() }

    /// Commits this server's own audit of a block; its first one stays.
    pub fn commit(&mut self, audit: &Audit) -> Result<()> {
        self.write(vec![(OWN, audit.summary, audit.summary.encode(), audit.difference.encode())]).map(|_| ())
    }

    /// Takes one file waiting in `dir`: commits the audits `read` finds in it that this server
    /// [lacks](AuditReader::lacks), then removes it, or, when `read` refused any of it, keeps it as
    /// `.<name>.refused`. A name starting with `.` is left alone: a file still being written, or
    /// one refused. Returns the summaries committed; a failure is warned about here, once while it
    /// lasts.
    pub fn import(&mut self, dir: &Path, read: impl Fn(&[u8]) -> (Vec<ImportedAudit>, Option<String>)) -> Vec<Summary> {
        let imported = self.try_import(dir, read);
        if let Err(error) = &imported && !self.failing {
            warn!(%error, dir = %dir.display(), "Block audits not imported");
        }
        self.failing = imported.is_err();
        imported.unwrap_or_default()
    }

    fn try_import(&mut self, dir: &Path, read: impl Fn(&[u8]) -> (Vec<ImportedAudit>, Option<String>)) -> Result<Vec<Summary>> {
        let entries = match fs::read_dir(dir) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            entries => entries?,
        };
        for entry in entries {
            let name = entry?.file_name();
            if name.as_encoded_bytes().starts_with(b".") || self.stuck.contains(&name) {
                continue;
            }
            let path = dir.join(&name);
            let (audits, refused) = match fs::read(&path) {
                Ok(bytes) => read(&bytes),
                Err(error) => (Vec::new(), Some(error.to_string())),
            };
            let committed = self.take(audits)?;
            let done = if let Some(reason) = refused {
                warn!(%reason, path = %path.display(), "Block audits refused; the file is kept as .<name>.refused");
                let mut kept = OsString::from(".");
                kept.push(&name);
                kept.push(".refused");
                fs::rename(&path, dir.join(kept))
            } else {
                fs::remove_file(&path)
            };
            if let Err(error) = done {
                warn!(%error, path = %path.display(), "Block audit file not cleared: left alone until a restart");
                self.stuck.insert(name);
            }
            return Ok(committed);
        }
        Ok(Vec::new())
    }

    /// Commits the audits of a file. This server's own, back from a file of its own, are its own.
    fn take(&mut self, audits: Vec<ImportedAudit>) -> Result<Vec<Summary>> {
        let records = audits.into_iter().map(|ImportedAudit { observer, audit }| {
            let kind = self.reader.kind(&observer);
            let summary = Summary { imported: kind == IMPORTED, ..audit.summary };
            let mut bytes = summary.encode();
            if summary.imported {
                bytes.extend(observer.as_bytes());
            }
            (kind, summary, bytes, audit.difference.encode())
        }).collect();
        self.write(records)
    }

    /// Commits, in one write, each record (its kind, summary, and both values) this server lacks:
    /// a block's first one stays. A pair is written whole, so its summary says whether it is held.
    /// Returns the summaries committed.
    fn write(&mut self, mut records: Vec<(u8, Summary, Vec<u8>, Vec<u8>)>) -> Result<Vec<Summary>> {
        // The store takes keys in order: kind by kind, each by hash.
        records.sort_by_key(|(kind, summary, ..)| key(*kind, summary.hash));
        records.dedup_by_key(|(kind, summary, ..)| key(*kind, summary.hash));
        let mut new = Vec::with_capacity(records.len());
        for record in records {
            if self.reader.lacks_kind(record.0, record.1.hash)? {
                new.push(record);
            }
        }
        if new.is_empty() {
            return Ok(Vec::new());
        }
        self.exit.park_if_shutting_down();
        let _guard = self.exit.lock();
        let committed = new.iter().map(|(_, summary, ..)| *summary).collect();
        let mut values: Vec<_> = new.into_iter().flat_map(|(kind, summary, encoded, difference)| {
            [(key(kind, summary.hash), encoded), (key(kind + 1, summary.hash), difference)]
        }).collect();
        values.sort_unstable_by_key(|(key, _)| *key);
        self.reader.records.ingest(values)?;
        Ok(committed)
    }
}

impl AuditReader {
    /// This server's name as an observer.
    pub fn observer(&self) -> &str { &self.observer }

    /// Servers without a URL are all `local`: nothing in a file tells one's from another's, so each
    /// takes it as its own.
    fn kind(&self, observer: &str) -> u8 {
        if *observer == *self.observer { OWN } else { IMPORTED }
    }

    /// Whether an audit of block `hash` by `observer` would be taken: this server's own if it
    /// holds no own one, another's if it holds none at all.
    pub fn lacks(&self, hash: BlockHash, observer: &str) -> Result<bool> {
        self.lacks_kind(self.kind(observer), hash)
    }

    fn lacks_kind(&self, kind: u8, hash: BlockHash) -> Result<bool> {
        Ok(self.records.get(&key(OWN, hash))?.is_none() && (kind == OWN || self.records.get(&key(kind, hash))?.is_none()))
    }

    /// The summary shown for block `hash`, this server's own before an imported one, and its
    /// observer.
    pub fn summary(&self, hash: BlockHash) -> Result<Option<(Summary, String)>> {
        if let Some(value) = self.records.get(&key(OWN, hash))? {
            return Ok(Some((Summary::decode(hash, &value, false)?, self.observer.to_string())));
        }
        self.records.get(&key(IMPORTED, hash))?.map(|value| imported(hash, &value)).transpose()
    }

    /// The difference stored with `summary`.
    pub fn difference(&self, summary: &Summary) -> Result<Option<Difference>> {
        let kind = if summary.imported { IMPORTED } else { OWN };
        self.records.get(&key(kind + 1, summary.hash))?.map(|value| Difference::decode(&value)).transpose()
    }

    /// Startup reads just summaries; permanent hash reads do not depend on this scan.
    pub fn summaries(&self) -> impl Iterator<Item = Result<Summary>> + use<> {
        self.records.prefix(&[OWN]).map(|row| {
            let (key, value) = row?;
            Summary::decode(block(&key), &value, false)
        }).chain(self.records.prefix(&[IMPORTED]).map(|row| {
            let (key, value) = row?;
            Ok(imported(block(&key), &value)?.0)
        }))
    }
}

fn block(key: &[u8; 33]) -> BlockHash {
    bitcoin::BlockHash::from_byte_array(key[1..].try_into().unwrap()).into()
}

fn imported(hash: BlockHash, value: &[u8]) -> Result<(Summary, String)> {
    let invalid = || Error::Internal("Invalid imported audit summary record");
    let (summary, observer) = value.split_at_checked(Summary::BYTES).ok_or_else(invalid)?;
    let observer = str::from_utf8(observer).map_err(|_| invalid())?;
    Ok((Summary::decode(hash, summary, true)?, observer.to_owned()))
}
