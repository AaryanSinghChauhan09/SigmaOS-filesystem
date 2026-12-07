// SPDX-License-Identifier: GPL-3.0-or-later
//! Persistent [`JournalStore`]: append-only file backing for [`Journal`].
//!
//! Writes are append-only (`O_APPEND`); a commit flushes to disk so a crash
//! can only lose the uncommitted tail — which replay discards.

use crate::journal::{decode_record, JournalError, JournalRecord};
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Store failures.
#[derive(Debug)]
pub enum StoreError {
    /// Underlying I/O failure.
    Io(io::Error),
    /// Journal record decode failure.
    Journal(JournalError),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "journal store io: {e}"),
            Self::Journal(e) => write!(f, "journal decode: {e}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<JournalError> for StoreError {
    fn from(e: JournalError) -> Self {
        Self::Journal(e)
    }
}

/// Append-only journal file.
pub struct JournalStore {
    path: PathBuf,
    file: File,
}

impl JournalStore {
    /// Open (creating if needed) the journal at `path`.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let file = OpenOptions::new()
            .read(true)
            .append(true)
            .create(true)
            .open(&path)?;
        Ok(Self { path, file })
    }

    /// Journal file path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append encoded bytes and flush to disk (commit point).
    pub fn append(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.file.write_all(bytes)?;
        self.file.flush()?;
        Ok(())
    }

    /// Read the entire journal file.
    pub fn read_all(&mut self) -> io::Result<Vec<u8>> {
        self.file.seek(SeekFrom::Start(0))?;
        let mut buf = Vec::new();
        self.file.read_to_end(&mut buf)?;
        self.file.seek(SeekFrom::End(0))?;
        Ok(buf)
    }

    /// Decode every well-formed record; stops at the first torn/corrupt
    /// record (treated as uncommitted tail). Hard errors propagate.
    pub fn records(&mut self) -> Result<Vec<JournalRecord>, StoreError> {
        let buf = self.read_all()?;
        let mut out = Vec::new();
        let mut pos = 0usize;
        while pos < buf.len() {
            match decode_record(&buf[pos..]) {
                Ok((rec, used)) => {
                    out.push(rec);
                    pos += used;
                }
                Err(JournalError::Truncated) | Err(JournalError::ChecksumMismatch) => break,
                Err(e) => return Err(e.into()),
            }
        }
        Ok(out)
    }

    /// Truncate the journal to zero bytes (after successful checkpoint).
    pub fn reset(&mut self) -> io::Result<()> {
        self.file.set_len(0)?;
        self.file.seek(SeekFrom::Start(0))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::{encode_record, JournalRecord, RECORD_MAGIC};
    use crate::ops::{FsOp, OpPayload};

    fn rec(txn: u64, commit: bool) -> JournalRecord {
        JournalRecord {
            txn,
            op: FsOp {
                op: OpPayload::Unlink {
                    path: format!("/f{txn}").into(),
                },
            },
            commit,
        }
    }

    #[test]
    fn append_and_read_roundtrip() {
        let dir = std::env::temp_dir().join(format!("fsj-{}", std::process::id()));
        let p = dir.join("journal.bin");
        let mut s = JournalStore::open(&p).unwrap();
        let bytes: Vec<u8> = (0..3)
            .flat_map(|t| encode_record(&rec(t, t == 2)))
            .collect();
        s.append(&bytes).unwrap();
        let recs = s.records().unwrap();
        assert_eq!(recs.len(), 3);
        assert!(recs[2].commit);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn torn_tail_stops_decode() {
        let dir = std::env::temp_dir().join(format!("fsj2-{}", std::process::id()));
        let p = dir.join("j.bin");
        let mut s = JournalStore::open(&p).unwrap();
        let good = encode_record(&rec(0, true));
        let mut bytes = good.clone();
        let partial = encode_record(&rec(1, false));
        bytes.extend_from_slice(&partial[..partial.len() - 5]);
        s.append(&bytes).unwrap();
        let recs = s.records().unwrap();
        assert_eq!(recs.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn magic_header_written_by_encoder() {
        let b = encode_record(&rec(0, true));
        assert_eq!(&b[..4], &RECORD_MAGIC.to_le_bytes());
    }
}
