# SigmaOS-filesystem Component Wiki

Filesystem metadata journal — append-only WAL with CRC-32 records, commit/abort transactions, crash-recovery replay, and persistent store. Complements SigmaOS-vfs (mount tables/path resolution) with the durability layer.

## Overview

SigmaOS-filesystem is a SigmaOS component. **Language:** rust · **Tier:** 2 · **Stability:** beta

**Provides:** `filesystem-journal`

**Depends on:** `SigmaOS-kernel`

**License:** GPL-3.0-or-later · **Maturity:** Implemented

**Test evidence:** cargo test --offline: 13 tests pass; cargo clippy -D warnings clean; cargo fmt clean

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** Integration with SigmaOS-vfs mount table and block-layer backends

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
