//! Synthetic projects used by the checker self-test.

use super::{CrateNode, Project, SourceFile};

/// Synthetic crate/module tree with one of each supported violation.
pub(super) fn violating() -> Project {
    let files = [
        (
            "crates/axvora-core/src/lib.rs",
            "mod inner;\n\
             mod other;\n\
             pub use inner::Public;\n\
             pub struct Root;\n\
             \n\
             #[cfg(test)]\n\
             mod tests {\n\
                 use super::*;\n\
                 use crate::inner::*;\n\
                 #[test]\n\
                 fn accepts_test_globs() {\n\
                     let _ = Public;\n\
                 }\n\
             }\n",
        ),
        (
            "crates/axvora-core/src/inner.rs",
            "pub struct Public {\n\
                 secret: u8,\n\
             }\n\
             pub(crate) struct CrateOnly;\n\
             struct Hidden;\n\
             impl Public {\n\
                 pub fn new() -> Self {\n\
                     Self { secret: 0 }\n\
                 }\n\
             }\n",
        ),
        (
            "crates/axvora-core/src/other.rs",
            "use crate::inner::Hidden;\n\
             use crate::inner::*;\n\
             pub fn peek(value: &crate::inner::Public) -> u8 {\n\
                 value.secret\n\
             }\n",
        ),
    ];
    Project {
        crates: vec![CrateNode {
            name: "axvora-core".to_owned(),
            dependencies: Vec::new(),
        }],
        files: files
            .into_iter()
            .map(|(path, source)| SourceFile {
                path: path.to_owned(),
                source: source.to_owned(),
            })
            .collect(),
    }
}

/// Synthetic crate graph with a dependency cycle.
pub(super) fn cycle() -> Project {
    Project {
        crates: vec![
            CrateNode {
                name: "axvora-a".to_owned(),
                dependencies: vec!["axvora-b".to_owned()],
            },
            CrateNode {
                name: "axvora-b".to_owned(),
                dependencies: vec!["axvora-a".to_owned()],
            },
        ],
        files: Vec::new(),
    }
}
