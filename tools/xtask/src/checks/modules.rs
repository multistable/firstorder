// SPDX-License-Identifier: Apache-2.0
//! The Terraform modules of `terraform/`, each held with no cloud and no registry: to Terraform's layout (`layout`); to the rules of ours that read a module (`rules`); to tflint, with the settings of `tools/xtask/tflint.hcl` (`lint`); to `terraform validate` (`validate`); and to its own tests, which plan and apply nothing (`test`).
//!
//! A module is a folder below `terraform/` that holds a file `<name>.tf`, as git lists it. Its tests are the files `<name>.tftest.hcl` in its folder and in its `tests/`. Terraform reads each kind in JSON too, as `<name>.tf.json` and `<name>.tftest.json`, which the rules of ours do not read: so a file of such a name is refused, wherever it stands (TF-005).
//!
//! Terraform and tflint run with nothing of the machine's environment but the programs of `PATH`: no credential of a cloud, no setting of a person's own, and no word to Terraform's maker, since `CHECKPOINT_DISABLE` is set. Each module is initialised in a folder of this run's own, with no backend, from its lock as it stands, and with its Terraform providers taken from `target/tools/terraform/providers` alone, so that no registry is asked. A module that a rule of `rules` refuses for what it calls, for a file in JSON or for its lock is neither validated nor tested, since its initialising would reach outside: that rule's finding is its finding.

mod rules;
mod source;

use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::{Command, Output, Stdio};

use crate::asked::Modules;
use crate::checks::tree;
use crate::finding::{Failure, Finding, sentence};
use crate::pins;
use crate::registry;
use crate::reports::{self, Told, terraform, tflint};
use crate::tool::Scratch;

/// The folder of the modules, from the root.
const TERRAFORM: &str = "terraform";

/// The folder, from the root, that a module's Terraform providers are installed from.
const PROVIDERS: &str = "target/tools/terraform/providers";

/// The settings of tflint, from the root.
const SETTINGS: &str = "tools/xtask/tflint.hcl";

/// What to do about a fault that Terraform names, which it says no fix for.
const MEND: &str = "Mend the module as Terraform says";

/// What to do about a fault that a rule of tflint names.
const LINTED: &str = "Change the module as `cargo xtask explain {code}` says";

/// What git lists below `terraform/` that Terraform reads.
pub(crate) struct Listed {
    /// Each module, in the order of its folder.
    modules: Vec<Module>,
    /// Each file of Terraform's language in JSON, wherever it stands, from the root.
    json: Vec<String>,
}

/// One module, with the files of it that git lists.
pub(crate) struct Module {
    /// Its folder, from the root.
    folder: String,
    /// Its files `<name>.tf`, from the root.
    code: Vec<String>,
    /// Its files of tests, in its folder and in its `tests/`, from the root.
    tests: Vec<String>,
}

/// Terraform and tflint, as the checks run them: with folders of this run's own, and nothing of the machine's environment but `PATH`.
pub(crate) struct Sealed {
    /// The folder of their homes and of each module's initialising, which goes when the run ends.
    own: Scratch,
    /// The `PATH` that they run with, the pinned tools first.
    path: OsString,
}

/// Returns a finding for each fault of a module that `asked` holds.
pub(crate) fn check(root: &Path, asked: Modules) -> Result<Vec<Finding>, Failure> {
    let listed = listed(root)?;
    if listed.modules.is_empty() && listed.json.is_empty() {
        return Ok(Vec::new());
    }
    let sealed = Sealed::new(root)?;
    match asked {
        Modules::Layout => layout(root, &sealed),
        Modules::Rules => rules::check(root, &sealed, &listed),
        Modules::Lint => lint(root, &sealed, &listed.modules),
        Modules::Validate => planned(root, &sealed, &listed, "validate"),
        Modules::Test => planned(root, &sealed, &listed, "test"),
    }
}

/// Returns each module, and each file in JSON.
fn listed(root: &Path) -> Result<Listed, Failure> {
    let listed = tree::files(root, &[&format!(":(literal){TERRAFORM}/")])?.files;
    let parent = |file: &str| file.rsplit_once('/').map(|(folder, _)| folder.to_owned());
    let is_code = |file: &&String| Path::new(file).extension() == Some(OsStr::new("tf"));
    let mut folders: Vec<String> = listed
        .iter()
        .filter(is_code)
        .filter_map(|file| parent(file))
        .collect();
    folders.sort();
    folders.dedup();
    let modules = folders.into_iter().map(|folder| {
        let within = |file: &&String, below: &str| parent(file).as_deref() == Some(below);
        let code = listed
            .iter()
            .filter(|file| is_code(file) && within(file, &folder));
        let tested = format!("{folder}/tests");
        let tests = listed.iter().filter(|file| {
            file.ends_with(".tftest.hcl") && (within(file, &folder) || within(file, &tested))
        });
        Module {
            code: code.cloned().collect(),
            tests: tests.cloned().collect(),
            folder,
        }
    });
    let json = |file: &&String| file.ends_with(".tf.json") || file.ends_with(".tftest.json");
    Ok(Listed {
        modules: modules.collect(),
        json: listed.iter().filter(json).cloned().collect(),
    })
}

impl Sealed {
    /// Returns Terraform and tflint, with folders of their own, to run with the pinned tools.
    fn new(root: &Path) -> Result<Self, Failure> {
        let path = pins::path(root)?;
        let own = Scratch::new(root, "terraform").map_err(|error| {
            let what = format!("a folder of its own cannot be made under `target/xtask`: {error}");
            Failure::new(
                "terraform",
                &what,
                "make `target/xtask` a folder that can be written to",
            )
        })?;
        Ok(Self { own, path })
    }

