# Changelog

All notable changes to this project will be documented in this file.

## Unreleased

## 0.6.1 - 2026-12-31

### Fixed

- Windows: treat `CONIN$` and `CONOUT$` as reserved device names.
- Windows: recognize superscript `COM¹`/`COM²`/`COM³` and `LPT¹`/`LPT²`/`LPT³` device names.
- Windows: re-apply trailing dot/space and reserved-name checks after truncating long filenames.

## 0.6.0 - 2024-11-07

### Changed

- Replaced `lazy_static` with `std::sync::OnceLock`.
- Updated `regex` to 1.11 with reduced features.
