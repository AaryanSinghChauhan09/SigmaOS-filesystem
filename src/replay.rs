// SPDX-License-Identifier: GPL-3.0-or-later
//! Crash-recovery replay: fold committed journal records into store state.
//!
//! Only records belonging to *committed* transactions are applied, in
//! journal order. A transaction is committed when a record with the
//! commit flag for that txn id appears; ops from uncommitted txns are
//! discarded.

use crate::journal::JournalRecord;
use crate::ops::OpPayload;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

/// Reconstructed filesystem metadata state.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct StoreState {
    /// Live paths (files and directories).
    pub entries: BTreeSet<PathBuf>,
    /// Directory paths only.
    pub dirs: BTreeSet<PathBuf>,
    /// Per-path metadata key/value pairs.
    pub meta: BTreeMap<PathBuf, BTreeMap<String, String>>,
    /// Per-path write extents `(offset, len)` for zero-copy validation.
    pub writes: BTreeMap<PathBuf, Vec<(u64, u64)>>,
}

impl StoreState {
    fn create(&mut self, path: PathBuf, is_dir: bool) {
        self.entries.insert(path.clone());
        if is_dir {
            self.dirs.insert(path);
        }
    }

    fn unlink(&mut self, path: &PathBuf) {
        self.entries.remove(path);
        self.dirs.remove(path);
        self.meta.remove(path);
        self.writes.remove(path);
    }

    fn rename(&mut self, from: &PathBuf, to: &Path) {
        if self.entries.remove(from) {
            self.entries.insert(to.to_path_buf());
        }
        if self.dirs.remove(from) {
            self.dirs.insert(to.to_path_buf());
        }
        if let Some(m) = self.meta.remove(from) {
            self.meta.insert(to.to_path_buf(), m);
        }
        if let Some(w) = self.writes.remove(from) {
            self.writes.insert(to.to_path_buf(), w);
        }
    }
}

/// What replay did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ReplayReport {
    /// Transactions fully applied.
    pub committed_txns: u64,
    /// Operations applied.
    pub ops_applied: u64,
    /// Records belonging to uncommitted transactions (discarded).
    pub discarded_records: u64,
}

/// Replay journal records into a fresh [`StoreState`].
pub fn replay(records: &[JournalRecord]) -> (StoreState, ReplayReport) {
    // First pass: which txn ids are committed.
    let mut committed = BTreeSet::new();
    for r in records {
        if r.commit {
            committed.insert(r.txn);
        }
    }
    // Second pass: apply ops of committed txns in order.
    let mut state = StoreState::default();
    let mut report = ReplayReport::default();
    for r in records {
        if !committed.contains(&r.txn) {
            report.discarded_records += 1;
            continue;
        }
        apply(&mut state, &r.op.op);
        report.ops_applied += 1;
    }
    report.committed_txns = committed.len() as u64;
    (state, report)
}

fn apply(state: &mut StoreState, op: &OpPayload) {
    match op {
        OpPayload::Create { path, is_dir } => state.create(path.clone(), *is_dir),
        OpPayload::Unlink { path } => state.unlink(path),
        OpPayload::Rename { from, to } => state.rename(from, to),
        OpPayload::Write { path, offset, len } => {
            state
                .writes
                .entry(path.clone())
                .or_default()
                .push((*offset, *len));
        }
        OpPayload::SetMeta { path, key, value } => {
            state
                .meta
                .entry(path.clone())
                .or_default()
                .insert(key.clone(), value.clone());
        }
    }
}

impl fmt::Display for ReplayReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "replayed {} txns/{} ops, discarded {} records",
            self.committed_txns, self.ops_applied, self.discarded_records
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::JournalRecord;
    use crate::ops::{FsOp, OpPayload};

    fn rec(txn: u64, op: OpPayload, commit: bool) -> JournalRecord {
        JournalRecord {
            txn,
            op: FsOp { op },
            commit,
        }
    }

    #[test]
    fn committed_txn_applied_uncommitted_discarded() {
        let records = vec![
            rec(
                0,
                OpPayload::Create {
                    path: "/a".into(),
                    is_dir: false,
                },
                false,
            ),
            rec(0, OpPayload::Unlink { path: "/a".into() }, true),
            rec(
                1,
                OpPayload::Create {
                    path: "/b".into(),
                    is_dir: true,
                },
                false, // never committed
            ),
        ];
        let (state, report) = replay(&records);
        assert!(!state.entries.contains(&PathBuf::from("/a")));
        assert!(!state.entries.contains(&PathBuf::from("/b")));
        assert_eq!(report.committed_txns, 1);
        assert_eq!(report.ops_applied, 2);
        assert_eq!(report.discarded_records, 1);
    }

    #[test]
    fn rename_moves_metadata() {
        let records = vec![
            rec(
                0,
                OpPayload::Create {
                    path: "/old".into(),
                    is_dir: false,
                },
                false,
            ),
            rec(
                0,
                OpPayload::SetMeta {
                    path: "/old".into(),
                    key: "k".into(),
                    value: "v".into(),
                },
                false,
            ),
            rec(
                0,
                OpPayload::Rename {
                    from: "/old".into(),
                    to: "/new".into(),
                },
                true,
            ),
        ];
        let (state, _) = replay(&records);
        assert!(state.entries.contains(&PathBuf::from("/new")));
        assert_eq!(
            state.meta.get(&PathBuf::from("/new")).unwrap().get("k"),
            Some(&"v".to_string())
        );
    }

    #[test]
    fn writes_tracked_per_path() {
        let records = vec![rec(
            0,
            OpPayload::Write {
                path: "/f".into(),
                offset: 0,
                len: 512,
            },
            true,
        )];
        let (state, _) = replay(&records);
        assert_eq!(
            state.writes.get(&PathBuf::from("/f")),
            Some(&vec![(0, 512)])
        );
    }
}
