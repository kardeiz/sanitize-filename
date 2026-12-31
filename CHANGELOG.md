# Changelog

All notable changes to this project will be documented in this file.

## Unreleased

## 0.8.0-beta.1 - 2026-12-31

### Fixed

- Windows: treat `CONIN$` and `CONOUT$` as reserved device names.
- Windows: re-apply trailing dot/space and reserved-name checks after truncating long filenames.

## 0.8.0-beta - 2026-10-11

### Fixed

- Windows: recognize superscript `COM¹`/`COM²`/`COM³` and `LPT¹`/`LPT²`/`LPT³` device names.

## 0.7.0-beta - 2025-10-01

### Changed

- Removed the `regex` dependency.
- Raised the minimum supported Rust version to 1.80.0.

## 0.6.0 - 2024-11-07

### Changed

- Replaced `lazy_static` with `std::sync::OnceLock`.
- Updated `regex` to 1.11 with reduced features.
