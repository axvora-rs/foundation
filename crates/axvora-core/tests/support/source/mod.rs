//! Line-oriented Rust source scan backing the module boundary rules.
//!
//! The scan is deliberately dependency-free and conservative: it tracks the
//! module tree, inline modules, `#[cfg(test)]` scopes, use trees, item
//! visibility and struct fields. It is not a compiler front end; the limits are
//! documented in `boundaries.rs`.

use std::collections::BTreeMap;

mod parse;
mod rules;

pub use rules::check;

use parse::{
    Visibility, field_accesses, field_decl, item_decl, module_decl, parse_uses, strip_visibility,
    struct_open,
};

/// One Rust source file together with its workspace-relative path.
#[derive(Clone, Debug)]
pub struct SourceFile {
    pub path: String,
    pub source: String,
}

#[derive(Clone)]
enum Frame {
    Module { path: Vec<String>, is_test: bool },
    Struct { module: Vec<String>, name: String },
    Other,
}

fn current_module(stack: &[Frame]) -> (Vec<String>, bool) {
    for frame in stack.iter().rev() {
        if let Frame::Module { path, is_test } = frame {
            return (path.clone(), *is_test);
        }
    }
    (Vec::new(), false)
}

struct ModuleInfo {
    visibility: Visibility,
}

struct AccessInfo {
    file: String,
    line: usize,
    module: Vec<String>,
    field: String,
}

#[derive(Default)]
pub struct Scan {
    modules: BTreeMap<Vec<String>, ModuleInfo>,
    items: BTreeMap<(Vec<String>, String), Visibility>,
    fields: BTreeMap<String, Vec<(Vec<String>, String)>>,
    uses: Vec<parse::UseInfo>,
    accesses: Vec<AccessInfo>,
}

pub fn scan(files: &[SourceFile]) -> Scan {
    let mut scan = Scan::default();
    scan.modules.insert(
        Vec::new(),
        ModuleInfo {
            visibility: Visibility::Public,
        },
    );
    for file in files {
        scan_file(file, &mut scan);
    }
    scan
}

/// Maps `crates/<crate>/src/a/b.rs` to the module path `a::b`.
fn module_path_from_file(path: &str) -> Vec<String> {
    let components: Vec<&str> = path.split('/').collect();
    let Some(src) = components.iter().position(|component| *component == "src") else {
        return Vec::new();
    };
    let mut rest: Vec<String> = components[src + 1..]
        .iter()
        .map(|component| (*component).to_owned())
        .collect();
    let Some(file) = rest.pop() else {
        return Vec::new();
    };
    let stem = file.strip_suffix(".rs").unwrap_or(&file);
    if stem != "lib" && stem != "main" && stem != "mod" {
        rest.push(stem.to_owned());
    }
    rest
}

fn scan_file(file: &SourceFile, scan: &mut Scan) {
    let base = module_path_from_file(&file.path);
    let mut stack = vec![Frame::Module {
        path: base,
        is_test: false,
    }];
    let mut pending_test = false;
    let mut use_buffer: Option<(Vec<String>, bool, usize, String)> = None;

    for (index, raw) in file.source.lines().enumerate() {
        let line_no = index + 1;
        let trimmed = raw.trim();

        if let Some((module, is_test, start, buffer)) = use_buffer.as_mut() {
            buffer.push(' ');
            buffer.push_str(trimmed);
            if trimmed.ends_with(';') {
                let (module, is_test, start) = (module.clone(), *is_test, *start);
                let statement = std::mem::take(buffer);
                parse_uses(
                    &module,
                    is_test,
                    &statement,
                    &file.path,
                    start,
                    &mut scan.uses,
                );
                use_buffer = None;
            }
            continue;
        }

        let (without_visibility, _) = strip_visibility(trimmed);
        if without_visibility.trim_start().starts_with("use ") {
            let (module, is_test) = current_module(&stack);
            if trimmed.ends_with(';') {
                parse_uses(
                    &module,
                    is_test,
                    trimmed,
                    &file.path,
                    line_no,
                    &mut scan.uses,
                );
            } else {
                use_buffer = Some((module, is_test, line_no, trimmed.to_owned()));
            }
            pending_test = false;
            continue;
        }

        if trimmed.starts_with("#[") {
            if trimmed.starts_with("#[cfg(test)]") {
                pending_test = true;
            }
            continue;
        }

        // Closing braces lead a line in rustfmt output; pop before inspecting.
        let mut rest = trimmed;
        while let Some(after) = rest.strip_prefix('}') {
            if stack.len() > 1 {
                stack.pop();
            }
            rest = after.trim_start();
            rest = rest.trim_start_matches([',', ';', ')']).trim_start();
        }
        if rest.is_empty() {
            pending_test = false;
            continue;
        }

        if let Some(decl) = module_decl(rest) {
            let (parent, _) = current_module(&stack);
            let mut path = parent;
            path.push(decl.name.to_owned());
            scan.modules.insert(
                path,
                ModuleInfo {
                    visibility: decl.visibility,
                },
            );
        }

        if matches!(stack.last(), Some(Frame::Module { .. }))
            && let Some((visibility, name)) = item_decl(rest)
        {
            let (module, _) = current_module(&stack);
            scan.items.entry((module, name)).or_insert(visibility);
        }

        let struct_name = struct_open(rest);
        if let Some(Frame::Struct { module, name }) = stack.last()
            && let Some((visibility, field)) = field_decl(rest)
            && !visibility.is_public()
        {
            scan.fields
                .entry(field)
                .or_default()
                .push((module.clone(), name.clone()));
        }

        let (module, _) = current_module(&stack);
        for field in field_accesses(rest) {
            scan.accesses.push(AccessInfo {
                file: file.path.clone(),
                line: line_no,
                module: module.clone(),
                field,
            });
        }

        let first_frame = if let Some(decl) = module_decl(rest) {
            let (parent, parent_test) = current_module(&stack);
            let mut path = parent;
            path.push(decl.name.to_owned());
            Frame::Module {
                path,
                is_test: parent_test || pending_test,
            }
        } else if let Some(name) = struct_name {
            let (module, _) = current_module(&stack);
            Frame::Struct { module, name }
        } else {
            Frame::Other
        };
        let mut opened = false;
        for character in rest.chars() {
            match character {
                '{' => {
                    stack.push(if opened {
                        Frame::Other
                    } else {
                        first_frame.clone()
                    });
                    opened = true;
                }
                '}' if stack.len() > 1 => {
                    stack.pop();
                }
                _ => {}
            }
        }
        pending_test = false;
    }
}
