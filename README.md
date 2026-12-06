# AXVORA Foundation

The foundation repository contains infrastructure-independent contracts shared by AXVORA libraries. Its first package, `axvora-core`, defines service descriptors, lifecycle contracts, and explicitly injected service context.

## Independent use

After the first authorized crates.io release (not yet published or verified as installable):

```toml
[dependencies]
axvora-core = "0.1"
```

This crate does not require the AXVORA host, HTTP server, database, or runtime. Capability crates may depend on its stable public contracts; foundation must not depend on capability repositories or concrete infrastructure.

## Verification

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
cargo doc --workspace --no-deps
cargo package -p axvora-core --allow-dirty
```

Source provenance for the initial extraction is recorded in the ecosystem migration manifest. Public releases require separate release authorization.
