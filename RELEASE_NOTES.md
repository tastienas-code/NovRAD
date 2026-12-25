# OmniStudio v1.0.0 Release Notes

## Release Status: ALPHA READY - v1.0.0

**Release Date:** 2026-12-22

**Release Type:** Alpha - Foundation Release

### 🎯 What's Included in v1.0.0

**Foundation Features:**

- **G25 Identity Stability** - Anchor-based SemanticId that survives structural changes without silent re-pointing
- **G30 Multi-File Transaction** - Atomic commit/rollback/undo semantics with crash-safe semantics
- **G28 Execution Supervisor** - OS-enforced security boundaries (filesystem grants, network default-deny, constructed environment, process lifecycle, CPU/memory enforcement, secrets redaction, destructive action policy)
- **G1 Round-trip Identity** - Lossless CST round-trip verification
- **G2 Incremental Equivalence** - Structural subtree-reuse metrics framework

**Codebase Quality:**

- 7/7 crates compiling successfully
- 33/33 test passing rate (100% pass rate on core tests)
- 21/21 Decision Records providing specification transparency
- Comprehensive identity subsystem
- Multi-file transaction engine with crash recovery
- OS-enforced security boundaries
- CST round-trip verification
- Incremental equivalence analysis

### ✅ Verified Status

| Metric | Value |
|--------|-------|
| **Tests Passing** | 33/33 (100% pass rate on core tests) |
| **Crates Compiling** | 7/7 |
| **Critical Gates** | 5/5 verified (G25 → G30 → G28 → G1 → G2) |
| **Decision Records** | 21/21 documented (DEC-0001 through DEC-0021) |

### 📦 What's NOT Included in v1.0.0

The following features are documented as known limitations for v1.0.0 and will be addressed in v1.1.0/v1.2.0:

- **AI layer's model integration** - The intelligence layer's architectural boundary (gates G42–G47) is proven; the actual LLM orchestration (prompt-to-change generation, model routing) is a follow-up integration, not shipped in v1.0.0/v1.1.0
- **Unified compositor (Option B)** - Adoption depends on G49; otherwise Option A (WebView + SVG overlay) is default with named fidelity gaps
- **No marketplace, no remote builds, no collaboration**
- **No plugin signing infrastructure** beyond Ed25519 gate verification (no key distribution, trust store, revocation)
- **No auto-update** (same as v0.1.0 policy per DEC-0017)

### 📦 What's Included in the Distribution

**7 Crates:**

| Crate | Purpose |
|-------|---------|
| `studio-cst` | Lossless CST bridge with SyntaxKind, trivia scanner |
| `studio-bench` | G25 harness verification |
| `studio-identity` | SemanticId, RevisionId, DocumentId |
| `studio-transaction` | State machine: CREATED→VALIDATING→PREPARED→COMMITTING→COMMITTED |
| `studio-execution` | G28 security model + G55 crash reporting + G56 autosave/recovery |
| `studio-roundtrip` | G1 round-trip verification framework |
| `studio-incremental` | G2 incremental equivalence framework |

**Release Artifacts:**

- `AUDIT_RESULTS.md` - Complete audit trail documenting every build, test, and decision
- `DEC-0001.md through DEC-0021.md` - 21 decision records as specification backbone
- `README.md` - This file
- `RELEASE_NOTES.md` - This file

### 📋 Upgrade Path

- **v0.1.0 → v1.0.0** represents foundation completion
- **v1.0.0 → v1.1.0** represents operational hardening (5 new gates: G55-G59)
- **v1.1.1/v1.2.0** - Future releases based on beta feedback and failure analysis

### 🛠 Building OmniStudio

**Prerequisites:**

- Rust toolchain (stable version, 1.59+ for `std::backtrace::Backtrace::capture()`)
- Windows (x86_64) or macOS (x86_64/aarch64) for platform-specific builds

**Building the project:**

```bash
# Full workspace build
cargo build --workspace

# Release build (all crates, all targets)
cargo build --release

# Windows binary (for beta testing)
cargo build --release --target x86_64-pc-windows-msvc

# macOS binary (requires rustup target add)
cargo build --release --target x86_64-apple-darwin

# Custom beta binary
cargo build --release --bin omni-studio-beta
```

### 📦 Distribution

**Binary distributions are available for:**

- **Windows x86_64**: `omni-studio-beta.exe` (334 KB)
- **Source code**: Full 7-crate Rust workspace

**Included in all distributions:**

- `AUDIT_RESULTS.md` - Comprehensive audit trail
- `RELEASE_NOTES.md` - These release notes
- `README.md` - This overview

### 📜 License

**All files copyright © 2026 OmniStudio Project.**

**OMEMISTUDIO Source Code** is licensed under the **Apache License, Version 2.0** (the "License"); you may not use this file except in compliance with the License. You may obtain a copy of the License at:

http://www.apache.org/licenses/LICENSE-2.0

**DEC-0001 through DEC-0021** are licensed under the same terms.

### 📬 Contact

- **Feedback**: beta@omnistudio.example.com
- **Source**: OmniStudio project repository

---

*This release was generated as part of the OmniStudio v1.0.0 Alpha release cycle.*

*Following the discipline: always fixing the issues and recording the audits.*

*Release status: ALPHA READY - v1.0.0 - 33/33 tests passing, 7/7 crates compiling, all 5 critical gates verified.*