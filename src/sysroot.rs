//! Sysroot JSON discovery for the `rust-docs-json` component.
//!
//! The component ships prebuilt rustdoc JSON for the standard library crates
//! under `<sysroot>/share/doc/rust/json/`. This module resolves those files
//! for reserved target names (`std`, `core`, ...). Pure utility: no
//! dependencies on resolve/model/render.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

/// Crate names shipped by the `rust-docs-json` component.
///
/// These match the `<name>.json` files exactly; `std.index` and `.rkyv`
/// sidecars in the same directory are ignored by exact-name lookup.
pub const RESERVED: [&str; 6] = ["std", "core", "alloc", "test", "proc_macro", "std_detect"];

/// Whether `name` is a sysroot crate served by the `rust-docs-json` component.
pub fn is_reserved(name: &str) -> bool {
    RESERVED.contains(&name)
}

/// Resolve the component's JSON directory for `toolchain`.
///
/// Runs `rustc +<toolchain> --print sysroot` and joins
/// `share/doc/rust/json`. Verifies the directory exists.
pub fn json_dir_for_toolchain(toolchain: &str) -> Result<PathBuf> {
    let output = std::process::Command::new("rustc")
        .arg(format!("+{toolchain}"))
        .args(["--print", "sysroot"])
        .output()
        .with_context(|| format!("Failed to run `rustc +{toolchain} --print sysroot`"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!(
            "Toolchain '{toolchain}' not available (`rustc +{toolchain} --print sysroot` failed).\n\
             Install it with: rustup toolchain install {toolchain}\n\
             rustc said: {}",
            stderr.trim()
        );
    }

    let sysroot = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let dir = Path::new(&sysroot).join("share/doc/rust/json");
    if !dir.is_dir() {
        bail!(
            "rust-docs-json component not found in toolchain '{toolchain}' \
             ({} does not exist).\n\
             Install it with: rustup component add rust-docs-json --toolchain {toolchain}",
            dir.display()
        );
    }
    Ok(dir)
}

/// Resolve `<dir>/<name>.json`, verifying the file exists.
///
/// `dir` is injectable for tests; production callers obtain it from
/// [`json_dir_for_toolchain`].
pub fn find_json(dir: &Path, name: &str) -> Result<PathBuf> {
    let path = dir.join(format!("{name}.json"));
    if path.is_file() {
        return Ok(path);
    }
    bail!(
        "No rustdoc JSON for '{name}' in {}.\n\
         Install the component with: rustup component add rust-docs-json \
         --toolchain <toolchain>",
        dir.display()
    );
}