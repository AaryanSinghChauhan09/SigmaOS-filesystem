---
name: sigmaos-filesystem-maintenance
description: "Maintain SigmaOS-filesystem (system): Filesystem metadata journal — append-only WAL with CRC-32 records, commit/abort transactions, crash-recovery replay, and persistent store. Complements SigmaOS-vfs (mount tables/path resolution) with the durability layer."
---

# SigmaOS-filesystem Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-filesystem` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-filesystem` · **Version:** `0.1.0` · **Category:** `system` · **Maturity:** `Implemented`
- **Primary Language:** `Rust` · **Source Files:** 7 (1046 non-empty LOC) · **Dedicated Test Files:** 0
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes
- **Provides:** `filesystem-journal`
- **Depends On:** None declared
- **Test Evidence:** cargo test --offline: 13 tests pass; cargo clippy -D warnings clean; cargo fmt clean
- **Next Milestone:** Integration with SigmaOS-vfs mount table and block-layer backends

## 2. Source of Truth

- `COMPONENT.toml`: component contract (`provides`, `depends_on`), version, and maturity.
- `STATUS.md` & `wiki/`: current working status, connections, and dated roadmap.
- `tools-sigmaos.sh`: fleet interconnect hook.
- Key source files: `src/crc32.rs`, `src/journal.rs`, `src/lib.rs`, `src/main.rs`, `src/ops.rs`, `src/replay.rs`, `src/store.rs`

## 3. Domain Rules & Open-Source OS Parity (Storage, Filesystems & Snapshots)

- **Competitor Parity Benchmarks (Internal Reference Only):** Btrfs/ZFS snapshots, Snapper/Timeshift, Nix store immutability, Linux VFS/io_uring.
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** ship real, tested code; never leave `todo!()` or dummy outputs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets, no stale tags/releases.
- **Domain-Specific Rules:**
  - Use atomic writes (temp file + sync + rename) and transactional rollback for metadata/snapshot operations.
  - Guard against path traversal, symlink races, and partial-write corruption.
  - Validate mount points, filesystem types, and free-space/quota preconditions fail-fast.
  - Support dry-run inspection before destructive disk or snapshot operations.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Add AAA tests for snapshot metadata, rollback recovery, and corrupt-state handling.
- [ ] Verify integration with `90-sigmaos-snapshot.hook` and bootloader recovery entries.
- [ ] Add `tests/` integration tests using Arrange-Act-Assert (AAA) and FIRST principles.

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` or `depends_on`) changes, also run `make verify` in `SigmaOS`.
