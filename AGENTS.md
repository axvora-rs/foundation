# Foundation repository instructions

- Purpose: infrastructure-independent shared Rust contracts.
- Keep public contracts small, stable, and independent from framework capabilities.
- Do not add Axum, SQLx, Redis, AI/provider SDKs, cloud clients, or application business logic.
- Prefer standard Rust types and explicit constructor injection; no global mutable context.
- Preserve `forbid(unsafe_code)`, tenant/principal trust boundaries, and source compatibility.
- Run `cargo fmt --all -- --check`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo doc --workspace --no-deps`.
- Every public type and behavior requires rustdoc and focused tests; no release or publish without authorization.
