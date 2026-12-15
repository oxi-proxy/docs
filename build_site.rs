---cargo
[package]
edition = "2024"
---

//! Build the English and Simplified Chinese manuals and copy the static pages
//! in `landing/` (site root, 404 and language selection).
//! Run with `cargo +nightly -Zscript build_site.rs`.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const ZENSICAL: &str = "zensical==0.1.6";
const CONFIGS: &[&str] = &["zensical.toml", "zensical.zh.toml"];

fn main() -> ExitCode {
	match run() {
		Ok(()) => ExitCode::SUCCESS,
		Err(error) => {
			eprintln!("{error}");
			ExitCode::FAILURE
		}
	}
}

fn run() -> Result<(), Box<dyn Error>> {
	let root = repo_root();
	for config in CONFIGS {
		run_zensical(&root, config)?;
	}

	copy_dir(&root.join("landing"), &root.join("site"))
}

fn copy_dir(src: &Path, dst: &Path) -> Result<(), Box<dyn Error>> {
	std::fs::create_dir_all(dst)?;
	for entry in std::fs::read_dir(src)? {
		let from = entry?.path();
		let Some(name) = from.file_name() else {
			continue;
		};
		let to = dst.join(name);
		if from.is_dir() {
			copy_dir(&from, &to)?;
		} else {
			std::fs::copy(&from, &to).map_err(|error| {
				format!(
					"failed to copy {} to {}: {error}",
					from.display(),
					to.display()
				)
			})?;
		}
	}
	Ok(())
}

fn run_zensical(root: &Path, config: &str) -> Result<(), Box<dyn Error>> {
	let mut command = Command::new("uvx");
	command.current_dir(root);
	if cfg!(windows) {
		command.args(["--with", "tzdata"]);
	}
	command.args([ZENSICAL, "build", "--clean", "--strict", "-f", config]);

	let status = command.status().map_err(|error| {
		format!(
			"failed to execute `uvx` for {config} (ensure `uv` is installed and on PATH): {error}"
		)
	})?;
	if !status.success() {
		return Err(format!("zensical build failed for {config} with status {status}").into());
	}
	Ok(())
}

fn repo_root() -> PathBuf {
	if let Ok(dir) = std::env::var("CARGO_MANIFEST_DIR") {
		let root = PathBuf::from(dir);
		if let Ok(canonical) = root.canonicalize() {
			return canonical;
		}
		return root;
	}
	std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}
