// SPDX-License-Identifier: Apache-2.0
//! The rules of ours that read a module: its Terraform providers, each required with a lower bound and pinned by its lock (TF-001); the modules that it calls, each in its own folder (TF-002); its tests, which plan (TF-003); and that it has one (TF-004).
//!
//! What a module calls and what its tests run are read from its files as `terraform fmt` lays them out, which `layout` holds: a block at the start of a line, and its attributes two spaces in. What it requires is Terraform's own answer, `terraform providers`, of a copy of the module with no lock, once Terraform has installed the modules that it calls from their folders.

use std::fs;
use std::path::Path;
use std::process::Output;

use super::{Module, Sealed};
use crate::checks::tree;
use crate::finding::{Failure, Finding, sentence};
use crate::registry;

/// The name of a module's lock.
const LOCK: &str = ".terraform.lock.hcl";

/// The address that opens each Terraform provider that is Terraform's own, which no lock names.
const BUILT_IN: &str = "terraform.io/builtin/";

/// Returns a finding for each fault of a module that the rules of ours name.
pub(super) fn check(
    root: &Path,
    sealed: &Sealed,
    modules: &[Module],
) -> Result<Vec<Finding>, Failure> {
    let mut found = Vec::new();
    for module in modules {
        let called = calls(root, module)?;
        if called.is_empty() {
            found.extend(pinned(root, sealed, module)?);
        }
        found.extend(called);
        found.extend(planned(root, module)?);
    }
    Ok(found)
}

/// Returns whether a module can be initialised with no registry: it calls no module outside its folder, and its lock pins each Terraform provider that it requires.
pub(super) fn ready(root: &Path, sealed: &Sealed, module: &Module) -> Result<bool, Failure> {
    Ok(calls(root, module)?.is_empty() && pinned(root, sealed, module)?.is_empty())
}

/// Returns a finding of TF-002 for each `source` of a `module` block of the module that is no folder `./…` within its own, which climbs out of it nowhere.
fn calls(root: &Path, module: &Module) -> Result<Vec<Finding>, Failure> {
    let mut found = Vec::new();
    for file in &module.code {
        for block in blocks(&read(root, file)?, "module") {
            let sources = block.attributes.iter().filter(|(key, _)| key == "source");
            for (_, value) in sources {
                let within = value.starts_with("./") && !value.split('/').any(|part| part == "..");
                if !within {
                    let what = format!(
                        "the module `{}` is called from `{value}`, which is no folder of this module's own",
                        block.name
                    );
                    found.push(finding("TF-002", (file, block.line), &what)?);
                }
            }
        }
    }
    Ok(found)
}

/// Returns a finding of TF-003 for each `run` of the module's tests that holds no `command = plan`, and of TF-004 where it has no test.
fn planned(root: &Path, module: &Module) -> Result<Vec<Finding>, Failure> {
    if module.tests.is_empty() {
        let what = "the module holds no test: no file `<name>.tftest.hcl` in its folder or in its `tests/`";
        return Ok(vec![finding("TF-004", (&module.folder, 1), what)?]);
    }
    let mut found = Vec::new();
    for file in &module.tests {
        for block in blocks(&read(root, file)?, "run") {
            let plans = block
                .attributes
                .iter()
                .any(|(key, value)| key == "command" && value == "plan");
            if !plans {
                let what = format!(
                    "the run `{}` holds no `command = plan`, so it applies what it plans",
                    block.name
                );
                found.push(finding("TF-003", (file, block.line), &what)?);
            }
        }
    }
    Ok(found)
}

/// Returns a finding of TF-001 for each Terraform provider that the module requires, beside Terraform's own, that it requires with no lower bound, or that its lock does not pin by a version and its hashes. Where Terraform cannot say what the module requires, it names none: `validate` names why.
fn pinned(root: &Path, sealed: &Sealed, module: &Module) -> Result<Vec<Finding>, Failure> {
    let got = unlocked(root, sealed, module, &["get", "-no-color"])?;
    if !got.status.success() {
        return Ok(Vec::new());
    }
    let listed = unlocked(root, sealed, module, &["providers", "-no-color"])?;
    if !listed.status.success() {
        return Ok(Vec::new());
    }
    let lock = format!("{}/{LOCK}", module.folder);
    let locked = locks(&fs::read_to_string(root.join(&lock)).unwrap_or_default());
    let mut found = Vec::new();
    for (provider, bound) in required(&String::from_utf8_lossy(&listed.stdout)) {
        if !lower(&bound) {
            let what = format!(
                "the Terraform provider `{provider}` is required with no lower bound, as `>= <version>`, but as `{bound}`"
            );
            found.push(finding("TF-001", (&module.folder, 1), &what)?);
        }
        if !locked
            .iter()
            .any(|(named, pinned)| *named == provider && *pinned)
        {
            let what = format!(
                "the lock does not pin the Terraform provider `{provider}` by a version and its hashes"
            );
            found.push(finding("TF-001", (&lock, 1), &what)?);
        }
    }
    Ok(found)
}

