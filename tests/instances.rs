use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn run_on_dir(dir: &Path) {
    eprintln!("Running `{}`", dir.display());
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read dir {}: {e}", dir.display()))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("xml"))
        .collect();
    files.sort();

    assert!(!files.is_empty(), "no .xml file found in {}", dir.display());

    let mut failures = Vec::new();

    for path in &files {
        let output = Command::new("cargo")
            .args(["run", "--", path.to_str().unwrap()])
            .output()
            .expect("failed to run");

        if !output.status.success() {
            failures.push(format!(
                "{}\nstdout: {}\nstderr: {}",
                path.display(),
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr),
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "{} / {} files failed:\n\n{}",
        failures.len(),
        files.len(),
        failures.join("\n---\n")
    );
    eprintln!("{} files OK", files.len());
}

#[test]
fn test_dir_instances() {
    run_on_dir(&Path::new("instances"));
}