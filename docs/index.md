# AXVORA Foundation documentation

Documentation discovery entry point for the `foundation` repository
(entry point: [../README.md](../README.md)).

## Purpose

`foundation` provides infrastructure-independent shared Rust contracts used by
AXVORA services. Its single crate, `axvora-core`, defines service descriptors,
lifecycle contracts, an explicitly injected service context, and bounded
data-loss-prevention (DLP) scanning. It deliberately holds no I/O authority of
its own and depends on no capability or infrastructure crate.

## Profile

**Standard.** The repository is an independent component that publishes shared
contracts, so it needs the Minimal baseline plus an architecture overview, an
API reference route, and a security section. It demonstrates two capability
triggers from the documentation standard:

- **Public API** - a published library crate with a docs.rs target.
- **Security boundary** - untrusted text and metadata cross into the crate, so
  a threat model is required and already exists.

`implementation-status.md` is *recommended* for this profile, not mandatory.
It is present at [implementation-status.md](implementation-status.md) and
records the current capability-by-capability status.

## Authority

- This repository's `docs/` is authoritative for the contracts and behavior of
  `axvora-core` within this repository's scope.
- Source code, manifests, and tests stay the authority for runtime behavior and
  declared contracts (`crates/axvora-core/`, `Cargo.toml`).
- The AXVORA framework and other capability repositories own their own
  documentation. Cross-repository policy lives in the coordinator checkout.
- [../AGENTS.md](../AGENTS.md) and [../README.md](../README.md) remain the
  repository instructions and human entry point.

## Documents

Read by need:

- **Understand the design** - [architecture/overview.md](architecture/overview.md):
  crate and module structure, public contracts, invariants.
- **Look up an API** - [reference/index.md](reference/index.md): routes to the
  published API reference and local rustdoc.
- **Assess security** - [security/index.md](security/index.md): security
  section entry point, linking the
  [threat model](security/threat-model.md).
- **Check implementation status** -
  [implementation-status.md](implementation-status.md): capability-by-capability
  implementation and verification status with cited evidence.
- **Policy and reporting** - [../SECURITY.md](../SECURITY.md): supported
  versions, private vulnerability reporting, dependency exception register.

Recommended reading order for a new contributor: this page, then
`architecture/overview.md`, then `security/index.md`, then the crate source.

## Related repositories

All are separate checkouts; links point at their current branches and are
**unreleased** (no release tag is assumed):

- [axvora](https://github.com/axvora-rs/axvora) - framework facade, CLI, and
  cross-cutting contracts (branch `master`).
- [integration](https://github.com/axvora-rs/integration) - examples and
  deployment evidence.

## Implementation and verification sources

- Implementation: `crates/axvora-core/src/lib.rs` (service contracts) and
  `crates/axvora-core/src/dlp.rs` (DLP scanning).
- Manifests: `Cargo.toml` (workspace) and `crates/axvora-core/Cargo.toml`.
- Tests: unit tests in the two source modules and the executable boundary check
  in `crates/axvora-core/tests/boundaries.rs`.
- Verification commands (declared in [../AGENTS.md](../AGENTS.md) and
  [../README.md](../README.md)):

  ```sh
  cargo fmt --all -- --check
  cargo check --workspace --all-targets
  cargo clippy --workspace --all-targets -- -D warnings
  cargo test --workspace
  cargo doc --workspace --no-deps
  cargo package -p axvora-core --allow-dirty
  ```

## Known gaps

- [implementation-status.md](implementation-status.md) records status from
  source inspection; no verification command has been executed to record run
  results, so its verification column cites tests without claiming they pass.
- Only the `security/` section existed before this migration; `architecture/`
  and `reference/` are new.
- No `concepts/` or `guides/` documents exist yet.
- Cross-repository links are labelled `unreleased` because no release tag is
  assumed for the linked repositories.

## Release

- [Version policy](version-policy.md) - declared release line and pinning guidance; ecosystem version sources are under reconciliation.