    /// Runs `program` from `root` with `words`, and with `module`'s own folder of what Terraform installs, and returns how it ended.
    fn run(
        &self,
        root: &Path,
        (program, words): (&str, &[&str]),
        module: &str,
    ) -> Result<Output, Failure> {
        let own = self.own.path();
        let data = own.join(module.replace('/', "-"));
        let mut tool = Command::new(program);
        tool.env_clear()
            .args(words)
            .current_dir(root)
            .env("PATH", &self.path)
            .env("HOME", own)
            .env("CHECKPOINT_DISABLE", "1")
            .env("TF_IN_AUTOMATION", "1")
            .env("TF_INPUT", "0")
            .env("TF_CLI_CONFIG_FILE", "/dev/null")
            .env("TF_DATA_DIR", data)
            .stdin(Stdio::null());
        tool.output().map_err(|error| {
            let what = format!("`{program} {}` did not start: {error}", words.join(" "));
            Failure::new(program, &what, pins::INSTALL)
        })
    }

    /// Runs Terraform with `words` in `module`'s folder, and returns how it ended.
    pub(crate) fn terraform(
        &self,
        root: &Path,
        module: &Module,
        words: &[&str],
    ) -> Result<Output, Failure> {
        let at = format!("-chdir={}", module.folder);
        let words: Vec<&str> = std::iter::once(at.as_str())
            .chain(words.iter().copied())
            .collect();
        self.run(root, ("terraform", &words), &module.folder)
    }
}

/// Returns a finding for each file of `terraform/` that `terraform fmt` would lay out otherwise.
fn layout(root: &Path, sealed: &Sealed) -> Result<Vec<Finding>, Failure> {
    let words = [
        "fmt",
        "-check",
        "-recursive",
        "-list=true",
        "-diff=false",
        "-no-color",
        TERRAFORM,
    ];
    let ended = sealed.run(root, ("terraform", &words), TERRAFORM)?;
    let fix = registry::fix("layout")?;
    let read = |printed: &_| reports::Report::Files.read(root, printed);
    let told = reports::of(read, ("terraform", &words), &ended)?;
    let found = told.into_iter().map(|told| {
        let (path, line) = told.place.unwrap_or_else(|| (TERRAFORM.to_owned(), 1));
        Finding {
            path,
            line,
            rule: "layout".to_owned(),
            message: sentence(&told.message),
            fix: fix.clone(),
        }
    });
    Ok(found.collect())
}

/// Returns a finding for each fault that tflint names of a module, with the settings of `tools/xtask/tflint.hcl` and no other.
fn lint(root: &Path, sealed: &Sealed, modules: &[Module]) -> Result<Vec<Finding>, Failure> {
    let settings = format!("--config={}", root.join(SETTINGS).display());
    let mut found = Vec::new();
    for module in modules {
        let at = format!("--chdir={}", module.folder);
        let words = [at.as_str(), &settings, "--format=json", "--no-color"];
        let ended = sealed.run(root, ("tflint", &words), &module.folder)?;
        let told = reports::of(
            |printed| tflint::read(&printed.stdout),
            ("tflint", &words),
            &ended,
        )?;
        found.extend(told.into_iter().map(|told| said(told, "", LINTED)));
    }
    Ok(found)
}

/// Returns a finding for each fault that `terraform <command>`, `validate` or `test`, names of a module, once it is initialised; or each that its initialising names. A module that `rules` refuses for what it calls, for a file in JSON or for its lock is passed over.
fn planned(
    root: &Path,
    sealed: &Sealed,
    listed: &Listed,
    command: &str,
) -> Result<Vec<Finding>, Failure> {
    let providers = format!("-plugin-dir={}", root.join(PROVIDERS).display());
    let mut found = Vec::new();
    for module in &listed.modules {
        if !rules::ready(root, sealed, (listed, module))? {
            continue;
        }
        let init = [
            "init",
            "-backend=false",
            "-input=false",
            "-lockfile=readonly",
            "-no-color",
            "-json",
            &providers,
        ];
        let told = judged(root, sealed, module, &init, "terraform/init")?;
        if !told.is_empty() {
            found.extend(told);
            continue;
        }
        let words = [command, "-json", "-no-color"];
        found.extend(judged(
            root,
            sealed,
            module,
            &words,
            &format!("terraform/{command}"),
        )?);
    }
    Ok(found)
}

/// Runs Terraform with `words` in `module`'s folder, and returns a finding under `rule` for each error and warning that it names, at its file from the root.
fn judged(
    root: &Path,
    sealed: &Sealed,
    module: &Module,
    words: &[&str],
    rule: &str,
) -> Result<Vec<Finding>, Failure> {
    let ended = sealed.terraform(root, module, words)?;
    let read = |printed: &crate::tool::Printed| terraform::read(&printed.stdout, rule);
    let told = reports::of(read, ("terraform", words), &ended)?;
    let found = told
        .into_iter()
        .map(|told| said(told, &module.folder, MEND));
    Ok(found.collect())
}

/// Returns the finding of what a tool told, its file named from `within`, from the root, with `fix` where it gives none; `{code}` in `fix` stands for its rule.
fn said(told: Told, within: &str, fix: &str) -> Finding {
    let rule = told.rule.unwrap_or_else(|| "terraform".to_owned());
    let (path, line) = match told.place {
        Some((file, line)) if within.is_empty() => (file, line),
        Some((file, line)) => (format!("{within}/{file}"), line),
        None if within.is_empty() => (TERRAFORM.to_owned(), 1),
        None => (within.to_owned(), 1),
    };
    let fix = told.fix.unwrap_or_else(|| fix.replace("{code}", &rule));
    Finding {
        path,
        line: line.max(1),
        rule,
        message: sentence(&told.message),
        fix: sentence(&fix),
    }
}
