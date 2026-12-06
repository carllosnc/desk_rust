# AGENTS.md — Desk Rust

Technical specifications, operational standards, and architectural guidelines for AI coding agents working in the **Desk Rust** repository.

---

## 1. Project Overview & Architecture

**Desk Rust** is a modular, cross-platform desktop application base written in **Rust (Edition 2024)** using **GPUI** (`gpui`).

### Core Principles
- **100% Native GPU-Accelerated GUI (Zero Webview)**: Direct rendering powered by `gpui`. Instant startup time and low memory footprint.
- **Strict Layer Separation**: Pure domain logic (`desk-core`) is isolated from persistence/i18n (`desk-shared`) and UI (`desk-app`).
- **Embedded Assets**: Fonts (`Inter`, `JetBrains Mono`) and SVG icons are embedded at compile time via `gpui::AssetSource`, requiring zero external runtime asset files.

---

## 2. Cargo Workspace Structure

```text
desk_rust/
├── Cargo.toml                 # Root workspace manifest & release profiles
├── CHANGELOG.md               # Version history (Keep a Changelog)
├── RELEASING.md               # Standardized release workflow, SemVer & CI/CD guide
├── rustfmt.toml               # Formatting rules
├── assets/                    # Application icons (ICO, PNG) and fonts
├── crates/
│   ├── desk-core/             # Pure domain models, errors (thiserror), state logic
│   ├── desk-shared/           # Persistent TOML settings & i18n (en, pt)
│   └── desk-app/              # Native GPUI desktop app (window, theme, actions, views)
└── scripts/                   # Icon generation, ZIP bundler, Inno Setup installer
```

### Module Responsibilities & Boundary Rules
1. **`crates/desk-core`**:
   - Pure domain logic, error types (`DeskError`), and application state models.
   - **MUST NOT** depend on `gpui` or OS windowing/UI crates.
2. **`crates/desk-shared`**:
   - Cross-cutting infrastructure: persistent user settings (`SettingsManager`), localization (`i18n`), and config path resolution (`dirs`).
   - **MUST NOT** depend on `gpui`.
3. **`crates/desk-app`**:
   - Manages GPUI application lifecycle, `AssetSource`, design tokens (`theme.rs`), actions/keybindings, and UI views.
   - Must never execute blocking I/O on the main UI render thread.

---

## 3. Essential Commands for Agents

```bash
# Check all workspace targets
cargo check --workspace

# Build entire workspace
cargo build --workspace

# Run all workspace unit and integration tests
cargo test --workspace

# Check formatting (strict CI requirement)
cargo fmt --all -- --check

# Format code
cargo fmt --all

# Run Clippy with warnings treated as errors (strict CI requirement)
cargo clippy --workspace --all-targets -- -D warnings

# Run the GUI application
cargo run -p desk-app
```

---

## 4. Coding Standards & Rust Guidelines

- **Rust Edition**: `2024`.
- **Workspace Dependencies**: Declare shared dependencies in root `Cargo.toml` under `[workspace.dependencies]` and reference them in member crates with `{ workspace = true }`.
- **Error Handling**:
  - Use `thiserror` for library error definitions (`DeskError`).
  - Do not use `unwrap()` or `expect()` in runtime code or within the UI render loop.
- **Logging**:
  - Use `tracing` (`info!`, `warn!`, `debug!`, `error!`). Avoid raw `println!` in library crates.
- **Modularity & File Size (200–500 Lines Rule)**:
  - Keep `.rs` source files focused and under **500 lines**. Split large views or components into dedicated submodules.
- **Unsafe Code**:
  - Avoid `unsafe` unless strictly required for FFI/OS integration. Every `unsafe` block must include a `// SAFETY: <justification>` comment.
  - The workspace warns on `unsafe_op_in_unsafe_fn`.
- **Cross-Platform Compatibility**:
  - Always use `std::path::Path` / `PathBuf` instead of hardcoded `/` or `\` separators.
