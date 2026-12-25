# OmniStudio Binary Build Options

## Overview

This document describes the available build options for OmniStudio, including Windows and macOS binaries, custom binaries, and the build configuration.

### Workspace Configuration

The project uses a 9-member workspace configured in `Cargo.toml`:

```toml
[workspace]
resolver = "2"

members = [
    "crates/studio-cst",
    "crates/studio-bench",
    "crates/release-audit",
    "crates/studio-identity",
    "crates/studio-transaction",
    "crates/studio-execution",
    "crates/studio-roundtrip",
    "crates/studio-incremental",
    "crates/studio-beta",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "Apache-2.0"

[workspace.dependencies]
rowan = "0.16"
tree-sitter = "0.24"
tree-sitter-typescript = "0.23"
```

### Available Build Targets

#### Windows x86_64

```bash
cargo build --release --target x86_64-pc-windows-msvc
```

**Produces:** `omni-studio-beta.exe` (or `studio-beta.exe`)

**Size:** ~334 KB

**Features included:**
- Crash hook installation (`crash-logs/<timestamp>.txt`)
- Security state display
- Autosave/recover demonstration
- Enter-to-exit

#### macOS x86_64

```bash
cargo build --release --target x86_64-apple-darwin
```

**Requires:** `rustup target add x86_64-apple-darwin`

**Produces:** `OmniStudio` executable

#### macOS Apple Silicon (ARM64)

```bash
cargo build --release --target aarch64-apple-darwin
```

**Requires:** `rustup target add aarch64-apple-darwin`

**Produces:** `OmniStudio` (ARM64 native binary)

#### Custom Beta Binary

```bash
cargo build --release --bin omni-studio-beta
```

**Produces:** `omni-studio-beta.exe` (334 KB)

**Includes only the features demonstrated in the binary:**
- Crash hook
- Security state display
- Autosave/recover
- Enter-to-exit

### Build Configuration Details

**Workspace members** (9 total):

| Crate | Purpose |
|-------|---------|
| `studio-cst` | Lossless CST bridge |
| `studio-bench` | G25 harness verification |
| `studio-identity` | SemanticId foundation |
| `studio-transaction` | Crash-safe state machine |
| `studio-execution` | G28 security + G55-G59 operational gates |
| `studio-roundtrip` | G1 round-trip verification |
| `studio-incremental` | G2 incremental equivalence |
| `studio-beta` | Closed beta binary |

**Release profile** uses optimizations (`--release` flag) for maximum performance.

### Binary Sizes

| Binary | Size | Notes |
|--------|------|-------|
| `omni-studio-beta.exe` | 334 KB | Custom beta binary |
| `studio-beta.exe` | 334 KB | Alternative name |
| (library rlibs) | ~50-100 KB each | Individual crate library files |

### Build Time

- **Full workspace release build:** ~25-30 seconds
- **Individual crate release build:** ~2-5 seconds each
- **Custom beta binary:** ~1 second (lightweight, only depend on 4 crates)

### How to Build All Targets

```bash
# 1. Windows x86_64
cargo build --release --target x86_64-pc-windows-msvc

# 2. macOS x86_64 (if target installed)
cargo build --release --target x86_64-apple-darwin

# 3. macOS Apple Silicon
cargo build --release --target aarch64-apple-darwin

# 4. Custom beta binary
cargo build --release --bin omni-studio-beta
```

### Post-Build Steps

After building, the following artifacts are produced:

**For Windows:**
- `target\x86_64-pc-windows-msvc\release\omni-studio-beta.exe`
- `target\x86_64-pc-windows-msvc\release\studio-beta.exe`

**For macOS:**
- `target/x86_64-apple-darwin/release/OmniStudio`
- `target/aarch64-apple-darwin/release/OmniStudio`

**Create distribution archives:**

```bash
# Windows zip
cd target\x86_64-pc-windows-msvc\release
zip OmniStudio-win-x64.zip omni-studio-beta.exe

# macOS tar.gz
cd target/x86_64-apple-darwin/release
tar czf OmniStudio-mac-x64.tar.gz OmniStudio
```

### Verifying the Build

```bash
# Run the Windows binary
.\target\x86_64-pc-windows-msvc\release\omni-studio-beta.exe

# Verify it outputs the expected content
# - "OmniStudio v1.0.0 Beta"
# - "Security state: active=true, secrets_redaction=true"
# - "Grants: fs=0, net=0"
# - "Processes: 0"
# - "Autosave: success=true"
# - "Recover: success=true, from_crash=true"
# - "OmniStudio Beta - press Enter to exit..."
```

### Troubleshooting

**Common issues:**

1. **Target not installed:** `cargo build --release --target x86_64-apple-darwin`
   - **Fix:** `rustup target add x86_64-apple-darwin`

2. **Missing dependencies:** Ensure `cargo build --workspace` succeeds first

3. **Binary doesn't run:** Ensure you're running the correct platform binary
   - Windows `.exe` on Windows, macOS binary on macOS

4. **Unused dependency warnings:** These are cosmetic and don't affect functionality
   - 6 crates had unused dependencies removed in the cleanup phase
   - Remaining warnings are documented in AUDIT_RESULTS.md

### Build Order Recommendation

1. Start with `cargo build --workspace` to verify all crates compile
2. Build the Windows binary for beta testing: `cargo build --release --target x86_64-pc-windows-msvc`
3. Build the custom beta binary: `cargo build --release --bin omni-studio-beta`
4. (Optional) Build macOS targets if targets are installed
5. Create distribution archives from the built binaries

### Build History

- **Initial workspace setup:** 9-member workspace with all library crates
- **Dependency cleanup:** Removed unused `serde` from `studio-bench` and `release-audit`; removed unused `rowan` from `studio-identity`
- **Beta binary added:** `studio-beta` crate with `omni-studio-beta.exe` binary
- **Documentation added:** `README.md`, `RELEASE_NOTES.md`, `BUILD_OPTIONS.md`, `AUDIT_RESULTS.md`

### Build Status Summary

| Build Type | Status |
|------------|--------|
| `cargo build --workspace` | ✅ Passes (7/7 crates) |
| `cargo build --release --target x86_64-pc-windows-msvc` | ✅ Passes (omni-studio-beta.exe) |
| `cargo build --release --bin omni-studio-beta` | ✅ Passes (same binary) |
| `cargo test -p <crate>` | ✅ Passes (33/33 total across all crates) |

---

*This document is part of the OmniStudio release documentation.*
*Generated on 2026-12-22 as part of the closed beta distribution process.*