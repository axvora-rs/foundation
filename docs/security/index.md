# Security

Entry point for the security documentation of `foundation` (`axvora-core`).
This section is authoritative for this repository's threat model, trust
boundaries, and residual risks.

## Documents

- [threat-model.md](threat-model.md) - assets, trust boundaries, STRIDE threats
  with implemented controls and test evidence, and residual risks. Reviewed
  2026-12-22.

## Related policy and standards

- [../../SECURITY.md](../../SECURITY.md) - supported versions, private
  vulnerability reporting, and the dependency exception register
  (RUSTSEC-2026-0543, scoped as inactive because Chrono is absent from
  `Cargo.lock`).
- [../../AGENTS.md](../../AGENTS.md) - repository rules, including the
  `forbid(unsafe_code)` and tenant/principal trust-boundary requirements.
- [../architecture/overview.md](../architecture/overview.md) - where the
  security-relevant contracts live.

## Verification

The controls in the threat model cite unit tests in
`crates/axvora-core/src/lib.rs` and `crates/axvora-core/src/dlp.rs`. Run them
with the workspace suite:

```sh
cargo test --workspace
```

Module-boundary enforcement (a structural control) runs in the same suite and
as an example:

```sh
cargo test -p axvora-core --test boundaries
cargo run -p axvora-core --example boundary_check -- --self-test
```

## Known limitations

- DLP is pattern/heuristic detection. It reduces leakage but does not guarantee
  every secret class is caught, and it cannot inspect data that never passes
  through it.
- The crate returns a decision; callers must enforce it. Truncated scans fail
  closed under a non-reporting policy, but the crate cannot make a caller obey.
- No network, storage, or authentication surface lives here; those threats are
  owned by consuming repositories.
