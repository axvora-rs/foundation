//! Boundary rules applied to a completed source scan.

use super::super::Violation;
use super::Scan;

/// Resolves the leading `crate`/`self`/`super` tokens to a module path.
fn resolve_base(module: &[String], segments: &[String]) -> Option<(Vec<String>, usize)> {
    match segments.first().map(String::as_str) {
        Some("crate") => Some((Vec::new(), 1)),
        Some("self") => Some((module.to_vec(), 1)),
        Some("super") => {
            let mut base = module.to_vec();
            let mut index = 0;
            while segments.get(index).map(String::as_str) == Some("super") {
                base.pop()?;
                index += 1;
            }
            Some((base, index))
        }
        // External crates and bare paths are outside the module-boundary rules.
        _ => None,
    }
}

fn related(left: &[String], right: &[String]) -> bool {
    left.starts_with(right) || right.starts_with(left)
}

fn publicly_reachable(scan: &Scan, module: &[String]) -> bool {
    let mut prefix = Vec::new();
    for segment in module {
        prefix.push(segment.clone());
        match scan.modules.get(&prefix) {
            Some(info) if info.visibility.is_public() => {}
            _ => return false,
        }
    }
    true
}

fn render_module(module: &[String]) -> String {
    if module.is_empty() {
        "crate".to_owned()
    } else {
        format!("crate::{}", module.join("::"))
    }
}

fn render_path(segments: &[String]) -> String {
    segments.join("::")
}

pub fn check(scan: &Scan, violations: &mut Vec<Violation>) {
    for statement in &scan.uses {
        let Some((base, consumed)) = resolve_base(&statement.module, &statement.segments) else {
            continue;
        };
        let mut target = base;
        let mut index = consumed;
        while index < statement.segments.len() {
            let mut candidate = target.clone();
            candidate.push(statement.segments[index].clone());
            if scan.modules.contains_key(&candidate) {
                target = candidate;
                index += 1;
            } else {
                break;
            }
        }
        let rendered = render_path(&statement.segments);
        let location = format!("{}:{}", statement.file, statement.line);

        if statement.glob {
            if !statement.is_test {
                violations.push(Violation::new(
                    "module-glob-import",
                    &location,
                    format!(
                        "`{rendered}` glob-imports `{}`; import named contract items instead",
                        render_module(&target)
                    ),
                ));
            }
            continue;
        }

        if !related(&statement.module, &target) && !publicly_reachable(scan, &target) {
            violations.push(Violation::new(
                "module-internal-path",
                &location,
                format!(
                    "`{rendered}` reaches into non-public module `{}` from `{}`",
                    render_module(&target),
                    render_module(&statement.module)
                ),
            ));
        }

        if let [item] = &statement.segments[index..]
            && let Some(visibility) = scan.items.get(&(target.clone(), item.clone()))
            && !visibility.is_public()
            && !related(&statement.module, &target)
        {
            violations.push(Violation::new(
                "module-internal-item",
                &location,
                format!(
                    "`{rendered}` imports non-public item `{item}` from `{}`",
                    render_module(&target)
                ),
            ));
        }
    }

    for access in &scan.accesses {
        let Some(definitions) = scan.fields.get(&access.field) else {
            continue;
        };
        // Ambiguous field names are skipped: without type information the
        // receiver cannot be attributed to one struct.
        if definitions.len() != 1 {
            continue;
        }
        let (defining_module, struct_name) = &definitions[0];
        if !access.module.starts_with(defining_module) {
            violations.push(Violation::new(
                "module-private-field",
                format!("{}:{}", access.file, access.line),
                format!(
                    "field `{}` of `{struct_name}` is private to `{}`",
                    access.field,
                    render_module(defining_module)
                ),
            ));
        }
    }
}
