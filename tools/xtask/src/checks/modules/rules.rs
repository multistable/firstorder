// SPDX-License-Identifier: Apache-2.0
//! The rules of ours that read a module: its Terraform providers, each required with a lower bound and pinned by its lock (TF-001); the modules that it calls, itself or in a `run` of its tests, each in its own folder (TF-002); its tests, which plan (TF-003); that it has one (TF-004); that none of its files is in JSON (TF-005); and that it reads no state of another (TF-006).
//!
//! What a module calls, what its tests run and what its lock names are read from its files by a parser of Terraform's language ([`source`]), and a file that it refuses is a finding of the rule that would read it, so that none passes unread. What it requires is Terraform's own answer, `terraform providers`, of a copy of the module with no lock, once Terraform has installed the modules that it calls from their folders.

use std::fs;
use std::io;
use std::path::Path;

use super::source::{self, Block, Unread, Value};
use super::{Listed, Module, Over, Sealed};
use crate::finding::{Failure, Finding, sentence};
use crate::registry;

/// The name of a module's lock.
pub(super) const LOCK: &str = ".terraform.lock.hcl";

/// The kind of data by which Terraform's own provider reads another module's state, from wherever that is kept, as it plans.
const STATE: &str = "terraform_remote_state";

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
        let own = reads(root, (listed, module))?;
        if closed(root, (listed, module))? {
            found.extend(pinned(sealed, module)?);
        }
        found.extend(own.found);
        if own.runs == 0 {
            let what = if module.tests.is_empty() {
                "the module holds no test: no file `<name>.tftest.hcl` in its folder or in its `tests/`"
            } else {
                "the module's files of tests hold no `run`, so nothing of the module is planned"
            };
            found.push(finding("TF-004", (&module.folder, 1), what)?);
        }
    }
    Ok(found)
}

/// Returns whether a module may be initialised, and its tests run, with no registry asked and nothing made: it is closed, and its lock pins each Terraform provider that it requires. Whether the folder [`super::PROVIDERS`] holds what the lock pins is not asked here: nothing fills it yet, and `terraform init` says so.
pub(super) fn ready(
    root: &Path,
    sealed: &Sealed,
    (listed, module): (&Listed, &Module),
) -> Result<bool, Failure> {
    Ok(closed(root, (listed, module))? && pinned(sealed, module)?.is_empty())
}

/// Returns whether all that Terraform would load of a module is what the rules of ours read and found nothing in: its own files, none of them in JSON, and each module that it calls, in the same way.
fn closed(root: &Path, (listed, module): (&Listed, &Module)) -> Result<bool, Failure> {
    let inside = format!("{}/", module.folder);
    let unread = listed.json.iter().any(|file| file.starts_with(&inside));
    let own = reads(root, (listed, module))?;
    if unread || !own.found.is_empty() {
        return Ok(false);
    }
    // Each is in a folder below the one that calls it, so that this ends.
    for called in own.called {
        if !closed(root, (listed, called))? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// What the files of a module say of what it calls and what it runs.
struct Reads<'a> {
    /// A finding of TF-002, of TF-003 or of TF-006 for each fault that they show.
    found: Vec<Finding>,
    /// Each module that it calls, or that a `run` of its tests does.
    called: Vec<&'a Module>,
    /// How many `run` blocks its files of tests hold. One that cannot be read counts as one, since its own finding says so.
    runs: usize,
}

/// Reads the module's files: returns a finding of TF-002 for each `module` block, in its files or in a `run` of its tests, that calls what [`called`] refuses; of TF-006 for each block of data that is a remote state; of TF-003 for each `run` that holds no `command = plan`; and of the one or the other for a file that cannot be read.
fn reads<'a>(root: &Path, (listed, module): (&'a Listed, &Module)) -> Result<Reads<'a>, Failure> {
    let mut all = Reads {
        found: Vec::new(),
        called: Vec::new(),
        runs: 0,
    };
    let code = module.code.iter().map(|file| (file, false));
    for (file, tests) in code.chain(module.tests.iter().map(|file| (file, true))) {
        let blocks = match source::read(&read(root, file)?) {
            Ok(blocks) => blocks,
            Err(refused) if tests => {
                let what = "whether its runs plan";
                all.found.push(unread("TF-003", file, &refused, what)?);
                all.runs += 1;
                continue;
            }
            Err(refused) => {
                let what = "what it calls";
                all.found.push(unread("TF-002", file, &refused, what)?);
                continue;
            }
        };
        for block in source::every(&blocks, "module") {
            let Some(from) = block.says("source") else {
                continue;
            };
            match called(from, (listed, module)) {
                Ok(one) => all.called.push(one),
                Err(why) => {
                    let what = format!("the module `{}` is called from {why}", block.label(0));
                    all.found
                        .push(finding("TF-002", (file, block.line), &what)?);
                }
            }
        }
        for block in source::every(&blocks, "data") {
            if block.label(0) == STATE {
                let what = format!(
                    "the data `{STATE}.{}` is a state that is kept elsewhere, which a plan asks for",
                    block.label(1)
                );
                all.found
                    .push(finding("TF-006", (file, block.line), &what)?);
            }
        }
        let runs = if tests {
            source::every(&blocks, "run")
        } else {
            Vec::new()
        };
        for block in &runs {
            if block.says("command") != Some(&Value::Word("plan".to_owned())) {
                let what = format!(
                    "the run `{}` holds no `command = plan`, so it applies what it plans",
                    block.label(0)
                );
                all.found
                    .push(finding("TF-003", (file, block.line), &what)?);
            }
        }
        all.runs += runs.len();
    }
    Ok(all)
}

