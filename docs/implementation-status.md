# Implementation status

| Field | Value |
|---|---|
| Repository | `foundation` |
| Scope | `axvora-core` (workspace member `crates/axvora-core`): service contracts, injected service context, DLP scanning |
| Profile | Standard (public API and security-boundary capability triggers) |
| Snapshot date | 2026-12-23 |
| Authority | Summary of source, tests, and manifests; those remain authoritative for behavior and declared contracts (DA-K3) |

This document records the actual state of the repository at the snapshot date.
It is not a roadmap (DA-I4): planned work belongs in `plans/`. Status claims
summarize and link the authoritative sources rather than replacing them.

## Status model

Only the dimensions this repository needs are used (DA-K2).

- **Implementation** - `planned`, `partial`, `implemented`, `deprecated`,
  `removed`.
- **Verification** - `unverified`, `partially verified`, `verified`.
  - `verified` is used only when a test was executed and its result recorded.
    **No test was executed to produce this snapshot**, so no row is `verified`.
  - `partially verified` means a focused unit test or doctest exists and is
    cited, but no run result is recorded here. It does not assert that the test
    currently passes.
  - `unverified` means no focused test or recorded evidence exists; the
    capability is known from source inspection only.

Declared verification commands are listed in
[index.md](index.md#implementation-and-verification-sources) and
[../AGENTS.md](../AGENTS.md); none was run for this snapshot.

## Service contracts and context

| Capability | Implementation | Verification | Evidence | Source |
|---|---|---|---|---|
| `ServiceId` construction and shape validation (`ServiceId::new`, `ServiceIdError`) | implemented | partially verified | Unit tests `service_id_accepts_lowercase_dotted_names`, `service_id_rejects_empty_uppercase_and_separators`; doctest on `ServiceId::new` | `crates/axvora-core/src/lib.rs` |
| `ServiceId` Serde round-trip and `Display` | implemented | partially verified | Unit tests `service_id_deserialization_validates`, `service_id_serializes_as_a_bare_string` | `crates/axvora-core/src/lib.rs` |
| `ServiceDependency` required/optional constructors | implemented | partially verified | Unit test `dependency_constructors_set_optionality` | `crates/axvora-core/src/lib.rs` |
| `ServiceDatabaseDependency` required/optional constructors | implemented | partially verified | Unit test `database_dependency_constructors_set_optionality` | `crates/axvora-core/src/lib.rs` |
| `RouteContract` route metadata contract | implemented | unverified | Serde-derived data struct only; no focused test | `crates/axvora-core/src/lib.rs` |
| `ServiceDescriptor` composition and Serde defaults | implemented | partially verified | Unit test `descriptor_starts_empty_and_defaults_deserialize` | `crates/axvora-core/src/lib.rs` |
| `ServiceContext` typed resource injection, replacement, lookup | implemented | partially verified | Unit tests `context_returns_only_matching_name_and_type`, `context_replacing_a_resource_keeps_the_latest_value`; doctest on `ServiceContext::resource` | `crates/axvora-core/src/lib.rs` |
| `ServiceContext` `Debug` redaction of resource names and values | implemented | partially verified | Unit test `context_debug_redacts_resource_names_and_values` | `crates/axvora-core/src/lib.rs` |
| `Service` lifecycle trait with default no-op hooks | implemented | partially verified | Unit test `default_lifecycle_hooks_are_noops` | `crates/axvora-core/src/lib.rs` |
| `Service` cancellation and repeated-shutdown contract | partial | unverified | Documented in the `Service` rustdoc only; no test exercises cancellation or repeated shutdown | `crates/axvora-core/src/lib.rs` |

## Data-loss prevention

| Capability | Implementation | Verification | Evidence | Source |
|---|---|---|---|---|
| Detection of `Email`, `CreditCard`, `Iban`, `ApiKey`, `PrivateKey` | implemented | partially verified | Unit test `detects_each_supported_class_without_retaining_values`; private-key block path in `private_key_blocks_are_detected_and_redacted` | `crates/axvora-core/src/dlp.rs` |
| Checksum validation (Luhn for cards, mod-97 for IBAN) | implemented | partially verified | Unit test `rejects_invalid_checksums_and_keeps_valid_ones` | `crates/axvora-core/src/dlp.rs` |
| Policy construction and bounds (`DlpPolicy::new`, `strict`, `Default`) | implemented | partially verified | Unit test `input_and_policy_bounds_are_enforced` | `crates/axvora-core/src/dlp.rs` |
| Bounded inspection with non-overlap, truncation, and overflow tracking | implemented | partially verified | Unit tests `truncation_blocks_redaction_instead_of_claiming_success`, `protected_match_after_the_limit_still_blocks` | `crates/axvora-core/src/dlp.rs` |
| Decision resolution (`Allow`, `Redact`, `Block`) | implemented | partially verified | Unit test `policy_decides_report_redact_and_block` | `crates/axvora-core/src/dlp.rs` |
| Redaction with class-labelled placeholders | implemented | partially verified | Unit test `private_key_blocks_are_detected_and_redacted`; refusal case in `truncation_blocks_redaction_instead_of_claiming_success` | `crates/axvora-core/src/dlp.rs` |
| Finding non-disclosure (matched values never stored or rendered) | implemented | partially verified | Assertions in `detects_each_supported_class_without_retaining_values`; placeholder-only output in `private_key_blocks_are_detected_and_redacted` | `crates/axvora-core/src/dlp.rs` |

## Workspace and structural controls

| Capability | Implementation | Verification | Evidence | Source |
|---|---|---|---|---|
| Workspace-wide `forbid(unsafe_code)` | implemented | unverified | `[workspace.lints.rust] unsafe_code = "forbid"`; no check run recorded | `Cargo.toml` |
| Infrastructure-free dependency posture | implemented | unverified | Runtime dependencies `async-trait`, `serde`, `thiserror`; dev-dependencies `futures`, `serde_json`; empty declared foundation dependency list in the boundary support code | `crates/axvora-core/Cargo.toml`, `crates/axvora-core/tests/support/mod.rs` |
| Executable module-boundary check (test suite and example) | implemented | partially verified | Tests `current_tree_respects_module_boundaries`, `self_test_rejects_a_synthetic_violation`; runnable as example `boundary_check` | `crates/axvora-core/tests/boundaries.rs`, `crates/axvora-core/examples/boundary_check.rs` |
| Packaging metadata for docs.rs publication | implemented | unverified | `documentation`, `repository`, `license`, `rust-version` fields; `cargo package` not run | `crates/axvora-core/Cargo.toml` |
| Rustdoc coverage of public contracts | partial | unverified | Several public fields and enum variants carry no doc comment (for example `ServiceDependency::service`, the `DataClass` variants); `cargo doc` not run | `crates/axvora-core/src/lib.rs`, `crates/axvora-core/src/dlp.rs` |

## Notes

- No capability is `deprecated` or `removed` at this snapshot.
- No row is `planned`: this file records existing state, and planned work is
  tracked in plans (DA-I4).
- The documented security controls and their test evidence are owned by
  [security/threat-model.md](security/threat-model.md); this file does not
  restate their guarantees.
- Architecture and module structure are described in
  [architecture/overview.md](architecture/overview.md).
