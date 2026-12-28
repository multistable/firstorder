// SPDX-License-Identifier: Apache-2.0
//! The Terraform modules of `terraform/`, each held with no cloud and no registry: to Terraform's layout (`layout`); to the rules of ours that read a module (`rules`); to tflint, with the settings of `tools/xtask/tflint.hcl` (`lint`); to `terraform validate` (`validate`); and to its own tests, which plan and apply nothing (`test`).
//!
//! A module is a folder below `terraform/` that holds a file `<name>.tf`, as git lists it. Its tests are the files `<name>.tftest.hcl` in its folder and in its `tests/`. Terraform reads each kind in JSON too, as `<name>.tf.json` and `<name>.tftest.json`, which the rules of ours do not read: so a file of such a name is refused, wherever it stands (TF-005).
//!
//! Terraform and tflint run over a copy, in a folder of this run's own, of the files that git lists below `terraform/`, each at its own path ([`Over`]): so a file that git ignores, as a person's own values of a module's variables, changes no verdict, and what Terraform installs for a module lands in no other's folder. They run with nothing of the machine's environment but the programs of `PATH`: no credential of a cloud, no setting and no plugin of a person's own, and no word to Terraform's maker, since `CHECKPOINT_DISABLE` is set. Every proxy that they are told of leads nowhere ([`NOWHERE`]), so that an address which the rules of ours passed over is not reached. Each module is initialised with no backend, from its lock as it stands, and with its Terraform providers taken from `target/tools/terraform/providers` alone, so that no registry is asked. Nothing fills that folder yet, so `terraform init` refuses a module that requires any but Terraform's own, whatever its lock holds. A module that a rule of `rules` refuses for what it calls, for a state that it reads, for a run that applies, for a file in JSON or for its lock is neither validated nor tested, since its initialising would reach outside, or its test would make something: that rule's finding is its finding.

mod rules;
mod source;

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use crate::asked::Modules;
use crate::checks::tree;
use crate::finding::{Failure, Finding, sentence};
use crate::pins;
use crate::registry;
use crate::reports::{self, Told, terraform, tflint};
use crate::tool::{Scratch, unheld, unreadable};

/// The folder of the modules, from the root.
const TERRAFORM: &str = "terraform";

/// The folder, from the root, that a module's Terraform providers are installed from.
const PROVIDERS: &str = "target/tools/terraform/providers";

/// The settings of tflint, from the root.
const SETTINGS: &str = "tools/xtask/tflint.hcl";

/// What to do about a fault that Terraform names, which it says no fix for.
const MEND: &str = "Mend the module as Terraform says";

/// What to do about a fault that Terraform names as it initialises a module: one of the module's, or a Terraform provider that the checks cannot install.
const UNREADY: &str = "Mend the module as Terraform says, and where it cannot install a Terraform provider, as `cargo xtask explain TF-001` says";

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

/// The folder, within a run's own, that tflint looks for plugins in, which holds none.
const PLUGINS: &str = "plugins";

/// The proxy that the programs are told to ask for every address, but one of the machine itself: port 0, which no program can answer at.
const NOWHERE: &str = "http://127.0.0.1:0";

/// The variables by which Terraform, tflint and the programs that they start are told of a proxy.
const PROXIES: [&str; 5] = [
    "ALL_PROXY",
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "http_proxy",
    "https_proxy",
];

/// A copy of what git lists below `terraform/`, which Terraform and tflint run over.
#[derive(Clone, Copy)]
enum Over {
    /// Every file, as it stands.
    Whole,
    /// Every file but the modules' locks: Terraform lists what a module requires only once it has installed what its lock names, and with no lock it lists it from the files alone.
    Unlocked,
}

impl Over {
    /// Returns the copy's folder, within the run's own.
    fn folder(self) -> &'static str {
        match self {
            Self::Whole => "whole",
            Self::Unlocked => "unlocked",
        }
    }

    /// Returns whether the copy holds the file `name`.
    fn holds(self, name: &str) -> bool {
        match self {
            Self::Whole => true,
            Self::Unlocked => !name.ends_with(&format!("/{}", rules::LOCK)),
        }
    }
}

/// Terraform and tflint, as the checks run them: over a copy, and with nothing of the machine's environment but `PATH`.
pub(crate) struct Sealed {
    /// The folder of the copies and of the programs' home, which goes when the run ends.
    own: Scratch,
    /// The `PATH` that they run with, the pinned tools first.
    path: OsString,
}

/// Returns a finding for each fault of a module that `asked` holds.
pub(crate) fn check(root: &Path, asked: Modules) -> Result<Vec<Finding>, Failure> {
    let files = files(root)?;
    let listed = listed(&files);
    if listed.modules.is_empty() && listed.json.is_empty() {
        return Ok(Vec::new());
    }
    let sealed = Sealed::new(root, &files)?;
    match asked {
        Modules::Layout => layout(root, &sealed),
        Modules::Rules => rules::check(root, &sealed, &listed),
        Modules::Lint => lint(root, &sealed, &listed.modules),
        Modules::Validate => planned(root, &sealed, &listed, "validate"),
        Modules::Test => planned(root, &sealed, &listed, "test"),
    }
}

/// Returns each file that git lists below `terraform/`, but what stands in a folder `.terraform`, which is Terraform's own to write.
fn files(root: &Path) -> Result<Vec<String>, Failure> {
    let mut files = tree::files(root, &[&format!(":(literal){TERRAFORM}/")])?.files;
    files.retain(|file| !file.split('/').any(|part| part == ".terraform"));
    Ok(files)
}

