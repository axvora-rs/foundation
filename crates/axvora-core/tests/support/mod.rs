//! Executable architecture boundary checks for the foundation workspace.
//!
//! These checks turn the composability requirement "modules own contracts and
//! data" into something a machine runs on every `cargo test`:
//!
//! * crate dependency cycles are rejected;
//! * every workspace crate must declare its layer in [`DECLARED_CRATE_DEPENDENCIES`]
//!   and may only depend on the crates listed there (direction enforcement);
//! * inside a crate, glob imports of another module are rejected outside
//!   `#[cfg(test)]` modules;
//! * a `use` path may not reach into a module that is not publicly reachable
//!   from the crate root, unless the importing module is an ancestor or
//!   descendant of it;
//! * a `use` path may not import a non-public item through a public module;
//! * private and `pub(crate)` struct fields may not be touched from outside the
//!   defining module's subtree (only unambiguous field names are checked).
//!
//! What still needs human review is documented in `boundaries.rs` next to the
//! tests. This module is intended to be included by a test target and by the
//! `boundary_check` example; it never writes to the repository.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

mod fixtures;
mod source;

pub use source::SourceFile;

/// Declared foundation crate layering.
///
/// Contracts sit at the bottom: `axvora-core` must not depend on another
/// foundation crate. When a crate is added it must be declared here, otherwise
/// the check fails closed and asks for an explicit direction decision.
pub const DECLARED_CRATE_DEPENDENCIES: &[(&str, &[&str])] = &[("axvora-core", &[])];

/// One node of the workspace crate graph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrateNode {
    pub name: String,
    pub dependencies: Vec<String>,
}

/// Everything the boundary checker inspects: the crate graph plus Rust sources.
#[derive(Clone, Debug, Default)]
pub struct Project {
    pub crates: Vec<CrateNode>,
    pub files: Vec<SourceFile>,
}

/// One rule violation, ordered deterministically.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Violation {
    pub rule: &'static str,
    pub location: String,
    pub detail: String,
}

impl Violation {
    fn new(rule: &'static str, location: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            rule,
            location: location.into(),
            detail: detail.into(),
        }
    }
}

impl Project {
    /// Loads the workspace crate graph from `cargo metadata` and the sources of
    /// every workspace member from `<package>/src`.
    pub fn load(workspace_root: &Path) -> Result<Self, String> {
        let manifest = workspace_root.join("Cargo.toml");
        let output = Command::new(env!("CARGO"))
            .arg("metadata")
            .arg("--no-deps")
            .arg("--format-version")
            .arg("1")
            .arg("--manifest-path")
            .arg(&manifest)
            .output()
            .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
        if !output.status.success() {
            return Err(format!(
                "cargo metadata failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)
            .map_err(|error| format!("invalid cargo metadata JSON: {error}"))?;

        let member_ids: BTreeSet<&str> = metadata["workspace_members"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|id| id.as_str())
            .collect();
        let packages = metadata["packages"]
            .as_array()
            .ok_or_else(|| "cargo metadata has no packages array".to_owned())?;
        let member_names: BTreeSet<String> = packages
            .iter()
            .filter(|package| {
                package["id"]
                    .as_str()
                    .is_some_and(|id| member_ids.contains(id))
            })
            .filter_map(|package| package["name"].as_str().map(str::to_owned))
            .collect();

        let mut crates = Vec::new();
        let mut files = Vec::new();
        for package in packages {
            let Some(id) = package["id"].as_str() else {
                continue;
            };
            if !member_ids.contains(id) {
                continue;
            }
            let name = package["name"]
                .as_str()
                .ok_or_else(|| "workspace package without a name".to_owned())?
                .to_owned();
            let mut dependencies: Vec<String> = package["dependencies"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|dependency| dependency["name"].as_str())
                .filter(|dependency| member_names.contains(*dependency))
                .map(str::to_owned)
                .collect();
            dependencies.sort();
            dependencies.dedup();
            crates.push(CrateNode {
                name: name.clone(),
                dependencies,
            });

            let manifest = package["manifest_path"]
                .as_str()
                .ok_or_else(|| format!("package `{name}` has no manifest path"))?;
            let src = Path::new(manifest)
                .parent()
                .ok_or_else(|| format!("package `{name}` manifest has no parent"))?
                .join("src");
            collect_sources(&src, workspace_root, &mut files)?;
        }
        crates.sort_by(|left, right| left.name.cmp(&right.name));
        files.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(Self { crates, files })
    }
}

/// Recursively collects `*.rs` files below `directory`.
fn collect_sources(
    directory: &Path,
    workspace_root: &Path,
    files: &mut Vec<SourceFile>,
) -> Result<(), String> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("cannot read {}: {error}", directory.display())),
    };
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read directory entry: {error}"))?;
        let path = entry.path();
        if path.is_dir() {
            collect_sources(&path, workspace_root, files)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let source = std::fs::read_to_string(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            let relative = path
                .strip_prefix(workspace_root)
                .map(PathBuf::from)
                .unwrap_or_else(|_| path.clone());
            files.push(SourceFile {
                path: relative.to_string_lossy().replace('\\', "/"),
                source,
            });
        }
    }
    Ok(())
}

