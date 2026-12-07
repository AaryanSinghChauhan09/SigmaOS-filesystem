// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-filesystem — filesystem metadata journal and recovery.
//!
//! Append-only write-ahead log for filesystem metadata operations
//! (create/unlink/rename/write/meta). Records are length-prefixed with a
//! CRC-32 checksum; `replay` reconstructs the last committed state after a
//! crash, discarding torn tails. Journaling is the durability half of the
//! VFS contract — `SigmaOS-vfs` owns mount tables and path resolution.
//!
//! Principles: single responsibility, fail-fast, atomic ops, defensive
//! programming, deterministic tests.
#![forbid(unsafe_code)]

mod crc32;
mod journal;
mod ops;
mod replay;
mod store;

pub use journal::{
    decode_record, encode_record, Journal, JournalError, JournalRecord, OpKind, TxnId,
};
pub use ops::{FsOp, OpPayload};
pub use replay::{replay, ReplayReport, StoreState};
pub use store::{JournalStore, StoreError};
