// SPDX-License-Identifier: GPL-3.0-or-later
//! Filesystem operation payloads carried inside journal records.

use std::path::PathBuf;

/// The filesystem operation a journal record describes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpPayload {
    /// Create a file or directory at `path`.
    Create {
        /// Target path.
        path: PathBuf,
        /// Whether the entry is a directory.
        is_dir: bool,
    },
    /// Remove the entry at `path`.
    Unlink {
        /// Target path.
        path: PathBuf,
    },
    /// Rename `from` to `to`.
    Rename {
        /// Source path.
        from: PathBuf,
        /// Destination path.
        to: PathBuf,
    },
    /// Write `len` bytes at `offset` in `path`.
    Write {
        /// Target path.
        path: PathBuf,
        /// Byte offset within the file.
        offset: u64,
        /// Number of bytes written.
        len: u64,
    },
    /// Arbitrary metadata update on `path`.
    SetMeta {
        /// Target path.
        path: PathBuf,
        /// Metadata key.
        key: String,
        /// Metadata value.
        value: String,
    },
}

impl OpPayload {
    /// Stable tag used in the on-disk record header.
    pub fn kind_tag(&self) -> u8 {
        match self {
            Self::Create { .. } => 1,
            Self::Unlink { .. } => 2,
            Self::Rename { .. } => 3,
            Self::Write { .. } => 4,
            Self::SetMeta { .. } => 5,
        }
    }
}

/// A filesystem operation to be journaled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsOp {
    /// The operation payload.
    pub op: OpPayload,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_tags_are_stable_and_distinct() {
        let ops = [
            OpPayload::Create {
                path: "/a".into(),
                is_dir: false,
            },
            OpPayload::Unlink { path: "/a".into() },
            OpPayload::Rename {
                from: "/a".into(),
                to: "/b".into(),
            },
            OpPayload::Write {
                path: "/a".into(),
                offset: 0,
                len: 1,
            },
            OpPayload::SetMeta {
                path: "/a".into(),
                key: "k".into(),
                value: "v".into(),
            },
        ];
        let tags: Vec<u8> = ops.iter().map(OpPayload::kind_tag).collect();
        assert_eq!(tags, vec![1, 2, 3, 4, 5]);
    }
}
