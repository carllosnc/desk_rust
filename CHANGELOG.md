# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial Cargo workspace (`desk-core`, `desk-shared`, `desk-app`) with Rust Edition 2024 and GPUI `0.2.2`.
- Embedded SVG icons and Inter / JetBrains Mono fonts via `gpui::AssetSource`.
- Design token system (`theme.rs`) based on Tailwind CSS Zinc palette.
- Persistent TOML settings (`desk-shared`) and multi-language i18n (`en`, `pt`).
- GitHub Actions CI (`ci.yml`) and automated cross-platform Release (`release.yml`) workflows.
- Windows portable `.zip` bundler (`scripts/package.ps1`), Inno Setup `.exe` installer (`scripts/build-installer.ps1`, `scripts/installer.iss`), and procedural icon generator (`scripts/generate-icon.ps1`).
- Standardized release guide (`RELEASING.md`) and AI coding agent guidelines (`AGENTS.md`).
