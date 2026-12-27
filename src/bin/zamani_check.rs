#![forbid(unsafe_code)]
//! `zamani-check`: parse and check Zamani source files.
//!
//! ```text
//! zamani-check FILE...
//! ```
//!
//! Each file is parsed and run through the frontend's semantic checks.
//! Problems are printed one per line as
//!
//! ```text
//! path:line:column: error[CODE]: message
//! ```
//!
//! The exit status is 0 when every file is clean, 1 when any file has an
//! error, and 2 when the command line is wrong or a file cannot be read.

use std::process::ExitCode;

use zamani_compiler::frontend::check::{check_source, CheckReport, Severity};

fn main() -> ExitCode {
    let paths: Vec<String> = std::env::args().skip(1).collect();

    if paths.is_empty() || paths.iter().any(|path| path == "-h" || path == "--help") {
        eprintln!("usage: zamani-check FILE...");
        eprintln!("Parses each Zamani source file and reports syntax and semantic errors.");
        return ExitCode::from(2);
    }

    let mut any_errors = false;
    let mut unreadable = false;

    for path in &paths {
        match std::fs::read_to_string(path) {
            Ok(source) => {
                let report = check_source(&source);
                print_report(path, &report);
                any_errors |= report.has_errors();
            }
            Err(error) => {
                eprintln!("{path}: cannot read file: {error}");
                unreadable = true;
            }
        }
    }

    if unreadable {
        ExitCode::from(2)
    } else if any_errors {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn print_report(path: &str, report: &CheckReport) {
    for diagnostic in &report.diagnostics {
        let severity = match diagnostic.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        let location = diagnostic.span.map_or_else(String::new, |span| {
            format!("{}:{}:", span.start_line(), span.start_column())
        });
        println!(
            "{path}:{location} {severity}[{}]: {}",
            diagnostic.code, diagnostic.message
        );
    }

    if report.diagnostics.is_empty() {
        println!("{path}: ok");
    }
}
