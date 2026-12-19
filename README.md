<div align="center">

# AXVORA Foundation

**Infrastructure-independent shared contracts for AXVORA.**

[![crates.io](https://img.shields.io/crates/v/axvora-core?style=flat-square)](https://crates.io/crates/axvora-core)
[![docs.rs](https://img.shields.io/docsrs/axvora-core?style=flat-square)](https://docs.rs/axvora-core)
[![License](https://img.shields.io/badge/License-Apache%202.0-2563eb?style=flat-square)](LICENSE)
[![MSRV](https://img.shields.io/badge/MSRV-1.94-d97706?style=flat-square)](Cargo.toml)

[Framework](https://github.com/axvora-rs/axvora) · [Examples](https://github.com/axvora-rs/integration) · [Implementation status](https://github.com/axvora-rs/axvora/blob/master/docs/implementation-status.md)

</div>

---

The foundation repository contains infrastructure-independent contracts shared by AXVORA libraries. Its first package, `axvora-core`, defines service descriptors, lifecycle contracts, and explicitly injected service context.

## Install

```toml
[dependencies]
axvora-core = "0.0.1"
```

Requires Rust 1.94 or newer. Pre-1.0: APIs may change between minor releases (edition 2024). The 0.2 release is tracked in [CHANGELOG.md](CHANGELOG.md).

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

## Support & community

- Questions and ideas: [GitHub Discussions on axvora](https://github.com/axvora-rs/axvora/discussions)
- Bugs and docs fixes: reporting guidance in the [axvora repository](https://github.com/axvora-rs/axvora/blob/master/CONTRIBUTING.md#reporting-bugs); please check the repository-local `AGENTS.md` and the [contribution guide](https://github.com/axvora-rs/axvora/blob/master/CONTRIBUTING.md) first.
- Security issues: follow the [security policy](https://github.com/axvora-rs/axvora/blob/master/SECURITY.md); do not open a public issue with exploit details.

## License

Apache-2.0. See [LICENSE](LICENSE).

## Release notes

See [CHANGELOG.md](CHANGELOG.md) for version changes.
