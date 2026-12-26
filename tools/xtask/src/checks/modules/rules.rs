// SPDX-License-Identifier: Apache-2.0
//! The rules of ours that read a module: its Terraform providers, each required with a lower bound and pinned by its lock (TF-001); the modules that it calls, each in its own folder (TF-002); its tests, which plan (TF-003); that it has one (TF-004); and that none of its files is in JSON (TF-005).
//!
//! What a module calls, what its tests run and what its lock names are read from its files by a parser of Terraform's language ([`source`]), and a file that it refuses is a finding of the rule that would read it, so that none passes unread. What it requires is Terraform's own answer, `terraform providers`, of a copy of the module with no lock, once Terraform has installed the modules that it calls from their folders.

use std::fs;
use std::path::Path;

use super::source::{self, Block, Unread, Value};
use super::{Listed, Module, Over, Sealed};
use crate::finding::{Failure, Finding, sentence};
use crate::registry;

/// The name of a module's lock.
pub(super) const LOCK: &str = ".terraform.lock.hcl";

/// The address that opens each Terraform provider that is Terraform's own, which no lock names.
const BUILT_IN: &str = "terraform.io/builtin/";

/// Returns a finding for each fault of a module that the rules of ours name.
pub(super) fn check(
    root: &Path,
    sealed: &Sealed,
    listed: &Listed,
) -> Result<Vec<Finding>, Failure> {
    let mut found = Vec::new();
    for file in &listed.json {
        let what =
            "the file is in Terraform's language as JSON, which the rules of ours do not read";
        found.push(finding("TF-005", (file, 1), what)?);
    }
    for module in &listed.modules {
        found.extend(calls(root, module)?);
        if closed(root, (listed, module))? {
            found.extend(pinned(root, sealed, module)?);
        }
        found.extend(planned(root, module)?);
    }
    Ok(found)
}

/// Returns whether a module can be initialised with no registry, and its tests run with nothing made: it is closed, each of its runs plans, and its lock pins each Terraform provider that it requires.
pub(super) fn ready(
    root: &Path,
    sealed: &Sealed,
    (listed, module): (&Listed, &Module),
) -> Result<bool, Failure> {
    let applies = planned(root, module)?
        .iter()
        .any(|one| one.rule == "TF-003");
    Ok(!applies && closed(root, (listed, module))? && pinned(root, sealed, module)?.is_empty())
}

/// Returns whether Terraform can read a module and reach nothing outside its folder: the rules of ours read each of its files, and it calls no module elsewhere.
fn closed(root: &Path, (listed, module): (&Listed, &Module)) -> Result<bool, Failure> {
    let inside = format!("{}/", module.folder);
    let unread = listed.json.iter().any(|file| file.starts_with(&inside));
    Ok(!unread && calls(root, module)?.is_empty())
}

/// Returns a finding of TF-002 for each `module` block of the module whose `source` is no folder `./…` within its own, which climbs out of it nowhere; and for each of its files that cannot be read.
fn calls(root: &Path, module: &Module) -> Result<Vec<Finding>, Failure> {
    let mut found = Vec::new();
    for file in &module.code {
        let blocks = match source::read(&read(root, file)?) {
            Ok(blocks) => blocks,
            Err(refused) => {
                found.push(unread("TF-002", file, &refused, "what it calls")?);
                continue;
            }
        };
        for block in source::every(&blocks, "module") {
            let Some(source) = block.says("source") else {
                continue;
            };
            let from = source.text().unwrap_or("a value to work out");
            let within = from.starts_with("./") && !from.split('/').any(|part| part == "..");
            if !within {
                let what = format!(
                    "the module `{}` is called from `{from}`, which is no folder of this module's own",
                    block.label(0)
                );
                found.push(finding("TF-002", (file, block.line), &what)?);
            }
        }
    }
    Ok(found)
}

/// Returns a finding of TF-003 for each `run` of the module's tests that holds no `command = plan`, and for each of its files of tests that cannot be read; and of TF-004 where it has no file of tests, or none of them holds a `run`.
fn planned(root: &Path, module: &Module) -> Result<Vec<Finding>, Failure> {
    if module.tests.is_empty() {
        let what = "the module holds no test: no file `<name>.tftest.hcl` in its folder or in its `tests/`";
        return Ok(vec![finding("TF-004", (&module.folder, 1), what)?]);
    }
    let (mut found, mut runs) = (Vec::new(), 0_usize);
    for file in &module.tests {
        let blocks = match source::read(&read(root, file)?) {
            Ok(blocks) => blocks,
            Err(refused) => {
                found.push(unread("TF-003", file, &refused, "whether its runs plan")?);
                // It may hold one: its own finding says that it cannot be read.
                runs += 1;
                continue;
            }
        };
        for block in source::every(&blocks, "run") {
            runs += 1;
            if block.says("command") != Some(&Value::Word("plan".to_owned())) {
                let what = format!(
                    "the run `{}` holds no `command = plan`, so it applies what it plans",
                    block.label(0)
                );
                found.push(finding("TF-003", (file, block.line), &what)?);
            }
        }
    }
    if runs == 0 {
        let what = "the module's files of tests hold no `run`, so nothing of the module is planned";
        found.push(finding("TF-004", (&module.folder, 1), what)?);
    }
    Ok(found)
}

/// Returns the finding of `rule` for a file that the parser refused, which then says nothing of `what`.
fn unread(rule: &str, file: &str, refused: &Unread, what: &str) -> Result<Finding, Failure> {
    let said = format!(
        "the file cannot be read as Terraform's language, so nothing says {what}: {}",
        refused.why
    );
    finding(rule, (file, refused.line), &said)
}

/// Returns a finding of TF-001 for each Terraform provider that the module requires, beside Terraform's own, that it requires with no lower bound, or that its lock does not pin by a version and its hashes. Where Terraform cannot say what the module requires, it names none: `validate` names why.
fn pinned(root: &Path, sealed: &Sealed, module: &Module) -> Result<Vec<Finding>, Failure> {
    let got = sealed.terraform(Over::Unlocked, module, &["get", "-no-color"])?;
    if !got.status.success() {
        return Ok(Vec::new());
    }
    let listed = sealed.terraform(Over::Unlocked, module, &["providers", "-no-color"])?;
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
        if !locked.contains(&provider) {
            let what = format!(
                "the lock does not pin the Terraform provider `{provider}` by a version and its hashes"
            );
            found.push(finding("TF-001", (&lock, 1), &what)?);
        }
    }
    Ok(found)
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

/// Returns each Terraform provider of a lock that its block pins by a version and a hash. A lock that cannot be read pins none.
fn locks(lock: &str) -> Vec<String> {
    let pins = |block: &&Block| {
        let texts = |key| block.says(key).map_or(&[][..], Value::texts);
        let hash = |one: &String| one.starts_with("h1:") || one.starts_with("zh:");
        texts("version").iter().any(|version| !version.is_empty())
            && texts("hashes").iter().any(hash)
    };
    let blocks = source::read(lock).unwrap_or_default();
    let pinned = source::every(&blocks, "provider").into_iter().filter(pins);
    pinned.map(|block| block.label(0).to_owned()).collect()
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