/// Returns each module of `files`, and each file in JSON.
fn listed(files: &[String]) -> Listed {
    let parent = |file: &str| file.rsplit_once('/').map(|(folder, _)| folder.to_owned());
    let is_code = |file: &&String| Path::new(file).extension() == Some(OsStr::new("tf"));
    let mut folders: Vec<String> = files
        .iter()
        .filter(is_code)
        .filter_map(|file| parent(file))
        .collect();
    folders.sort();
    folders.dedup();
    let modules = folders.into_iter().map(|folder| {
        let within = |file: &&String, below: &str| parent(file).as_deref() == Some(below);
        let code = files
            .iter()
            .filter(|file| is_code(file) && within(file, &folder));
        let tested = format!("{folder}/tests");
        let tests = files.iter().filter(|file| {
            file.ends_with(".tftest.hcl") && (within(file, &folder) || within(file, &tested))
        });
        Module {
            code: code.cloned().collect(),
            tests: tests.cloned().collect(),
            folder,
        }
    });
    let json = |file: &&String| file.ends_with(".tf.json") || file.ends_with(".tftest.json");
    Listed {
        modules: modules.collect(),
        json: files.iter().filter(json).cloned().collect(),
    }
}

impl Sealed {
    /// Returns Terraform and tflint, to run with the pinned tools over copies of `files`. A file that cannot be read is one failure, which names it, and a copy that cannot be written another.
    fn new(root: &Path, files: &[String]) -> Result<Self, Failure> {
        let path = pins::path(root, &[TERRAFORM])?;
        let uncopied = |error: std::io::Error| {
            unheld(&format!("a copy of the files of `{TERRAFORM}/`"), &error)
        };
        let own = Scratch::new(root, "terraform").map_err(uncopied)?;
        for over in [Over::Whole, Over::Unlocked] {
            for file in files.iter().filter(|file| over.holds(file)) {
                let held = fs::read(root.join(file));
                let held = held.map_err(|error| unreadable(file, &error))?;
                let to = own.path().join(over.folder()).join(file);
                let made = to.parent().map_or(Ok(()), fs::create_dir_all);
                made.and_then(|()| fs::write(&to, held)).map_err(uncopied)?;
            }
        }
        fs::create_dir(own.path().join(PLUGINS)).map_err(uncopied)?;
        Ok(Self { own, path })
    }

    /// Runs `program` from the root of the copy `over` with `words`, and returns how it ended.
    fn run(&self, over: Over, (program, words): (&str, &[&str])) -> Result<Output, Failure> {
        let own = self.own.path();
        let mut tool = Command::new(program);
        tool.env_clear()
            .args(words)
            .current_dir(own.join(over.folder()))
            .env("PATH", &self.path)
            .env("HOME", own)
            .env("CHECKPOINT_DISABLE", "1")
            .env("TF_IN_AUTOMATION", "1")
            .env("TF_INPUT", "0")
            .env("TF_CLI_CONFIG_FILE", "/dev/null")
            .env("TFLINT_PLUGIN_DIR", own.join(PLUGINS))
            .envs(PROXIES.map(|name| (name, NOWHERE)))
            .stdin(Stdio::null());
        tool.output().map_err(|error| {
            let what = format!("`{program} {}` did not start: {error}", words.join(" "));
            Failure::new(program, &what, pins::INSTALL)
        })
    }

    /// Runs Terraform with `words` in `module`'s folder of the copy `over`, and returns how it ended.
    fn terraform(&self, over: Over, module: &Module, words: &[&str]) -> Result<Output, Failure> {
        let at = format!("-chdir={}", module.folder);
        let words: Vec<&str> = std::iter::once(at.as_str())
            .chain(words.iter().copied())
            .collect();
        self.run(over, ("terraform", &words))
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
    let ended = sealed.run(Over::Whole, ("terraform", &words))?;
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
        let ended = sealed.run(Over::Whole, ("tflint", &words))?;
        let told = reports::of(
            |printed| tflint::read(&printed.stdout),
            ("tflint", &words),
            &ended,
        )?;
        found.extend(told.into_iter().map(|told| said(told, "", LINTED)));
    }
    Ok(found)
}

/// Returns a finding for each fault that `terraform <command>`, `validate` or `test`, names of a module, once it is initialised; or each that its initialising names. A module that [`rules::ready`] does not pass is passed over.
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
        let told = judged(sealed, module, &init, ("terraform/init", UNREADY))?;
        if !told.is_empty() {
            found.extend(told);
            continue;
        }
        let words = [command, "-json", "-no-color"];
        let rule = format!("terraform/{command}");
        found.extend(judged(sealed, module, &words, (&rule, MEND))?);
    }
    Ok(found)
}

/// Runs Terraform with `words` in `module`'s folder, and returns a finding under `rule`, with `fix`, for each error and warning that it names, at its file from the root.
fn judged(
    sealed: &Sealed,
    module: &Module,
    words: &[&str],
    (rule, fix): (&str, &str),
) -> Result<Vec<Finding>, Failure> {
    let ended = sealed.terraform(Over::Whole, module, words)?;
    let read = |printed: &crate::tool::Printed| terraform::read(&printed.stdout, rule);
    let told = reports::of(read, ("terraform", words), &ended)?;
    let found = told.into_iter().map(|told| said(told, &module.folder, fix));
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

#[cfg(test)]
mod tests;
