# Changelog

## [0.1.0] - 2026-12-07

### Added
- Journal record codec: magic header, txn id, op tag, commit flag,
  length prefix, CRC-32 integrity (`journal.rs`, `crc32.rs`)
- Operation model: create/unlink/rename/write/setmeta payloads (`ops.rs`)
- `JournalStore`: append-only persistent journal file with flush-on-commit
- Crash-recovery `replay`: applies committed transactions only, discards
  torn tails and uncommitted records into a deterministic `StoreState`
- `sigmaos-filesystem` CLI: append / replay / records
- 13 AAA unit tests; clippy `-D warnings` clean
