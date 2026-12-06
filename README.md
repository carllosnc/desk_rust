<div align="center">

<img src="assets/icon.png" alt="Desk Rust" width="80" height="80" />

# Desk Rust

<p>
  <strong>Modular, production-ready Rust (Edition 2024) + GPUI desktop application starter template</strong>
</p>

[![CI](https://github.com/carllosnc/desk_rust/actions/workflows/ci.yml/badge.svg)](https://github.com/carllosnc/desk_rust/actions/workflows/ci.yml)
[![Release](https://github.com/carllosnc/desk_rust/actions/workflows/release.yml/badge.svg)](https://github.com/carllosnc/desk_rust/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-2024%20edition-orange.svg)](Cargo.toml)
[![GPUI](https://img.shields.io/badge/GPUI-0.2.2-2fe50b.svg)](Cargo.toml)

</div>

Built to serve as the foundation for native, GPU-accelerated cross-platform desktop applications with zero webviews, strict quality gates, automated CI/CD, and Windows/Linux/macOS release packaging.

## Architecture

```text
desk_rust/
├── Cargo.toml                 # Root workspace manifest & release profiles
├── CHANGELOG.md               # Version history (Keep a Changelog)
├── RELEASING.md               # Standardized release workflow & SemVer guide
├── AGENTS.md                  # Architecture & coding standards for AI agents
├── assets/                    # Icons (ICO, PNG) and embedded fonts
├── crates/
│   ├── desk-core/             # Pure domain logic, errors, and state models (no UI deps)
│   ├── desk-shared/           # Persistent TOML settings & i18n (en, pt)
│   └── desk-app/              # Native GPUI desktop application (UI, theme, actions, assets)
├── scripts/
│   ├── generate-icon.ps1      # Procedural icon generator (icon.png & icon.ico)
│   ├── package.ps1            # Windows portable .zip bundler + SHA256
│   ├── build-installer.ps1    # Windows Inno Setup .exe builder + SHA256
│   └── installer.iss          # Inno Setup configuration
└── .github/workflows/
    ├── ci.yml                 # Format, Clippy, and multi-OS Build & Test
    └── release.yml            # Tag-triggered Windows & Linux release pipeline
```

## Quick Start

### Prerequisites

- **Rust** (stable, Edition 2024) with `rustfmt` and `clippy`
- **Windows**: Windows 10/11 SDK (`fxc.exe` for GPUI DirectX shader compilation)
- **Linux**: `libgtk-3-dev`, `libxcb-render0-dev`, `libxcb-shape0-dev`, `libxcb-xfixes0-dev`, `libxkbcommon-dev`, `libxkbcommon-x11-dev`, `libfontconfig1-dev`, `libvulkan-dev`, `libwayland-dev`

### Run & Verify

```bash
# Run the desktop application
cargo run -p desk-app

# Run all workspace tests
cargo test --workspace

# Check formatting & strict Clippy lints
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

### Packaging (Windows)

```powershell
# Generate portable .zip + .sha256
powershell -ExecutionPolicy Bypass -File ./scripts/package.ps1

# Build Inno Setup installer (.exe + .sha256)
powershell -ExecutionPolicy Bypass -File ./scripts/build-installer.ps1
```

## License

MIT — see [LICENSE](LICENSE).
