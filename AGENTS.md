# Foundation repository instructions

- Purpose: infrastructure-independent shared Rust contracts.
- Keep public contracts small, stable, and independent from framework capabilities.
- Do not add Axum, SQLx, Redis, AI/provider SDKs, cloud clients, or application business logic.
- Prefer standard Rust types and explicit constructor injection; no global mutable context.
- Preserve `forbid(unsafe_code)`, tenant/principal trust boundaries, and source compatibility.
- Run `cargo fmt --all -- --check`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo doc --workspace --no-deps`.
- Every public type and behavior requires rustdoc and focused tests; no release or publish without authorization.

## Graph-first discovery

- Query `graphify-out/graph.json` (`graphify explain|path` from the ecosystem root) and `.harness/context/` before broad grep/read scans; verify every hit against source.
- Before trusting a graph, check freshness at the ecosystem root: `just graph-status`; rebuild stale graphs with `just graph-sync` (code-only, no LLM).
- Use `rtk <cmd>` (e.g. `rtk cargo test`, `rtk git status`) for verbose command output; check savings with `rtk gain`.
- If the same command fails twice with the same error, stop retrying it unchanged: diagnose, change approach, or report the blocker.

## Documentation

- Discovery entry point: [docs/index.md](docs/index.md) - routes architecture, reference, security, operations and implementation status.
- Update the affected document when behavior, configuration, public contracts or evidence change (documentation impact assessment).
- The ecosystem standard lives in the coordinator checkout at `docs/engineering/documentation-architecture.md`; this repository stays independently understandable.
