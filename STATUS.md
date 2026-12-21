# SigmaOS-filesystem — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-filesystem` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Filesystem metadata journal — append-only WAL with CRC-32 records, commit/abort transactions, crash-recovery replay, and persistent store. Complements SigmaOS-vfs (mount tables/path resolution) with the durability layer.
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-filesystem` · Version `0.1.0` · Kind `vfs_core` · Category `System Services`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** Yes
- **Test Evidence:** cargo test --offline: 13 tests pass; cargo clippy -D warnings clean; cargo fmt clean
- **Next Milestone:** Integration with SigmaOS-vfs mount table and block-layer backends
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 8 source file(s), 1116 non-empty LOC, 0 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **CI Workflows:** `ci.yml`, `component-ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-filesystem.git` · Last Commit: `d90c3f6 (2026-12-07) filesystem: real WAL journal — record codec, store, crash-recovery replay, CLI` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** `filesystem-journal`
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (6):** `SigmaOS-ISO`, `SigmaOS-desktop`, `SigmaOS-file-manager-system`, `SigmaOS-iso-builder`, `SigmaOS-live-installer`, `SigmaOS-system`
- **Declared Dependencies (1, 0 unresolved):**
- `SigmaOS-kernel` -> Resolved to sibling `SigmaOS-kernel` (Maturity: `Implemented`, LOC: 1135026)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Init System, Service Supervision & Daemons)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** systemd (unit dependency graph, socket activation, sd_notify); s6 & runit (minimal, race-free process supervision); OpenRC (declarative service dependencies & runlevels).

- Model service startup as a DAG with cycle detection, explicit readiness signaling, and bounded restart backoff.
- Separate mechanism (process spawning, cgroups, signal handling) from policy (unit definitions, runlevel profiles).
- Handle `SIGTERM`/`SIGHUP` cleanly with deterministic shutdown timeouts and no zombie child processes.
- Test dependency ordering, crash-restart throttling, and timeout escalation in isolated unit tests.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Deliver declared next milestone: Integration with SigmaOS-vfs mount table and block-layer backends.

### 4.2 Architecture & Feature Roadmap (Init System, Service Supervision & Daemons)

1. Implement DAG-based service dependency resolution, socket activation, and readiness notification (`sd_notify`/s6 pattern).
2. Enforce per-service cgroups v2 resource limits, capability bounding sets, and structured journal logging.
3. Add deterministic chaos/restart-backoff integration tests for crash loops and graceful shutdown timeouts.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Integration with SigmaOS-vfs mount table and block-layer backends
- **Test evidence:** cargo test --offline: 13 tests pass; cargo clippy -D warnings clean; cargo fmt clean
- Declared next milestone: Integration with SigmaOS-vfs mount table and block-layer backends
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
