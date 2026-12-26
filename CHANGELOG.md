# Changelog

All notable changes to this project are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.3] - 2026-12-26

Engineering quality & release checkpoint. Patch-line candidate on top of published `0.2.2`.

### Added

- OpenAPI route contract metadata on `RouteContract` (`operation_id`, `summary`,
  `description`, `tag`, `contract`, `params`, `request_body`, `responses`) with
  `RouteContract::new` and `RouteParamContract` / `RouteBodyContract` /
  `RouteResponseContract` types. Deserialization remains backward compatible
  via `#[serde(default)]`.

### Known limitations

- `cargo semver-checks` vs published `0.2.2` flags the added public fields
  (`constructible_struct_adds_field`): literal construction of `RouteContract`
  with only `method`/`path` no longer compiles. Ecosystem consumers construct
  via `RouteContract::new`. Recorded in the Session 7 ledger; crates.io
  publication requires a maintainer SemVer decision.

## [0.2.2] - 2026-12-24

Foundation Consolidation & Developer Adoption. Packages remain `axvora-core`.

### Changed

- Coordinated workspace version bump to `0.2.2`.

## [0.0.1] - 2026-12-19

### Added

- Initial `0.0.1` release.
- Packages: `axvora-core`.
- Initial commit (`b8293c9`).

### Changed

- Rename default branch from main to master (`5cd1d41`).

## Published crates.io artifacts (no matching tag)

- `0.1.0` - published 2026-12-06.
- `0.2.0` - published 2026-12-16.

These artifacts predate the corrected version policy. No `v0.1.0` or `v0.2.0` tag exists in this repository, and they are preserved for transparency - never yanked or deleted without explicit maintainer authorization. Their archive `.cargo_vcs_info.json` commits do not exist in this history (see `release/historical-archives.json`).

[Unreleased]: https://github.com/axvora-rs/foundation/compare/v0.2.2...HEAD
[0.2.2]: https://github.com/axvora-rs/foundation/releases/tag/v0.2.2
[0.0.1]: https://github.com/axvora-rs/foundation/releases/tag/v0.0.1
