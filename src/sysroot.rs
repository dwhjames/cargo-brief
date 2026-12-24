//! Sysroot JSON discovery for the `rust-docs-json` component.
//!
//! The component ships prebuilt rustdoc JSON for the standard library crates
//! under `<sysroot>/share/doc/rust/json/`. This module resolves those files
//! for reserved target names (`std`, `core`, ...). Pure utility: no
//! dependencies on resolve/model/render.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use rustdoc_types::ItemEnum;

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
pub fn find_json(dir: &Path, name: &str, toolchain: Option<&str>) -> Result<PathBuf> {
    let path = dir.join(format!("{name}.json"));
    if path.is_file() {
        return Ok(path);
    }
    match toolchain {
        Some(tc) => bail!(
            "No rustdoc JSON for '{name}' in {}.\n\
             Install the component with: rustup component add rust-docs-json \
             --toolchain {tc}",
            dir.display()
        ),
        None => bail!(
            "No rustdoc JSON for '{name}' in {}.\n\
             Install the component with: rustup component add rust-docs-json",
            dir.display()
        ),
    }
}

/// Source-level crate aliases rewritten to canonical names in sysroot JSON.
///
/// rust std declares `extern crate alloc as alloc_crate;` (library/std/src/
/// lib.rs) and spells every alloc re-export with that alias, so `Use.source`
/// strings read `alloc_crate::*`. The alias is internal build machinery and
/// meaningless to consumers.
const INTERNAL_ALIASES: [(&str, &str); 1] = [("alloc_crate", "alloc")];

/// Rewrite internal crate aliases in `Use` sources to canonical names.
///
/// A rewrite only applies when the canonical name is actually listed in the
/// crate's `external_crates` — a real crate that happens to share an alias
/// spelling is never touched.
pub fn normalize_use_sources(krate: &mut rustdoc_types::Crate) {
    let external: HashSet<&str> = krate
        .external_crates
        .values()
        .map(|c| c.name.as_str())
        .collect();
    let applicable: Vec<(&str, &str)> = INTERNAL_ALIASES
        .iter()
        .copied()
        .filter(|(_, canonical)| external.contains(canonical))
        .collect();
    if applicable.is_empty() {
        return;
    }

    for item in krate.index.values_mut() {
        let ItemEnum::Use(use_item) = &mut item.inner else {
            continue;
        };
        for &(alias, canonical) in &applicable {
            if use_item.source == alias {
                use_item.source = (*canonical).to_string();
            } else if let Some(rest) = use_item.source.strip_prefix(&format!("{alias}::")) {
                use_item.source = format!("{canonical}::{rest}");
            }
        }
    }
}
