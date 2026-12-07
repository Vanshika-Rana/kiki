use crate::error::{KikiError, Result};
use crate::parser::{self, Diagnostic};
use std::path::Path;
use std::process::Command;

pub fn run_check(path: &str) -> Result<Vec<Diagnostic>> {
    if !Path::new(path).is_dir() {
        return Err(KikiError::NoSuchFolder(path.to_string()));
    }

    let output = Command::new("cargo")
        .args(["check", "--message-format=short"])
        .env("CARGO_TERM_COLOR", "never")
        .current_dir(path)
        .output()
        .map_err(|source| KikiError::CargoStart {
            path: path.to_string(),
            source,
        })?;

    let text = String::from_utf8_lossy(&output.stderr);
    let diagnostics = parser::parse(&text);

    if !output.status.success() && diagnostics.is_empty() {
        let first = text.lines().next().unwrap_or("unknown problem");
        return Err(KikiError::CargoFailed(first.to_string()));
    }

    Ok(diagnostics)
}