/// Runs Terraform with `words` in a copy of `module`'s folder, in the run's own, that holds each of its files that git lists but its lock, and returns how it ended. Terraform lists what a module requires only once it has installed what its lock names, which no check does for a module that this rule refuses; with no lock, it lists it from the files alone.
fn unlocked(
    root: &Path,
    sealed: &Sealed,
    module: &Module,
    words: &[&str],
) -> Result<Output, Failure> {
    let named = format!("{}-unlocked", module.folder.replace('/', "-"));
    let copy = sealed.own.path().join(&named);
    if !copy.is_dir() {
        let inside = format!("{}/", module.folder);
        for file in tree::files(root, &[&format!(":(literal){inside}")])?.files {
            let Some(within) = file.strip_prefix(&inside).filter(|within| *within != LOCK) else {
                continue;
            };
            let to = copy.join(within);
            let made = to.parent().map_or(Ok(()), fs::create_dir_all);
            made.and_then(|()| fs::copy(root.join(&file), &to))
                .map_err(|error| {
                    let what = format!("`{file}` cannot be copied into `target/xtask`: {error}");
                    Failure::new(
                        "xtask",
                        &what,
                        "make `target/xtask` a folder that can be written to",
                    )
                })?;
        }
    }
    let at = format!("-chdir={}", copy.display());
    let words: Vec<&str> = std::iter::once(at.as_str())
        .chain(words.iter().copied())
        .collect();
    sealed.run(root, ("terraform", &words), &named)
}

/// Returns each Terraform provider that `terraform providers` names, but Terraform's own, with the constraint that it is required with, once each.
fn required(listed: &str) -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = listed
        .lines()
        .filter_map(|line| {
            let (_, after) = line.split_once("provider[")?;
            let (provider, bound) = after.split_once(']')?;
            Some((provider.to_owned(), bound.trim().to_owned()))
        })
        .filter(|(provider, _)| !provider.starts_with(BUILT_IN))
        .collect();
    all.sort();
    all.dedup();
    all
}

/// Returns whether a constraint names a lower bound, `>=` or `~>`, and no exact version.
fn lower(bound: &str) -> bool {
    let parts: Vec<&str> = bound.split(',').map(str::trim).collect();
    let exact = |part: &&str| {
        part.starts_with('=') || part.starts_with(|first: char| first.is_ascii_digit())
    };
    parts
        .iter()
        .any(|part| part.starts_with(">=") || part.starts_with("~>"))
        && !parts.iter().any(exact)
}

/// Returns each Terraform provider of a lock, as Terraform writes it, with whether its block gives it a version and a hash.
fn locks(lock: &str) -> Vec<(String, bool)> {
    let mut all: Vec<(String, bool, bool)> = Vec::new();
    for line in lock.lines() {
        if let Some(provider) = opened(line, "provider") {
            all.push((provider, false, false));
            continue;
        }
        let Some(last) = all.last_mut() else { continue };
        let said = line.trim();
        last.1 |= said
            .split_once('=')
            .is_some_and(|(key, value)| key.trim() == "version" && value.trim().len() > 2);
        last.2 |= said.starts_with("\"h1:") || said.starts_with("\"zh:");
    }
    all.into_iter()
        .map(|(provider, version, hash)| (provider, version && hash))
        .collect()
}

/// A block of a file of Terraform, at the start of a line.
struct Block {
    /// The line that opens it, from 1.
    line: u32,
    /// Its name, its one label.
    name: String,
    /// The key and the value of each attribute at its first level, the value without its quotes.
    attributes: Vec<(String, String)>,
}

/// Returns each block of `kind` in `text`, as `terraform fmt` lays it out: opened at the start of a line, closed by a line `}`, and its attributes two spaces in.
fn blocks(text: &str, kind: &str) -> Vec<Block> {
    let mut all: Vec<Block> = Vec::new();
    let mut inside = false;
    for (line, said) in (1..).zip(text.lines()) {
        if let Some(name) = opened(said, kind) {
            all.push(Block {
                line,
                name,
                attributes: Vec::new(),
            });
            inside = true;
            continue;
        }
        if said == "}" {
            inside = false;
        }
        let first = said
            .strip_prefix("  ")
            .filter(|rest| !rest.starts_with(' '));
        let pair = first.and_then(|rest| rest.split_once('='));
        if let (true, Some(block), Some((key, value))) = (inside, all.last_mut(), pair) {
            let value = value.trim().trim_matches('"').to_owned();
            block.attributes.push((key.trim().to_owned(), value));
        }
    }
    all
}

/// Returns the name of the block of `kind` that `line` opens at its start, as `<kind> "<name>" {`.
fn opened(line: &str, kind: &str) -> Option<String> {
    let rest = line.strip_prefix(kind)?.strip_prefix(" \"")?;
    let (name, after) = rest.split_once('"')?;
    (after.trim() == "{").then(|| name.to_owned())
}

/// Returns the text of `file`, from the root.
fn read(root: &Path, file: &str) -> Result<String, Failure> {
    fs::read_to_string(root.join(file)).map_err(|error| {
        let what = format!("`{file}` cannot be read: {error}");
        Failure::new("xtask", &what, "see that it can be read")
    })
}

/// Returns a finding of `rule` at `place`.
fn finding(rule: &str, (path, line): (&str, u32), what: &str) -> Result<Finding, Failure> {
    Ok(Finding {
        path: path.to_owned(),
        line,
        rule: rule.to_owned(),
        message: sentence(what),
        fix: registry::fix(rule)?,
    })
}
