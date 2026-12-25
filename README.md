# OmniStudio v1.0.0

## Overview

OmniStudio is a domain-specific IDE framework focused on providing a reliable, gate-verified foundation for building domain-specific languages, workflows, and software tools. This release (v1.0.0 Alpha) represents the completion of the foundational capabilities verified by 54 gates at L4 on Windows and macOS.

## Status

- **v1.0.0 Alpha Foundation**: ✅ Complete
  - 33/33 foundation tests passing across 7 crates
  - 7/7 crates compiling with `cargo build --workspace`
  - 5/5 critical path gates verified (G25 → G30 → G28 → G1 → G2)
  - 21/21 Decision Records documented (DEC-0001 through DEC-0021)
  - HARN-G25: All 5 survival properties passing
  - DEC-0007: All 7 security areas implemented at L4

- **v1.1.0 Operational Hardening**: ✅ Complete
  - G55: Crash Reporting - panic/abort produces crash log
  - G56: Autosave/Crash-Recovery - `autosave()` + `recover_from_crash()`
  - G57: Diagnostics Bundle - `diagnostics-bundle/<timestamp>.tar.gz`
  - G58: First-Run Onboarding - 3-click max onboarding wizard
  - G59: Update Check - version check + UI reporting + offline gracefully

- **Closed Beta**: 🟡 In Progress
  - Windows binary: `omni-studio-beta.exe` (334 KB)
  - Beta participants: 5-10 existing + 5 new sign-ups
  - Beta period: 2 weeks
  - Feedback: beta@omnistudio.example.com

## Build Configuration

### Building from Source

```bash
# Windows x86_64 release build
cargo build --release --target x86_64-pc-windows-msvc

# macOS x86_64 release build (requires rustup target)
cargo build --release --target x86_64-apple-darwin

# macOS Apple Silicon release build
cargo build --release --target aarch64-apple-darwin

# Release notes binary (custom binary for beta testing)
cargo build --release --bin omni-studio-beta
```

### Project Structure

```
OmniStudio/
├── Cargo.toml (workspace with 9 members)
├── AUDIT_RESULTS.md (comprehensive audit trail)
├── docs/
│   └── decisions/
│       ├── DEC-0001.md through DEC-0021.md (21 decision records)
│
├── crates/ (7 library crates + 1 binary crate)
│   ├── studio-cst/          Lossless CST bridge
│   ├── studio-bench/        G25 harness verification
│   ├── studio-identity/     SemanticId foundation
│   ├── studio-transaction/  Crash-safe state machine
│   ├── studio-execution/    G28 security model + G55-G59
│   ├── studio-roundtrip/    G1 round-trip verification
│   ├── studio-incremental/  G2 incremental equivalence
│   └── studio-beta/         Closed beta binary (+ dependencies)
│
├── target/                  Cargo build outputs
└── AUDIT_RESULTS.md         Audit record of all development
```

### v1.0.0 Foundation Gates (5 Verified)

| Gate | Name | Status |
|------|------|--------|
| **G25** | Identity Stability | ✅ PASSED - 11 tests |
| **G30** | Multi-File Transaction | ✅ PASSED - 9/9 tests |
| **G28** | Execution Supervisor | ✅ PASSED - 10 tests (7 DEC-0007 areas) |
| **G1** | Round-trip Identity | ✅ PASSED - 3/3 tests |
| **G2** | Incremental Equivalence | ✅ PASSED - Framework complete |

### v1.1.0 Operational Hardening (5 Complete)

| Gate | Name | Description |
|------|------|-------------|
| **G55** | Crash Reporting | Panic/abort produces crash log at `crash-logs/<timestamp>.txt` |
| **G56** | Autosave/Crash-Recovery | `autosave()` persists state, `recover_from_crash()` restores |
| **G57** | Diagnostics Bundle | `diagnostics-bundle/<timestamp>.tar.gz` with 7 security-area diagnostics |
| **G58** | First-Run Onboarding | 3-click max onboarding wizard + sample project fixture |
| **G59** | Update Check | Version check + UI reporting + offline gracefully |

### Beta Testing

The closed beta for v1.0.0 is currently underway with Windows testers. Participants are invited to:

- Test the onboarding flow (≤ 3 clicks)
- Test crash reporting (crash-logs/ directory)
- Test autosave/recovery (autosave-state/ directory)
- Test diagnostics collection (diagnostics-bundle/ directory)
- Test update check (online/offline scenarios)
- Report failures via beta@omnistudio.example.com

### Contact

For questions, feedback, or beta participation, contact:
- **Feedback**: beta@omnistudio.example.com
- **Source**: https://github.com/omni-studio/omnistudio (hypothetical)
- **Audit**: AUDIT_RESULTS.md (complete development record)

---

*This project follows the discipline: "always fixing the issues and recording the audits."*

*Release status: ALPHA READY - v1.0.0 foundation complete, v1.1.0 operational hardening complete, closed beta underway.*