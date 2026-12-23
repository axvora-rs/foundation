# Architecture overview

Structural description of the `foundation` repository: what it contains, how it
is organized, and the invariants its contracts preserve. Derived from
`Cargo.toml`, `crates/axvora-core/`, and the repository instructions in
[../../AGENTS.md](../../AGENTS.md). For the full API surface see
[../reference/index.md](../reference/index.md).

## Repository shape

`foundation` is a Cargo workspace with one member crate, `axvora-core`
(`Cargo.toml` → `members = ["crates/axvora-core"]`). There is no binary, server,
or runtime here: it is a library of shared contracts.

| Fact | Value | Source |
|---|---|---|
| Package | `axvora-core` | `crates/axvora-core/Cargo.toml` |
| Workspace version | `0.0.2`, pre-1.0 | `Cargo.toml` |
| Edition | 2024 | `Cargo.toml` |
| MSRV | 1.94 | `Cargo.toml` |
| License | Apache-2.0 | `Cargo.toml` |
| Repository | `https://github.com/axvora-rs/foundation` | `crates/axvora-core/Cargo.toml` |
| Documentation | `https://docs.rs/axvora-core` | `crates/axvora-core/Cargo.toml` |

## Layer position

The crate sits at the bottom of the AXVORA dependency graph. The boundary check
declares its allowed foundation dependencies as empty
(`DECLARED_CRATE_DEPENDENCIES = [("axvora-core", &[])]` in
`crates/axvora-core/tests/support/mod.rs`): `axvora-core` must not depend on
another foundation crate. Per [../../AGENTS.md](../../AGENTS.md), foundation must
not depend on capability repositories or concrete infrastructure, and must not
pull in Axum, SQLx, Redis, AI/provider SDKs, or cloud clients.

Runtime dependencies are limited to `async-trait`, `serde`, and `thiserror`;
`futures` and `serde_json` are dev-dependencies
(`crates/axvora-core/Cargo.toml`).

## Module structure

```text
crates/axvora-core/src/
├── lib.rs     # crate root: service contracts + `mod dlp; pub use ...`
└── dlp.rs     # bounded data-loss-prevention scanning
```

- **`lib.rs`** owns the service-contract types and the `Service` trait, and
  re-exports the DLP module's public items.
- **`dlp.rs`** owns DLP detection, policy, inspection, decision, and redaction.
  Its module documentation states that detectors return byte ranges and data
  classes only, that matched values are never stored in findings or rendered in
  errors, and that callers decide report/redact/block through an explicit policy.

## Public contracts

At a conceptual level (exact signatures live in the API reference):

**Service contracts (`lib.rs`)**

- `ServiceId` with `ServiceIdError` - a validated service identifier. It is
  non-empty and restricted to ASCII lowercase letters, digits, `.`, `-`, `_`;
  deserialization reuses the same validation.
- `ServiceDependency`, `ServiceDatabaseDependency`, `RouteContract` - declared
  startup/metadata dependencies (services, named databases, HTTP routes).
- `ServiceDescriptor` - static metadata used to validate and compose a service;
  collection fields default when deserializing.
- `ServiceContext` - a per-service, explicitly injected dependency context that
  stores typed resources by name; its `Debug` implementation redacts resource
  names and values.
- `Service` - the lifecycle trait (`descriptor`, `start`, `shutdown`) with
  default no-op hooks, documented for cancellation and repeated-shutdown
  behavior.

**DLP contracts (`dlp.rs`, re-exported from the crate root)**

- `DataClass`, `Finding` - what was detected and where (byte ranges only).
- `DlpPolicy`, `DlpAction` - bounds and the action to take for protected
  classes.
- `DlpInspection`, `DlpDecision` - the bounded scan result and the final
  allow/redact/block decision.
- `DlpError` - invalid policy, oversized input, or a non-redactable inspection.

## Invariants

- **Infrastructure independence** - no host, HTTP, database, or runtime
  dependency; capability crates depend on these contracts, not the reverse.
- **Explicit injection, no global state** - dependencies flow through
  `ServiceContext`; there is no global mutable context.
- **No I/O authority** - the crate performs no network, storage, or
  authentication work, so those threats belong to consuming repositories.
- **Fail-closed bounds** - DLP input and policy are bounded, and a truncated
  scan never claims a successful redaction or allow decision under a
  non-reporting policy.
- **`forbid(unsafe_code)`** - enforced workspace-wide through
  `[workspace.lints.rust]`.

## Executable boundary check

`crates/axvora-core/tests/boundaries.rs` (with support code in
`tests/support/`) enforces "modules own contracts and data" mechanically: crate
dependency cycles and direction violations, glob imports of foreign modules,
`use` paths into non-public modules, imports of non-public items, and
cross-module access to private struct fields. It runs as part of `cargo test`
and can also be run as an example:

```sh
cargo run -p axvora-core --example boundary_check            # check the tree
cargo run -p axvora-core --example boundary_check -- --self-test
```

The test file documents the remaining gaps that still need human review
(macro-generated code, `#[path]` modules, tuple-struct fields, and others).

## Related documentation

- [../reference/index.md](../reference/index.md) - API reference routing.
- [../security/index.md](../security/index.md) - security section.
- [../../README.md](../../README.md) - install, verification, and support.
