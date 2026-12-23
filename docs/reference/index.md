# Reference

Authoritative interface lookups for `axvora-core`. This section routes to the
real API documentation; it does not restate or fabricate API signatures.

## Public API reference

- **Published API docs** - <https://docs.rs/axvora-core>. The crate manifest
  declares this as its `documentation` URL
  (`crates/axvora-core/Cargo.toml`), and the [README](../../README.md) links it.
- **Local rustdoc** - build and open the same documentation from source:

  ```sh
  cargo doc --workspace --no-deps --open
  ```

  (`cargo doc --workspace --no-deps` is the verification form used by
  [../../AGENTS.md](../../AGENTS.md).)

## Source of truth

- `crates/axvora-core/src/lib.rs` - service contracts and the `Service` trait.
- `crates/axvora-core/src/dlp.rs` - DLP types and behavior.
- `crates/axvora-core/Cargo.toml` - package metadata and dependencies.
- `Cargo.toml` - workspace version, edition, MSRV, and lint configuration.

Every public type and behavior is required to carry rustdoc and focused tests
([../../AGENTS.md](../../AGENTS.md)); the rustdoc output is therefore the
authoritative interface reference.

## Related

- [../architecture/overview.md](../architecture/overview.md) - structure and
  invariants.
- [../security/index.md](../security/index.md) - security considerations.
- [../../CHANGELOG.md](../../CHANGELOG.md) - released changes.
