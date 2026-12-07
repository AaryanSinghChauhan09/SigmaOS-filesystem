// SPDX-License-Identifier: GPL-3.0-or-later
//! Journal record encoding/decoding and the append-only `Journal`.
//!
//! On-disk record layout (all integers little-endian):
//!
//! ```text
//! magic   u32  = 0x4A52_4E4C ("JRNL")
//! txn     u64  transaction id
//! kind    u8   operation tag (see OpPayload::kind_tag)
//! flags   u8   bit0 = commit record
//! len     u32  payload length
//! crc     u32  CRC-32 of (txn..payload) bytes
//! payload [u8; len]
//! ```

use crate::crc32::crc32;
use crate::ops::{FsOp, OpPayload};
use std::fmt;
use std::path::PathBuf;

/// Record magic.
pub const RECORD_MAGIC: u32 = 0x4A52_4E4C;
/// Fixed header size: magic+txn+kind+flags+len+crc.
pub const HEADER_LEN: usize = 4 + 8 + 1 + 1 + 4 + 4;

/// Transaction identifier.
pub type TxnId = u64;

/// Operation kind tag mirrored from [`OpPayload`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    /// Create.
    Create,
    /// Unlink.
    Unlink,
    /// Rename.
    Rename,
    /// Write.
    Write,
    /// SetMeta.
    SetMeta,
}

impl OpKind {
    fn from_tag(tag: u8) -> Option<Self> {
        Some(match tag {
            1 => Self::Create,
            2 => Self::Unlink,
            3 => Self::Rename,
            4 => Self::Write,
            5 => Self::SetMeta,
            _ => return None,
        })
    }
}

/// One journaled record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalRecord {
    /// Transaction this record belongs to.
    pub txn: TxnId,
    /// The filesystem operation.
    pub op: FsOp,
    /// Whether this record commits its transaction.
    pub commit: bool,
}

/// Journal encoding/decoding errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalError {
    /// Buffer too short for a header.
    Truncated,
    /// Bad record magic.
    BadMagic(u32),
    /// Payload length exceeds remaining buffer.
    LengthOverflow,
    /// CRC-32 mismatch — torn or corrupted record.
    ChecksumMismatch,
    /// Unknown operation tag.
    UnknownOpKind(u8),
    /// Malformed payload body.
    BadPayload(String),
}

impl fmt::Display for JournalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => write!(f, "journal record truncated"),
            Self::BadMagic(m) => write!(f, "bad journal record magic: {m:#x}"),
            Self::LengthOverflow => write!(f, "journal record length overflows buffer"),
            Self::ChecksumMismatch => write!(f, "journal record checksum mismatch"),
            Self::UnknownOpKind(k) => write!(f, "unknown journal op kind: {k}"),
            Self::BadPayload(e) => write!(f, "malformed journal payload: {e}"),
        }
    }
}

impl std::error::Error for JournalError {}

/// Encode a record to its on-disk byte form.
pub fn encode_record(rec: &JournalRecord) -> Vec<u8> {
    let payload = encode_payload(&rec.op.op);
    let kind = rec.op.op.kind_tag();
    let flags: u8 = if rec.commit { 1 } else { 0 };
    let mut out = Vec::with_capacity(HEADER_LEN + payload.len());
    out.extend_from_slice(&RECORD_MAGIC.to_le_bytes());
    out.extend_from_slice(&rec.txn.to_le_bytes());
    out.push(kind);
    out.push(flags);
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    // CRC covers txn|kind|flags|len|payload.
    let mut crc_data = Vec::with_capacity(8 + 2 + 4 + payload.len());
    crc_data.extend_from_slice(&rec.txn.to_le_bytes());
    crc_data.push(kind);
    crc_data.push(flags);
    crc_data.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    crc_data.extend_from_slice(&payload);
    let crc = crc32(&crc_data);
    out.extend_from_slice(&crc.to_le_bytes());
    out.extend_from_slice(&payload);
    out
}

