//! Repository tasks, run as `cargo xtask <task>`.
//!
//! `models` regenerates the typed records under `crates/tango/src/models/generated/`, the decode fixtures in `crates/tango/tests/fixtures/records.json`, and `crates/tango/tests/records.rs` from the pinned inputs in `xtask/models/inputs/`, then formats them with rustfmt.
//! `pin-observed <path>` copies the shared `observed-types.pinned.json` (the JSON types prod sends for every field) into those inputs, byte for byte.
//! Both run Python scripts under `xtask/models/`, so the tasks need `python3` (3.9 or later) on `PATH`.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["models"] => models(),
        ["pin-observed", path] => pin_observed(path),
        _ => Err(
            "usage: cargo xtask models | cargo xtask pin-observed <observed-types.pinned.json>"
                .to_string(),
        ),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("xtask: {message}");
            ExitCode::FAILURE
        }
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives one level below the repository root")
        .to_path_buf()
}

/// Run one of the `xtask/models/` scripts with `arg`, returning its stdout.
fn python(script: &str, arg: &std::ffi::OsStr) -> Result<String, String> {
    let root = repo_root();
    // -B keeps __pycache__ out of the tree; -E and -s keep the user's Python environment from changing the output.
    let output = Command::new("python3")
        .args(["-B", "-E", "-s"])
        .arg(root.join("xtask/models").join(script))
        .arg(arg)
        .output()
        .map_err(|e| format!("running python3: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "{script} failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn pin_observed(path: &str) -> Result<(), String> {
    let source = std::fs::canonicalize(path).map_err(|e| format!("{path}: {e}"))?;
    print!("{}", python("pin.py", source.as_os_str())?);
    Ok(())
}

fn models() -> Result<(), String> {
    let root = repo_root();
    let stdout = python("generate.py", root.as_os_str())?;
    let written: Vec<PathBuf> = stdout
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| root.join(line))
        .collect();
    let rust_files: Vec<&PathBuf> = written
        .iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    let status = Command::new("rustfmt")
        .args(["--edition", "2021"])
        .args(&rust_files)
        .status()
        .map_err(|e| format!("running rustfmt: {e}"))?;
    if !status.success() {
        return Err("rustfmt failed on the generated files".to_string());
    }
    for path in &written {
        println!("{}", path.strip_prefix(&root).unwrap_or(path).display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    /// The generator's unit tests are Python, beside the scripts they test; this runs them under `cargo test`.
    #[test]
    fn generator_unit_tests_pass() {
        let output = super::Command::new("python3")
            .args(["-B", "-E", "-s", "-m", "unittest", "discover", "-s"])
            .arg(super::repo_root().join("xtask/models"))
            .args(["-p", "test_*.py"])
            .output()
            .expect("running python3");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
