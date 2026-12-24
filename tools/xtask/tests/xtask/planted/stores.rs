// SPDX-License-Identifier: Apache-2.0
//! Where the checkout's own installs keep what they fetched, so that a copy of it installs from there and asks no registry.

use std::path::Path;

/// Returns what tells pnpm to take the packages that the checkout's install fetched, from its store and its cache of the registry's answers, and to ask no registry.
pub(super) fn fetched() -> [(&'static str, String); 3] {
    let place = |what: &str| asked("pnpm", &[what, "path"]);
    [
        ("pnpm_config_store_dir", place("store")),
        ("pnpm_config_cache_dir", place("cache")),
        ("pnpm_config_offline", "true".to_owned()),
    ]
}

/// Returns what tells uv to take the tools that the checkout's own runs of them put in its cache, and the Python that it installed, and to ask no index.
pub(super) fn cached() -> [(&'static str, String); 3] {
    let place = |what: &str| asked("uv", &[what, "dir"]);
    [
        ("UV_CACHE_DIR", place("cache")),
        ("UV_PYTHON_INSTALL_DIR", place("python")),
        ("UV_OFFLINE", "1".to_owned()),
    ]
}

/// Returns what the checkout's pinned `program` prints, asked with `words` in the checkout's root.
fn asked(program: &str, words: &[&str]) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let bin = root.join("target/tools/bin");
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    // It runs on the pinned tools, as the checkout's install did, and not on the caller's: pnpm on the pinned Node.
    let said = std::process::Command::new(bin.join(program))
        .args(words)
        .env("PATH", &path)
        .current_dir(&root)
        .output()
        .unwrap();
    String::from_utf8(said.stdout).unwrap().trim().to_owned()
}