/// Decode one record from the front of `buf`.
///
/// Returns `(record, bytes_consumed)`. On `Truncated` the caller should stop
/// (torn tail); other errors are hard failures.
pub fn decode_record(buf: &[u8]) -> Result<(JournalRecord, usize), JournalError> {
    if buf.len() < HEADER_LEN {
        return Err(JournalError::Truncated);
    }
    let magic = u32::from_le_bytes(buf[0..4].try_into().unwrap());
    if magic != RECORD_MAGIC {
        return Err(JournalError::BadMagic(magic));
    }
    let txn = u64::from_le_bytes(buf[4..12].try_into().unwrap());
    let kind = buf[12];
    let flags = buf[13];
    let len = u32::from_le_bytes(buf[14..18].try_into().unwrap()) as usize;
    let want = HEADER_LEN + len;
    if buf.len() < want {
        return Err(JournalError::Truncated);
    }
    let payload = &buf[HEADER_LEN..want];
    // Verify CRC over txn|kind|flags|len|payload.
    let mut crc_data = Vec::with_capacity(8 + 2 + 4 + len);
    crc_data.extend_from_slice(&txn.to_le_bytes());
    crc_data.push(kind);
    crc_data.push(flags);
    crc_data.extend_from_slice(&(len as u32).to_le_bytes());
    crc_data.extend_from_slice(payload);
    let expect = u32::from_le_bytes(buf[18..22].try_into().unwrap());
    if crc32(&crc_data) != expect {
        return Err(JournalError::ChecksumMismatch);
    }
    let kind_enum = OpKind::from_tag(kind).ok_or(JournalError::UnknownOpKind(kind))?;
    let op = decode_payload(kind_enum, payload)?;
    Ok((
        JournalRecord {
            txn,
            op,
            commit: flags & 1 != 0,
        },
        want,
    ))
}

fn push_path(out: &mut Vec<u8>, p: &std::path::Path) {
    let s = p.to_string_lossy();
    out.extend_from_slice(&(s.len() as u16).to_le_bytes());
    out.extend_from_slice(s.as_bytes());
}

fn read_path(buf: &[u8], pos: &mut usize) -> Result<PathBuf, JournalError> {
    if *pos + 2 > buf.len() {
        return Err(JournalError::BadPayload("path length".into()));
    }
    let n = u16::from_le_bytes(buf[*pos..*pos + 2].try_into().unwrap()) as usize;
    *pos += 2;
    if *pos + n > buf.len() {
        return Err(JournalError::BadPayload("path bytes".into()));
    }
    let s = std::str::from_utf8(&buf[*pos..*pos + n])
        .map_err(|_| JournalError::BadPayload("path utf8".into()))?;
    *pos += n;
    Ok(PathBuf::from(s))
}

fn encode_payload(op: &OpPayload) -> Vec<u8> {
    let mut out = Vec::new();
    match op {
        OpPayload::Create { path, is_dir } => {
            push_path(&mut out, path);
            out.push(u8::from(*is_dir));
        }
        OpPayload::Unlink { path } => push_path(&mut out, path),
        OpPayload::Rename { from, to } => {
            push_path(&mut out, from);
            push_path(&mut out, to);
        }
        OpPayload::Write { path, offset, len } => {
            push_path(&mut out, path);
            out.extend_from_slice(&offset.to_le_bytes());
            out.extend_from_slice(&len.to_le_bytes());
        }
        OpPayload::SetMeta { path, key, value } => {
            push_path(&mut out, path);
            out.extend_from_slice(&(key.len() as u16).to_le_bytes());
            out.extend_from_slice(key.as_bytes());
            out.extend_from_slice(&(value.len() as u16).to_le_bytes());
            out.extend_from_slice(value.as_bytes());
        }
    }
    out
}

fn read_str(buf: &[u8], pos: &mut usize) -> Result<String, JournalError> {
    if *pos + 2 > buf.len() {
        return Err(JournalError::BadPayload("str length".into()));
    }
    let n = u16::from_le_bytes(buf[*pos..*pos + 2].try_into().unwrap()) as usize;
    *pos += 2;
    if *pos + n > buf.len() {
        return Err(JournalError::BadPayload("str bytes".into()));
    }
    let s = std::str::from_utf8(&buf[*pos..*pos + n])
        .map_err(|_| JournalError::BadPayload("str utf8".into()))?
        .to_string();
    *pos += n;
    Ok(s)
}

