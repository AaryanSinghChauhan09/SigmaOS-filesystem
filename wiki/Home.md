# SigmaOS-filesystem

Filesystem metadata journal — append-only WAL with CRC-32 records, commit/abort transactions, crash-recovery replay, and persistent store. Complements SigmaOS-vfs (mount tables/path resolution) with the durability layer.

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `filesystem-journal`
- **Depends on:** `SigmaOS-kernel`
- **Test evidence:** `cargo test --offline: 13 tests pass; cargo clippy -D warnings clean; cargo fmt clean`
- **Next milestone:** Integration with SigmaOS-vfs mount table and block-layer backends

## Modules

- `crc32`
- `journal`
- `ops`
- `replay`
- `store`

## Overview

Filesystem metadata journal for SigmaOS — the durability half of the VFS
contract. `SigmaOS-vfs` owns mount tables and path resolution; this component
owns the write-ahead log that makes metadata operations crash-safe.

## What it does

- **Journal records** — binary-encoded ops (`create`, `unlink`, `rename`,
  `write`, `setmeta`) with magic header, length prefix, and CRC-32 integrity.
- **Transactions** — records carry a txn id and a commit flag; replay applies
  only fully-committed transactions and discards torn tails.
- **Persistent store** — append-only file (`O_APPEND`) with flush-on-commit;
  `JournalStore::records()` decodes until the first corrupt record.
- **Replay** — reconstructs live entries, directories, per-path metadata, and
  write extents into a deterministic `StoreState`.

## CLI

```sh
sigmaos-filesystem append <journal> <txn> create /path [dir] [--commit]
sigmaos-filesystem append <journal> <txn> unlink /path
sigmaos-filesystem append <journal> <txn> rename /from /to
sigmaos-filesystem append <journal> <txn> write /path <offset> <len>
sigmaos-filesystem append <journal> <txn> meta /path <key> <value>
sigmaos-filesystem replay  <journal>
sigmaos-filesystem records <journal>
```

## Build & test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Std-only, `#![forbid(unsafe_code)]`, GPL-3.0-or-later.

## What's next

- Declared next milestone: Integration with SigmaOS-vfs mount table and block-layer backends
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- `SigmaOS-vfs` — mount table, path normalization, VFS error model
- `SigmaOS-storage-*` — block device and filesystem tool family

## Depends on

- [SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel) — Kernel interface for SigmaOS userspace — read-only inspection: release/version, boot cmdline, loaded modules, sysctl params, feature probes (namespaces, cgroups, eBPF, io_uring, LSM)

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-filesystem)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
