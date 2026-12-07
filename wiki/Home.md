# SigmaOS-filesystem

Filesystem metadata journal: append-only WAL, CRC-32 record integrity,
transaction commit flags, crash-recovery replay into `StoreState`.

- `src/journal.rs` — record codec (`encode_record`/`decode_record`)
- `src/ops.rs` — `OpPayload` operation model
- `src/store.rs` — `JournalStore` append-only persistence
- `src/replay.rs` — committed-transaction replay
- `src/crc32.rs` — CRC-32 (IEEE) implementation
- `src/main.rs` — `sigmaos-filesystem` CLI (append/replay/records)

Design notes: torn tail (truncated or CRC-mismatched record) terminates
decode cleanly; uncommitted transactions are discarded on replay.