fn decode_payload(kind: OpKind, buf: &[u8]) -> Result<FsOp, JournalError> {
    let mut pos = 0usize;
    let op = match kind {
        OpKind::Create => {
            let path = read_path(buf, &mut pos)?;
            if pos >= buf.len() {
                return Err(JournalError::BadPayload("create is_dir".into()));
            }
            let is_dir = buf[pos] != 0;
            pos += 1;
            OpPayload::Create { path, is_dir }
        }
        OpKind::Unlink => OpPayload::Unlink {
            path: read_path(buf, &mut pos)?,
        },
        OpKind::Rename => OpPayload::Rename {
            from: read_path(buf, &mut pos)?,
            to: read_path(buf, &mut pos)?,
        },
        OpKind::Write => {
            let path = read_path(buf, &mut pos)?;
            if pos + 16 > buf.len() {
                return Err(JournalError::BadPayload("write ints".into()));
            }
            let offset = u64::from_le_bytes(buf[pos..pos + 8].try_into().unwrap());
            let len = u64::from_le_bytes(buf[pos + 8..pos + 16].try_into().unwrap());
            pos += 16;
            OpPayload::Write { path, offset, len }
        }
        OpKind::SetMeta => {
            let path = read_path(buf, &mut pos)?;
            let key = read_str(buf, &mut pos)?;
            let value = read_str(buf, &mut pos)?;
            OpPayload::SetMeta { path, key, value }
        }
    };
    if pos != buf.len() {
        return Err(JournalError::BadPayload("trailing bytes".into()));
    }
    Ok(FsOp { op })
}

/// Append-only journal writer. Records are buffered and flushed by the
/// [`JournalStore`]; `commit` marks transaction boundaries.
#[derive(Debug, Default)]
pub struct Journal {
    /// Encoded bytes pending write.
    pending: Vec<u8>,
    /// Next transaction id.
    next_txn: TxnId,
}

impl Journal {
    /// Empty journal.
    pub fn new() -> Self {
        Self::default()
    }

    /// Journal is empty (no pending records).
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    /// Append a record for `txn`; the caller assigns `txn` via
    /// [`Journal::begin_txn`].
    pub fn append(&mut self, rec: JournalRecord) {
        self.pending.extend_from_slice(&encode_record(&rec));
    }

    /// Allocate the next transaction id.
    pub fn begin_txn(&mut self) -> TxnId {
        let id = self.next_txn;
        self.next_txn += 1;
        id
    }

    /// Take the pending encoded bytes (leaves journal empty).
    pub fn take_pending(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.pending)
    }

    /// Current pending byte length.
    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops::OpPayload;

    fn rec(txn: u64, op: OpPayload, commit: bool) -> JournalRecord {
        JournalRecord {
            txn,
            op: FsOp { op },
            commit,
        }
    }

    #[test]
    fn roundtrip_all_op_kinds() {
        let ops = [
            OpPayload::Create {
                path: "/tmp/a".into(),
                is_dir: true,
            },
            OpPayload::Unlink {
                path: "/tmp/a".into(),
            },
            OpPayload::Rename {
                from: "/tmp/a".into(),
                to: "/tmp/b".into(),
            },
            OpPayload::Write {
                path: "/tmp/b".into(),
                offset: 4096,
                len: 99,
            },
            OpPayload::SetMeta {
                path: "/tmp/b".into(),
                key: "owner".into(),
                value: "root".into(),
            },
        ];
        for (i, op) in ops.into_iter().enumerate() {
            let r = rec(i as u64, op.clone(), i % 2 == 0);
            let bytes = encode_record(&r);
            let (got, used) = decode_record(&bytes).unwrap();
            assert_eq!(used, bytes.len());
            assert_eq!(got, r);
        }
    }

    #[test]
    fn torn_tail_is_truncated_not_corrupt() {
        let r = rec(7, OpPayload::Unlink { path: "/x".into() }, true);
        let bytes = encode_record(&r);
        let cut = &bytes[..bytes.len() - 3];
        assert_eq!(decode_record(cut), Err(JournalError::Truncated));
    }

    #[test]
    fn bit_flip_detected_by_crc() {
        let r = rec(1, OpPayload::Unlink { path: "/x".into() }, true);
        let mut bytes = encode_record(&r);
        let last = bytes.len() - 1;
        bytes[last] ^= 0xFF;
        assert_eq!(decode_record(&bytes), Err(JournalError::ChecksumMismatch));
    }

    #[test]
    fn bad_magic_rejected() {
        let mut bytes = encode_record(&rec(0, OpPayload::Unlink { path: "/x".into() }, true));
        bytes[0] = 0;
        assert!(matches!(
            decode_record(&bytes),
            Err(JournalError::BadMagic(_))
        ));
    }

    #[test]
    fn journal_buffers_and_drains() {
        let mut j = Journal::new();
        let t = j.begin_txn();
        j.append(rec(t, OpPayload::Unlink { path: "/a".into() }, false));
        j.append(rec(
            t,
            OpPayload::Create {
                path: "/b".into(),
                is_dir: false,
            },
            true,
        ));
        assert!(j.pending_len() > 0);
        let bytes = j.take_pending();
        assert!(j.is_empty());
        assert!(!bytes.is_empty());
        assert_eq!(j.begin_txn(), t + 1);
    }
}