/// Runs every boundary rule and returns the violations in deterministic order.
pub fn check(project: &Project) -> Vec<Violation> {
    let mut violations = Vec::new();
    check_crate_graph(project, &mut violations);
    let scan = source::scan(&project.files);
    source::check(&scan, &mut violations);
    violations.sort();
    violations.dedup();
    violations
}

fn check_crate_graph(project: &Project, violations: &mut Vec<Violation>) {
    let names: BTreeSet<&str> = project
        .crates
        .iter()
        .map(|krate| krate.name.as_str())
        .collect();
    let mut edges: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for krate in &project.crates {
        edges.insert(
            krate.name.as_str(),
            krate
                .dependencies
                .iter()
                .map(String::as_str)
                .filter(|dependency| names.contains(dependency))
                .collect(),
        );
    }

    let declared: BTreeMap<&str, &[&str]> = DECLARED_CRATE_DEPENDENCIES.iter().copied().collect();
    for krate in &project.crates {
        match declared.get(krate.name.as_str()) {
            Some(allowed) => {
                for dependency in &edges[krate.name.as_str()] {
                    if !allowed.contains(dependency) {
                        violations.push(Violation::new(
                            "crate-dependency-direction",
                            &krate.name,
                            format!(
                                "`{}` depends on `{dependency}` but its declared layer allows {allowed:?}",
                                krate.name
                            ),
                        ));
                    }
                }
            }
            None => violations.push(Violation::new(
                "crate-layer-undeclared",
                &krate.name,
                format!(
                    "`{}` has no entry in DECLARED_CRATE_DEPENDENCIES; declare its allowed dependencies",
                    krate.name
                ),
            )),
        }
    }

    if let Some(cycle) = find_cycle(&edges) {
        violations.push(Violation::new(
            "crate-dependency-cycle",
            cycle.join(" -> "),
            "workspace crate dependencies must be acyclic",
        ));
    }
}

/// Depth-first search returning the first dependency cycle as a node path.
fn find_cycle(edges: &BTreeMap<&str, Vec<&str>>) -> Option<Vec<String>> {
    #[derive(Clone, Copy, Eq, PartialEq)]
    enum Mark {
        Unvisited,
        Visiting,
        Done,
    }

    fn visit<'a>(
        node: &'a str,
        edges: &BTreeMap<&'a str, Vec<&'a str>>,
        marks: &mut BTreeMap<&'a str, Mark>,
        stack: &mut Vec<&'a str>,
    ) -> Option<Vec<String>> {
        match marks.get(node).copied().unwrap_or(Mark::Unvisited) {
            Mark::Done => return None,
            Mark::Visiting => {
                let start = stack.iter().position(|entry| *entry == node).unwrap_or(0);
                let mut cycle: Vec<String> = stack[start..]
                    .iter()
                    .map(|entry| (*entry).to_owned())
                    .collect();
                cycle.push(node.to_owned());
                return Some(cycle);
            }
            Mark::Unvisited => {}
        }
        marks.insert(node, Mark::Visiting);
        stack.push(node);
        for next in edges.get(node).into_iter().flatten() {
            if let Some(cycle) = visit(next, edges, marks, stack) {
                return Some(cycle);
            }
        }
        stack.pop();
        marks.insert(node, Mark::Done);
        None
    }

    let mut marks = BTreeMap::new();
    let mut stack = Vec::new();
    for node in edges.keys() {
        if let Some(cycle) = visit(node, edges, &mut marks, &mut stack) {
            return Some(cycle);
        }
    }
    None
}

/// The repository root, derived from this package's manifest directory.
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")))
}

/// Runs the checker on a synthetic violation fixture and on the real tree.
///
/// This is the `--self-test` used by the `boundary_check` example and by the
/// `self_test` integration test: it proves the checker still rejects a known
/// bad fixture and still accepts the current workspace.
pub fn self_test() -> Result<(), String> {
    let fixture = fixtures::violating();
    let violations = check(&fixture);
    for expected in [
        "module-glob-import",
        "module-internal-path",
        "module-private-field",
    ] {
        if !violations
            .iter()
            .any(|violation| violation.rule == expected)
        {
            return Err(format!(
                "self-test fixture did not trigger `{expected}`; got {violations:#?}"
            ));
        }
    }

    let cycle = fixtures::cycle();
    if !check(&cycle)
        .iter()
        .any(|violation| violation.rule == "crate-dependency-cycle")
    {
        return Err("self-test cycle fixture was not rejected".to_owned());
    }

    let project = Project::load(&workspace_root())?;
    let violations = check(&project);
    if violations.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "current tree has boundary violations: {violations:#?}"
        ))
    }
}
