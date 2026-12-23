//! Line parsing helpers for the module boundary scan.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Visibility {
    Public,
    Crate,
    Private,
}

impl Visibility {
    pub(super) fn is_public(self) -> bool {
        self == Self::Public
    }
}

/// Splits an optional `pub`/`pub(...)` prefix from the rest of a line.
pub(super) fn strip_visibility(line: &str) -> (&str, Visibility) {
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed.strip_prefix("pub(")
        && let Some(end) = rest.find(')')
    {
        return (&rest[end + 1..], Visibility::Crate);
    }
    if let Some(rest) = trimmed.strip_prefix("pub") {
        if rest.is_empty() {
            return ("", Visibility::Public);
        }
        if rest.starts_with(char::is_whitespace) {
            return (rest, Visibility::Public);
        }
    }
    (trimmed, Visibility::Private)
}

pub(super) struct ModuleDecl<'a> {
    pub(super) visibility: Visibility,
    pub(super) name: &'a str,
}

pub(super) fn module_decl(line: &str) -> Option<ModuleDecl<'_>> {
    let (rest, visibility) = strip_visibility(line);
    let after = rest.trim_start().strip_prefix("mod ")?;
    let name_end = identifier_end(after);
    if name_end == 0 {
        return None;
    }
    let tail = after[name_end..].trim_start();
    if !tail.starts_with('{') && !tail.starts_with(';') {
        return None;
    }
    Some(ModuleDecl {
        visibility,
        name: &after[..name_end],
    })
}

fn identifier_end(text: &str) -> usize {
    text.find(|character: char| !(character.is_alphanumeric() || character == '_'))
        .unwrap_or(text.len())
}

pub(super) fn item_decl(line: &str) -> Option<(Visibility, String)> {
    let (rest, visibility) = strip_visibility(line);
    let mut rest = rest.trim_start();
    for qualifier in ["async ", "unsafe "] {
        if let Some(after) = rest.strip_prefix(qualifier) {
            rest = after.trim_start();
        }
    }
    if let Some(after) = rest.strip_prefix("const ")
        && after.trim_start().starts_with("fn ")
    {
        rest = after.trim_start();
    }
    let keyword = [
        "fn ",
        "struct ",
        "enum ",
        "trait ",
        "type ",
        "const ",
        "static ",
        "union ",
        "macro_rules!",
    ]
    .into_iter()
    .find(|keyword| rest.starts_with(keyword))?;
    let after = rest[keyword.len()..].trim_start();
    let end = identifier_end(after);
    if end == 0 {
        return None;
    }
    Some((visibility, after[..end].to_owned()))
}

/// Returns the struct name when the line opens a braced struct definition.
pub(super) fn struct_open(line: &str) -> Option<String> {
    let (rest, _) = strip_visibility(line);
    let after = rest.trim_start().strip_prefix("struct ")?;
    let end = identifier_end(after);
    if end == 0 || !line.contains('{') {
        return None;
    }
    Some(after[..end].to_owned())
}

pub(super) fn field_decl(line: &str) -> Option<(Visibility, String)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("#[") {
        return None;
    }
    let (rest, visibility) = strip_visibility(line);
    let rest = rest.trim_start();
    let colon = rest.find(':')?;
    let name = rest[..colon].trim();
    if name.is_empty()
        || !name
            .chars()
            .all(|character| character.is_alphanumeric() || character == '_')
    {
        return None;
    }
    Some((visibility, name.to_owned()))
}

/// One expanded entry of a `use` tree.
pub(super) struct UseInfo {
    pub(super) file: String,
    pub(super) line: usize,
    pub(super) module: Vec<String>,
    pub(super) segments: Vec<String>,
    pub(super) glob: bool,
    pub(super) is_test: bool,
}

pub(super) fn parse_uses(
    module: &[String],
    is_test: bool,
    statement: &str,
    file: &str,
    line: usize,
    out: &mut Vec<UseInfo>,
) {
    let (rest, _) = strip_visibility(statement.trim());
    let Some(body) = rest.trim_start().strip_prefix("use ") else {
        return;
    };
    let body = body.trim_end().trim_end_matches(';').trim();
    let mut paths = Vec::new();
    expand_use_tree(Vec::new(), body, &mut paths);
    for (segments, glob) in paths {
        out.push(UseInfo {
            file: file.to_owned(),
            line,
            module: module.to_vec(),
            segments,
            glob,
            is_test,
        });
    }
}

fn expand_use_tree(prefix: Vec<String>, tree: &str, out: &mut Vec<(Vec<String>, bool)>) {
    for part in split_top_level(tree, ',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let part = match part.find(" as ") {
            Some(index) => part[..index].trim(),
            None => part,
        };
        if let Some(open) = part.find('{') {
            let head = part[..open].trim().trim_end_matches("::").trim();
            let close = part.rfind('}').unwrap_or(part.len());
            let mut next = prefix.clone();
            if !head.is_empty() {
                next.extend(split_path(head));
            }
            expand_use_tree(next, &part[open + 1..close], out);
        } else if part == "*" {
            out.push((prefix.clone(), true));
        } else if part == "self" {
            out.push((prefix.clone(), false));
        } else {
            let mut segments = prefix.clone();
            segments.extend(split_path(part));
            let glob = segments.last().is_some_and(|segment| segment == "*");
            if glob {
                segments.pop();
            }
            out.push((segments, glob));
        }
    }
}

fn split_top_level(text: &str, separator: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0;
    for (index, character) in text.char_indices() {
        match character {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if character == separator && depth == 0 {
            parts.push(&text[start..index]);
            start = index + character.len_utf8();
        }
    }
    parts.push(&text[start..]);
    parts
}

fn split_path(path: &str) -> Vec<String> {
    path.split("::")
        .map(str::trim)
        .filter(|segment| !segment.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Extracts `.field` accesses, ignoring method calls and numeric tuple fields.
pub(super) fn field_accesses(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
    let mut fields = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'.' {
            index += 1;
            continue;
        }
        if bytes.get(index + 1) == Some(&b'.') {
            index += 2;
            continue;
        }
        let mut end = index + 1;
        if end >= bytes.len() || !(bytes[end].is_ascii_alphabetic() || bytes[end] == b'_') {
            index += 1;
            continue;
        }
        while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
            end += 1;
        }
        let name = &line[index + 1..end];
        let mut after = end;
        while after < bytes.len() && bytes[after].is_ascii_whitespace() {
            after += 1;
        }
        if bytes.get(after) != Some(&b'(') {
            fields.push(name.to_owned());
        }
        index = end;
    }
    fields
}
