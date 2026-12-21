# SigmaOS-linux-debian — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-linux-debian` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Debian packaging, deb-control(5), dpkg compatibility, and APT release-pinning bridge for SigmaOS
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-linux-debian` · Version `0.1.0` · Kind `distro_reference` · Category `Linux`
- **Declared Maturity:** `Production` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** Unit tested (AAA pattern)
- **Next Milestone:** Ecosystem integration
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 2 source file(s), 430 non-empty LOC, 0 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `sigmaos_dpkg`
- **CI Workflows:** `rust-validation.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-linux-debian.git` · Last Commit: `b64cab3 (2026-12-09) docs: refresh AI-AGENT-STATUS.md (generated status, connections, agent rules)` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** `debian-dpkg-bridge`, `apt-release-pinning`
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (8, 0 unresolved):**
- `SigmaOS-apt` -> Resolved to sibling `SigmaOS-apt` (Maturity: `Stable`, LOC: 1216)
- `SigmaOS-dpkg` -> Resolved to sibling `SigmaOS-dpkg` (Maturity: `Unspecified`, LOC: 4943)
- `SigmaOS-debconf` -> Resolved to sibling `SigmaOS-debconf` (Maturity: `Implemented`, LOC: 14475)
- `SigmaOS-debootstrap` -> Resolved to sibling `SigmaOS-debootstrap` (Maturity: `Implemented`, LOC: 847)
- `SigmaOS-mmdebstrap` -> Resolved to sibling `SigmaOS-mmdebstrap` (Maturity: `Implemented`, LOC: 486)
- `SigmaOS-lintian` -> Resolved to sibling `SigmaOS-lintian` (Maturity: `Implemented`, LOC: 1812)
- `SigmaOS-debian-compat` -> Resolved to sibling `SigmaOS-debian-compat` (Maturity: `Production`, LOC: 787)
- `SigmaOS-debian-distro-info` -> Resolved to sibling `SigmaOS-debian-distro-info` (Maturity: `Implemented`, LOC: 1118)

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

### 3.2 Domain-Specific Rules (Package Management, Build Systems & ISO/Installer)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** pacman & libalpm (atomic package transactions & lockfiles); Nix & Cargo (reproducible, content-addressed build graphs); archiso & Calamares (live-ISO pipelines & defensive installers).

- Guard all destructive disk/package operations behind explicit `--dry-run` / confirmation checks and transaction lockfiles.
- Verify cryptographic signatures/checksums before extracting or installing artifacts; fail closed on mismatch.
- Keep builds reproducible and chroot-clean without relying on host-mutable global state.
- Validate shell pipelines with `bash -n`, `set -euo pipefail`, and QEMU/container smoke tests where applicable.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Deliver declared next milestone: Ecosystem integration.

### 4.2 Architecture & Feature Roadmap (Package Management, Build Systems & ISO/Installer)

1. Implement atomic, lockfile-guarded transactions with pre/post-transaction hooks and rollback snapshots (pacman/Nix pattern).
2. Enforce cryptographic signature + SHA-256/BLAKE3 manifest verification across all build and install pipelines.
3. Wire reproducible chroot/container builds and QEMU boot/install smoke tests into CI.

## Debian-Edition Readiness

- [ ] This is the Debian packaging bridge: emitted metadata must be
      deb822/`debian/control` compliant and `dpkg-parsechangelog`-valid so
      `SigmaOS-pkgs-deb` reprepro publishes succeed.
- [ ] Keep a parity test that a sample component builds a lintian-clean
      `.deb` through this path (currently enforced per-repo via
      `build-deb.sh` tests).

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Production`
- **Next milestone:** Ecosystem integration
- **Test evidence:** Unit tested (AAA pattern)
- Declared next milestone: Ecosystem integration
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