/// Returns the module that the `source` `from` of a call in `module` names, or why the call is refused: it names no folder `./…` below the module's own, or one that holds no file `<name>.tf` that git lists.
fn called<'a>(from: &Value, (listed, module): (&'a Listed, &Module)) -> Result<&'a Module, String> {
    let Some(from) = from.text() else {
        return Err("a value that Terraform works out as it runs, and not from a text".to_owned());
    };
    // Terraform takes a folder with a `/` at its end as the folder.
    let below = from.strip_prefix("./");
    let below = below.map(|below| below.strip_suffix('/').unwrap_or(below));
    let plain = |part: &str| !part.is_empty() && part != "." && part != "..";
    let Some(below) = below.filter(|below| below.split('/').all(plain)) else {
        return Err(format!("`{from}`, which is no folder of this module's own"));
    };
    let folder = format!("{}/{below}", module.folder);
    let mut modules = listed.modules.iter();
    let named = modules.find(|one| one.folder == folder);
    named.ok_or_else(|| format!("`{from}`, a folder that holds no file `<name>.tf` that git lists"))
}

/// Returns the finding of `rule` for a file that the parser refused, which then says nothing of `what`.
fn unread(rule: &str, file: &str, refused: &Unread, what: &str) -> Result<Finding, Failure> {
    let said = format!(
        "the file cannot be read as Terraform's language, so nothing says {what}: {}",
        refused.why
    );
    finding(rule, (file, refused.line), &said)
}

/// Returns a finding of TF-001 for each Terraform provider that the module requires, beside Terraform's own, that it requires with no lower bound, or that its lock does not pin by a version and its hashes; or the one finding that Terraform cannot list them, where it can read the module. A module that Terraform cannot read has none: `validate` names why.
fn pinned(sealed: &Sealed, module: &Module) -> Result<Vec<Finding>, Failure> {
    let got = sealed.terraform(Over::Unlocked, module, &["get", "-no-color"])?;
    // Terraform cannot read the module, and so its `init` refuses it, in the same words.
    if !got.status.success() {
        return Ok(Vec::new());
    }
    let listed = sealed.terraform(Over::Unlocked, module, &["providers", "-no-color"])?;
    if !listed.status.success() {
        // The first two lines of its error say what is wrong, and why or where; those after them, how to initialise a module by hand. A warning may stand before it.
        let said = String::from_utf8_lossy(&listed.stderr);
        let error = said
            .split_once("Error: ")
            .map_or(&*said, |(_, error)| error);
        let lines = error.lines().filter(|line| !line.trim().is_empty());
        let what = format!(
            "Terraform cannot list the Terraform providers that the module requires: {}",
            lines.take(2).collect::<Vec<_>>().join(" ")
        );
        return Ok(vec![finding("TF-001", (&module.folder, 1), &what)?]);
    }
    let lock = format!("{}/{LOCK}", module.folder);
    // Read from the copy, which holds the lock only where git lists it.
    let copy = sealed.own.path().join(Over::Whole.folder());
    let locked = locks(&fs::read_to_string(copy.join(&lock)).unwrap_or_default());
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
    fs::read_to_string(root.join(file)).map_err(|error| unreadable(file, &error))
}

/// Returns the failure of a run that cannot read `file`, from the root, as the machine's `error` says.
pub(super) fn unreadable(file: &str, error: &io::Error) -> Failure {
    let what = format!("`{file}` cannot be read: {error}");
    Failure::new("xtask", &what, "see that it can be read")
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
