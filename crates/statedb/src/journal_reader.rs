use crate::journal::Journal;
use std::io::Result;

/// A bounded, contiguous read window for one immutable published prefix.
pub(crate) struct JournalReader<'a> {
    journal: &'a Journal,
    end: usize,
    start: usize,
    index: Vec<u8>,
    records: Vec<usize>,
    bytes: Vec<u8>,
}
impl<'a> JournalReader<'a> {
    pub fn new(journal: &'a Journal, end: usize) -> Self {
        Self {
            journal,
            end,
            start: usize::MAX,
            index: Vec::new(),
            records: Vec::new(),
            bytes: Vec::new(),
        }
    }
    /// The record at `height` and its parent's (empty at genesis), from one read of the file.
    pub fn read(&mut self, height: usize) -> Result<(&[u8], &[u8])> {
        self.hold(height.saturating_sub(1), height)?;
        let parent = if height == 0 { &[] } else { self.held(height - 1) };
        Ok((parent, self.held(height)))
    }
    /// The record at `height` alone.
    pub fn record(&mut self, height: usize) -> Result<&[u8]> {
        self.hold(height, height)?;
        Ok(self.held(height))
    }
    /// Holds the records `first..=height`, and those after them that one read takes.
    fn hold(&mut self, first: usize, height: usize) -> Result<()> {
        if first < self.start || height - self.start >= self.records.len() {
            self.start = usize::MAX;
            self.journal.read_batch(
                first,
                self.end.min(height.saturating_add(128)),
                &mut self.index,
                &mut self.records,
                &mut self.bytes,
            )?;
            self.start = first;
        }
        Ok(())
    }
    fn held(&self, height: usize) -> &[u8] {
        let i = height - self.start;
        let start = if i == 0 { 0 } else { self.records[i - 1] };
        &self.bytes[start..self.records[i]]
    }
}
