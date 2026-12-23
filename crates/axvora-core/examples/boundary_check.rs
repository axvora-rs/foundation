//! Runs the executable module-boundary check.
//!
//! `cargo run -p axvora-core --example boundary_check` checks the current tree.
//! `cargo run -p axvora-core --example boundary_check -- --self-test` also proves
//! the checker still rejects a synthetic violation fixture.

#[path = "../tests/support/mod.rs"]
mod support;

fn main() {
    let argument = std::env::args().nth(1);
    let result = match argument.as_deref() {
        None => run_check(),
        Some("--self-test") => support::self_test(),
        Some(other) => {
            eprintln!("unknown argument `{other}`; supported: --self-test");
            std::process::exit(2);
        }
    };
    match result {
        Ok(()) => println!("boundary check passed"),
        Err(error) => {
            eprintln!("boundary check failed: {error}");
            std::process::exit(1);
        }
    }
}

fn run_check() -> Result<(), String> {
    let project = support::Project::load(&support::workspace_root())?;
    let violations = support::check(&project);
    if violations.is_empty() {
        return Ok(());
    }
    for violation in &violations {
        eprintln!(
            "{} {}: {}",
            violation.rule, violation.location, violation.detail
        );
    }
    Err(format!("{} boundary violation(s)", violations.len()))
}
