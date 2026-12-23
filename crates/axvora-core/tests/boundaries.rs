//! Executable module-boundary check for the foundation workspace.
//!
//! The check enforces V-COMP-02 ("modules own contracts and data") mechanically:
//! crate dependency cycles and direction violations, glob imports of foreign
//! modules, `use` paths into non-public modules, imports of non-public items and
//! cross-module access to private struct fields. Run it with
//! `cargo test -p axvora-core --test boundaries` (part of the normal suite) or
//! `cargo run -p axvora-core --example boundary_check [-- --self-test]`.
//!
//! Remaining gaps that still need review: macro-generated code, `#[path]`
//! modules, tuple-struct fields (`.0`), struct-literal initialization of foreign
//! fields, destructuring, type-inferred receivers, trait method internals,
//! `pub(crate)` function *calls* through re-exported names, and external crate
//! internals. Field checks are skipped for ambiguous field names.

#[path = "support/mod.rs"]
mod support;

use support::{Project, check, self_test, workspace_root};

#[test]
fn current_tree_respects_module_boundaries() {
    let project = Project::load(&workspace_root()).unwrap_or_else(|error| panic!("{error}"));
    let violations = check(&project);
    assert!(
        violations.is_empty(),
        "module boundary violations:\n{violations:#?}"
    );
}

#[test]
fn self_test_rejects_a_synthetic_violation() {
    self_test().unwrap_or_else(|error| panic!("{error}"));
}
