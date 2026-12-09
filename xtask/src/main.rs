//! Repository tasks, run as `cargo xtask <task>`.
//!
//! `models` regenerates the typed records under `crates/tango/src/models/generated/`, the decode fixtures in `crates/tango/tests/fixtures/records.json`, and `crates/tango/tests/records.rs` from the pinned inputs in `xtask/models/inputs/`, then formats them with rustfmt.
//! The generator is `xtask/models/generate.py`, so the task needs `python3` (3.9 or later) on `PATH`.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let task = std::env::args().nth(1);
    let result = match task.as_deref() {
        Some("models") => models(),
        _ => Err("usage: cargo xtask models".to_string()),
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

fn models() -> Result<(), String> {
    let root = repo_root();
    // -B keeps __pycache__ out of the tree; -E and -s keep the user's Python environment from changing the output.
    let output = Command::new("python3")
        .args(["-B", "-E", "-s"])
        .arg(root.join("xtask/models/generate.py"))
        .arg(&root)
        .output()
        .map_err(|e| format!("running python3: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "the generator failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let written: Vec<PathBuf> = String::from_utf8_lossy(&output.stdout)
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
