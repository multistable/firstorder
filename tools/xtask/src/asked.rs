// SPDX-License-Identifier: Apache-2.0
//! What the words after `cargo xtask` ask for.

use crate::ci::Ci;
use crate::ci::land;
use crate::finding::Form;
use crate::hook::Hook;

/// Every command, with what it does.
pub(crate) const COMMANDS: &str = "\
cargo xtask
    lists every command
cargo xtask verify [--fast | --tests [--crates <names>]] [--member <names> | --repository] [--format text|json|github]
    runs the checks that `members.toml` lists, every member's and the repository's, or those of some members, or the repository's, first those that run no test and then those that do, and prints a line for each fault; only a run of all of them says which entry of `known.toml` covers less than it says. A check that asks for a variable, by its `asks` there, is left out where that is not `yes`, and a note names it
    --fast     leaves out the checks that run tests
    --tests    runs the checks that run tests alone
    --crates   runs the tests of these crates alone, named by their packages and parted by spaces in one word, as `ci plan` prints them, where `*` names every crate: nextest builds the workspace's tests and runs theirs alone, and the other checks run as they are; given no crate, a run of a member whose tests nextest runs is refused, and so is a crate whose tests the run leaves to a member that it lacks, as `crates` leaves the tool's
    --member   runs the checks of these members alone, parted by spaces in one word, and begins them as a run of all does: at once, but for the tests of a member whose `after` names another of them; given no member, the run is refused
    --repository  runs the checks that read the whole repository, which every change owes
    --format   `text`, the first 50 faults in words; `json` and `github` print every one
    exit 0: no fault; 1: at least one; 2: none, and a tool failed or the words ask for nothing
cargo xtask doctor [--install]
    says whether `target/tools` holds each tool that `tools/xtask/tools.toml` pins, and whether git runs `tools/hooks/pre-push`
    --install  puts them there first, and sets git's `core.hooksPath` for this clone and its worktrees
    exit 0: each is in place; 1: one is not; 2: an install failed, or `tools/xtask/tools.toml` cannot be read
cargo xtask map [--format text|json|github]
    prints each crate and each import of the workspace that `crates/map.toml` refuses
    exit 0: none; 1: at least one; 2: cargo, the map or a folder below `crates/` cannot be read, or the map is not of its form
cargo xtask shape [--format text|json|github]
    prints each folder that holds too many files of code, each crate that does not take the workspace's lints, and each example that must not compile with no twin beside it that does
    exit 0: none; 1: at least one; 2: cargo, git or a file that it judges cannot be read
cargo xtask tests [--format text|json|github]
    prints each test that the change since `origin/main` removes or loosens, unless a commit of it says why
    exit 0: none; 1: at least one; 2: git cannot say the change, or a file that holds tests, or a planted fault, cannot be read
cargo xtask schemas [--format text|json|github]
    prints each way in which a schema of `contracts/` no longer says what it did at `origin/main`
    exit 0: none; 1: at least one; 2: git cannot say the change, or a contract cannot be read
cargo xtask queries [--format text|json|github]
    prints each description of a crate's queries in its `.sqlx/` that is not what sqlx's macros write of it now against a database that the crate's migrations made, on the Postgres that `FIRSTORDER_TEST_POSTGRES_URL` names; `cargo xtask verify` gives it one
    exit 0: none; 1: at least one; 2: no server is named, a migration or a description cannot be read, or a migration, `psql` or the build failed
cargo xtask programs [--format text|json|github]
    runs once each program of the workspace that the tests start, before any test of the member `crates` is timed: nextest's listing builds the tests as its run does and runs each test binary, and then each program of the workspace runs with no words and no input. A system that checks a newly built program on its first run makes that run slow, and each test that starts it would wait on it
    exit 0: each ran, or the build failed, which the tests' check says; 2: nextest cannot be run, or its listing cannot be read
cargo xtask charts lint|values|rendered|manifests [--format text|json|github]
cargo xtask charts rendered --write
    holds each chart of `charts/` with no cluster: `lint` to `helm lint`; `values` to its schema of values, which closes every object, and to the values under `ci/refused/` that it must refuse; `rendered` to the rendered copy under `ci/rendered/` of what it renders with each file of its values, and each network policy of it to the workload whose pods it selects, or to the namespace that the chart makes for pods of another's making, every one of which it selects; and `manifests` each manifest of those rendered copies to the strict schema of its kind, kept under `tools/xtask/kubernetes/` for each version of Kubernetes
    --write    writes each rendered copy as the chart renders it now, and says which it wrote
    exit 0: none, or written; 1: at least one, and in `rendered` what helm cannot read is one, in helm's words; 2: helm or kubeconform failed, a chart does not render with `--write`, or what the tool reads itself cannot be read: a folder of `charts/`, a schema of values, a file of refused values or a rendered copy
cargo xtask modules layout|rules|lint|validate|test [--format text|json|github]
    holds each module of `terraform/` with no cloud and no registry: `layout` to `terraform fmt`; `rules` to the rules of ours that read a module; `lint` to tflint, with `tools/xtask/tflint.hcl`; `validate` to `terraform validate`; and `test` to its own tests, which plan
    exit 0: none; 1: at least one; 2: Terraform or tflint failed, or a file of `terraform/` cannot be read
cargo xtask gen [--check [--format text|json|github]]
    writes each generated file from its source, and each hub's first line and map
    --check    writes nothing, and prints each generated file that its source would write otherwise; a stale hub is `cargo xtask guides`' to name (GUIDE-003)
    exit 0: done, or none is stale; 1: at least one is; 2: a generator failed, or a file cannot be read or written
cargo xtask ci plan --event <event> [--between <base> <head>] [--base <file>]
    prints what a run of `.github/workflows/ci.yml` owes: `due=` its jobs, and among those of a pull request `tests` where it owes the tests of the member `crates`, and `other-tests` where it owes another member's; `whole=` whether it owes every check, or every check that runs no test beside the tests that the next two name; `members=` the members whose tests it owes; and `crates=` the crates whose tests those run, or `*` for every crate's
    --between  the commits of a pull request's change
    --base     the file that holds what the base's planner printed: the run owes what either owes, and everything where it holds no plan
    exit 0: planned; 2: the event is not one the workflow answers, or the change, or what `ci owed` reads of the checkout, cannot be read
cargo xtask ci image --name <name>
    prints `reference=` and the reference by which `tools/xtask/tools.toml` pins the image `<name>`, as the workflow takes it: the tool's own reader of that file, so that no workflow reads it another way
    exit 0: printed; 2: the file cannot be read, or pins no image of that name
cargo xtask ci owed --between <base> <head>
    prints what the change between the two commits owes beside the checks that run no test, read from this checkout, which is the head's: `whole=` whether it owes everything, `members=` the members whose checks it owes, and `crates=` the crates whose tests it owes, with each crate that depends on one of them
    exit 0: read; 2: the change, `tools/xtask/door.toml`, the members or the crates cannot be read
cargo xtask ci rules --live <file>
    prints each way in which the rules that GitHub applies to `main`, as its API gives them in the file, differ from `.github/rules.toml`
    exit 0: none; 1: at least one; 2: either cannot be read
cargo xtask ci verdict --due <jobs> --members <names> --jobs <file>
    prints each job of the run that keeps it from green, from the run's list of jobs as GitHub's API gives it
    --due      the jobs that the run owes, as `ci plan` prints them
    --members  the members whose tests it owes, as `ci plan` prints them: where `--due` names one of the two jobs that run tests, and not the other that these owe, the run is not green
    exit 0: green; 1: not green; 2: the list cannot be read
cargo xtask land <number> [--check]
    merges the pull request by squash at the commit that it judged, from `main` as GitHub has it, or prints each refusal with the move that clears it
    --check    judges, and merges nothing. It judges in three stages, the checkout, then the pull request, then GitHub's verdict, and stops at the first that refuses, so a run may not show all that is owed
    exit 0: merged, or would be; 1: refused; 2: `gh` or git failed, or an answer or `tools/xtask/door.toml` cannot be read
cargo xtask remainder <read> <head>
    prints the remainder of the commit <head> beside the commit <read>, each by its full id: what a reader of <read> has not read of <head>. That is the message of each commit that <head> holds and that neither <read> nor the commit of `main` that <head> holds holds, as the checkout's `origin/main` has it; and how the tree of <head> differs from git's own merge of <read> with that commit of `main`, with no merge driver, no setting, replaced object or graft of the machine's, the user's or the caller's, and the attributes of that commit of `main`. Its first line names that commit of `main`; where the merge conflicts, the files that git names and its lines on the conflict come before the difference; where there is no difference and no conflict, a line says so. What the checkout lacks of either commit is fetched from `origin` by its id
    exit 0: printed; 2: an id names no commit, or git failed
cargo xtask guides [--format text|json|github]
    prints each way in which a hub, a skill, a pattern or a rule card breaks a rule of guides
    exit 0: none; 1: at least one; 2: a guide, `tools/xtask/guides.toml` or another file that the check reads beside the guides cannot be read, or the program could not judge the lines that they quote
cargo xtask secrets [--format text|json|github]
cargo xtask secrets --pushed <remote> <commit>...
    prints each secret in the files that git lists, as they stand, without its text
    --pushed   reads instead each file of the commits that no branch of the remote has
    exit 0: none; 1: at least one; 2: the scan could not be trusted
cargo xtask hook start|shell|edit|stop
    answers a coding session's hook, whose input is on standard input
    exit 0: what is printed carries the answer
cargo xtask explain [<rule>]
    prints what a rule holds, why, and what to do, for a rule as a finding names it; with no rule, lists those of `tools/xtask/rules.toml`
    exit 0: it is printed; 2: nothing names the rule, or the design system's index or a leaf of it cannot be read";

/// What the words ask for.
pub(crate) enum Asked {
    /// The list of commands.
    List,
    /// The checks, run.
    Verify(Verify),
    /// What the checkout needs beside its files.
    Doctor(Doctor),
    /// The workspace, held to the map.
    Map(Form),
    /// The folders and the crates, held to the tree's shape.
    Shape(Form),
    /// The guides, held to their rules.
    Guides(Form),
    /// The change, held to the tests that were there.
    Tests(Form),
    /// The change, held to the published shapes.
    Schemas(Form),
    /// The stored descriptions of the crates' queries.
    Queries(Form),
    /// The programs that the tests start, each run once.
    Programs(Form),
    /// The charts, held to what this check of them asks.
    Charts(Charts, Form),
    /// The rendered copies of what each chart renders, written again.
    Rendered,
    /// The Terraform modules, held to what this check of them asks.
    Modules(Modules, Form),
    /// The generated files.
    Gen(Gen),
    /// The files, scanned for secrets.
    Secrets(Form),
    /// The files of commits that a remote lacks, by its name, scanned for secrets.
    Pushed(String, Vec<String>),
    /// The answer to a session's hook.
    Hook(Hook),
    /// What the workflow of CI asks.
    Ci(Ci),
    /// A pull request to land.
    Land(land::Asked),
    /// The remainder of the second commit, the head, beside the first, which was read, each by its full id.
    Remainder(String, String),
    /// The rule to explain, as a finding names it, or none for the list.
    Explain(Option<String>),
}

/// What to do about what a checkout needs beside its files.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Doctor {
    /// Say what is not in place.
    Judge,
    /// Put it in place, and then say what is not.
    Install,
}

/// What a check of the charts holds them to.
#[derive(Clone, Copy)]
pub(crate) enum Charts {
    /// `helm lint`.
    Lint,
    /// Each chart's schema of values, and the values that it must refuse.
    Values,
    /// The rendered copy of what each renders.
    Rendered,
    /// The manifests of those rendered copies, to the kept schemas of Kubernetes' kinds.
    Manifests,
}

/// What a check of the Terraform modules holds them to.
#[derive(Clone, Copy)]
pub(crate) enum Modules {
    /// `terraform fmt`.
    Layout,
    /// The rules of ours that read a module.
    Rules,
    /// tflint.
    Lint,
    /// `terraform validate`.
    Validate,
    /// Each module's own tests, which plan.
    Test,
}

/// What to do about the generated files.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Gen {
    /// Write them.
    Write,
    /// Say which are stale, in this form.
    Check(Form),
}

/// Which checks to run, and how to print what they find.
pub(crate) struct Verify {
    /// Whether the checks that run tests are left out.
    pub(crate) fast: bool,
    /// Whether the checks that run tests are run alone.
    pub(crate) tests: bool,
    /// The crates whose tests are run, by their packages' names, or none for every crate's.
    pub(crate) crates: Option<Vec<String>>,
    /// The members to check, by their names, or none for every one.
    pub(crate) members: Option<Vec<String>>,
    /// Whether to run the repository's checks alone.
    pub(crate) repository: bool,
    /// The form of the findings.
    pub(crate) form: Form,
}

/// Returns what `words` ask for, or the word that is not understood.
pub(crate) fn read(words: &[String]) -> Result<Asked, String> {
    let mut words = words.iter().map(String::as_str);
    match words.next() {
        None | Some("--help") => return Ok(Asked::List),
        Some("verify") => {}
        Some("doctor") => return doctor(words).map(Asked::Doctor),
        Some("map") => return form("map", words).map(Asked::Map),
        Some("shape") => return form("shape", words).map(Asked::Shape),
        Some("guides") => return form("guides", words).map(Asked::Guides),
        Some("tests") => return form("tests", words).map(Asked::Tests),
        Some("schemas") => return form("schemas", words).map(Asked::Schemas),
        Some("queries") => return form("queries", words).map(Asked::Queries),
        Some("programs") => return form("programs", words).map(Asked::Programs),
        Some("charts") => return charts(words),
        Some("modules") => return modules(words),
        Some("gen") => {
            return match words.next() {
                None => Ok(Asked::Gen(Gen::Write)),
                Some("--check") => form("gen --check", words).map(Gen::Check).map(Asked::Gen),
                Some(other) => Err(format!("`gen` takes no `{other}`")),
            };
        }
        Some("secrets") => {
            let mut words = words.peekable();
            if words.next_if_eq(&"--pushed").is_none() {
                return form("secrets", words).map(Asked::Secrets);
            }
            let remote = words.next().ok_or("`--pushed` takes a remote")?.to_owned();
            return Ok(Asked::Pushed(remote, words.map(str::to_owned).collect()));
        }
        Some("hook") => {
            let hook = match words.next() {
                Some("start") => Hook::Start,
                Some("shell") => Hook::Shell,
                Some("edit") => Hook::Edit,
                Some("stop") => Hook::Stop,
                _ => return Err("`hook` takes `start`, `shell`, `edit` or `stop`".to_owned()),
            };
            return words.next().map_or(Ok(Asked::Hook(hook)), |word| {
                Err(format!("`hook` takes one event, and no `{word}`"))
            });
        }
        Some("ci") => return ci(words).map(Asked::Ci),
        Some("land") => return landed(words).map(Asked::Land),
        Some("remainder") => return remainder(words),
        Some("explain") => {
            let rule = words.next().map(str::to_owned);
            return words.next().map_or(Ok(Asked::Explain(rule)), |word| {
                Err(format!("`explain` takes one rule, and no `{word}`"))
            });
        }
        Some(other) => return Err(format!("`{other}` is no command")),
    }
    verified(words).map(Asked::Verify)
}

/// Returns which checks the words after `verify` ask for.
fn verified<'a>(mut words: impl Iterator<Item = &'a str>) -> Result<Verify, String> {
    let mut asked = Verify {
        fast: false,
        tests: false,
        crates: None,
        members: None,
        repository: false,
        form: Form::Text,
    };
    // `*` asks for every crate's tests, which `--fast` leaves out as it leaves out any.
    let mut narrowed = false;
    while let Some(word) = words.next() {
        let mut value = || {
            words
                .next()
                .ok_or_else(|| format!("`{word}` takes a value"))
        };
        let parted = |names: &str| names.split_whitespace().map(str::to_owned).collect();
        match word {
            "--fast" => asked.fast = true,
            "--tests" => asked.tests = true,
            "--crates" => {
                narrowed = true;
                asked.crates = match value()? {
                    "*" => None,
                    named => Some(parted(named)),
                };
            }
            "--member" => asked.members = Some(parted(value()?)),
            "--repository" => asked.repository = true,
            "--format" => {
                asked.form = named(value()?)?;
            }
            other => return Err(format!("`verify` takes no `{other}`")),
        }
    }
    if asked.repository && asked.members.is_some() {
        return Err("`verify` takes `--member` or `--repository`, not both".to_owned());
    }
    if asked.fast && (asked.tests || narrowed) {
        return Err(
            "`verify` takes `--fast` or `--tests`, not both: `--crates` chooses tests, which `--fast` leaves out"
                .to_owned(),
        );
    }
    Ok(asked)
}

/// Returns what the words after `ci` ask for.
fn ci<'a>(mut words: impl Iterator<Item = &'a str>) -> Result<Ci, String> {
    let asked = words.next();
    let mut given: Vec<(&str, Vec<&str>)> = Vec::new();
    while let Some(word) = words.next() {
        let takes = match word {
            "--between" => 2,
            "--event" | "--base" | "--due" | "--members" | "--jobs" | "--live" | "--name" => 1,
            other => return Err(format!("`ci` takes no `{other}`")),
        };
        let values: Vec<&str> = words.by_ref().take(takes).collect();
        if values.len() < takes {
            return Err(format!("`{word}` takes {takes} values"));
        }
        given.push((word, values));
    }
    let one = |key: &str| {
        given
            .iter()
            .find(|(word, _)| *word == key)
            .and_then(|(_, values)| values.first())
            .map(|value| (*value).to_owned())
    };
    let needs = |key: &str| one(key).ok_or_else(|| format!("`ci` needs `{key}`"));
    match asked {
        Some("plan") => Ok(Ci::Plan {
            event: needs("--event")?,
            between: between(&given)?,
            base: one("--base"),
        }),
        Some("image") => Ok(Ci::Image {
            name: needs("--name")?,
        }),
        Some("owed") => match between(&given)? {
            Some(between) => Ok(Ci::Owed { between }),
            None => Err("`ci owed` needs `--between`".to_owned()),
        },
        Some("rules") => Ok(Ci::Rules {
            live: needs("--live")?,
        }),
        Some("verdict") => Ok(Ci::Verdict {
            due: needs("--due")?,
            members: needs("--members")?,
            jobs: needs("--jobs")?,
        }),
        _ => Err("`ci` takes `plan`, `image`, `owed`, `rules` or `verdict`".to_owned()),
    }
}

/// Returns what the words after `land` ask for.
fn landed<'a>(mut words: impl Iterator<Item = &'a str>) -> Result<land::Asked, String> {
    let number = words.next().and_then(|word| word.parse().ok());
    let number = number.ok_or("`land` takes the number of a pull request")?;
    match words.next() {
        None => Ok(land::Asked {
            number,
            check: false,
        }),
        Some("--check") => Ok(land::Asked {
            number,
            check: true,
        }),
        Some(other) => Err(format!("`land` takes no `{other}`")),
    }
}

/// Returns the two commits after `remainder`, the one that was read and the head, each by its full id as a record of a review names it, so that git never reads one as an option.
fn remainder<'a>(mut words: impl Iterator<Item = &'a str>) -> Result<Asked, String> {
    match (words.next(), words.next(), words.next()) {
        (Some(read), Some(head), None) if land::full(read) && land::full(head) => {
            Ok(Asked::Remainder(read.to_owned(), head.to_owned()))
        }
        (Some(_), Some(_), Some(other)) => {
            Err(format!("`remainder` takes two commits, and no `{other}`"))
        }
        _ => Err("`remainder` takes the commit that was read and the head, each by its full id, 40 lowercase hex characters".to_owned()),
    }
}

/// Returns the two commits after `--between`, each a whole id of hexadecimal digits, so that git never reads one as an option.
fn between(given: &[(&str, Vec<&str>)]) -> Result<Option<(String, String)>, String> {
    let Some((_, values)) = given.iter().find(|(word, _)| *word == "--between") else {
        return Ok(None);
    };
    // A whole id, as GitHub gives it: 40 hexadecimal digits, or 64 in a repository of SHA-256.
    let id = |value: &str| {
        [40, 64].contains(&value.len()) && value.chars().all(|letter| letter.is_ascii_hexdigit())
    };
    match values[..] {
        [base, head] if id(base) && id(head) => Ok(Some((base.to_owned(), head.to_owned()))),
        _ => Err("`--between` takes two commits by their ids".to_owned()),
    }
}

/// Returns what the words after `charts` ask for.
fn charts<'a>(mut words: impl Iterator<Item = &'a str>) -> Result<Asked, String> {
    let (named, check) = match words.next() {
        Some("lint") => ("lint", Charts::Lint),
        Some("values") => ("values", Charts::Values),
        Some("rendered") => ("rendered", Charts::Rendered),
        Some("manifests") => ("manifests", Charts::Manifests),
        _ => return Err("`charts` takes `lint`, `values`, `rendered` or `manifests`".to_owned()),
    };
    let mut words = words.peekable();
    if words.next_if_eq(&"--write").is_some() {
        return match (check, words.next()) {
            (Charts::Rendered, None) => Ok(Asked::Rendered),
            (Charts::Rendered, Some(other)) => {
                Err(format!("`charts rendered --write` takes no `{other}`"))
            }
            (Charts::Lint | Charts::Values | Charts::Manifests, _) => {
                Err(format!("`charts {named}` takes no `--write`"))
            }
        };
    }
    form(&format!("charts {named}"), words).map(|form| Asked::Charts(check, form))
}

/// Returns what the words after `modules` ask for.
fn modules<'a>(mut words: impl Iterator<Item = &'a str>) -> Result<Asked, String> {
    let (named, check) = match words.next() {
        Some("layout") => ("layout", Modules::Layout),
        Some("rules") => ("rules", Modules::Rules),
        Some("lint") => ("lint", Modules::Lint),
        Some("validate") => ("validate", Modules::Validate),
        Some("test") => ("test", Modules::Test),
        _ => {
            return Err(
                "`modules` takes `layout`, `rules`, `lint`, `validate` or `test`".to_owned(),
            );
        }
    };
    form(&format!("modules {named}"), words).map(|form| Asked::Modules(check, form))
}

/// Returns what the words after `doctor` ask for.
fn doctor<'a>(mut words: impl Iterator<Item = &'a str>) -> Result<Doctor, String> {
    match (words.next(), words.next()) {
        (None, _) => Ok(Doctor::Judge),
        (Some("--install"), None) => Ok(Doctor::Install),
        (Some("--install"), Some(other)) | (Some(other), _) => {
            Err(format!("`doctor` takes no `{other}`"))
        }
    }
}

/// Returns the form that the words after `command` ask for, which takes no others.
fn form<'a>(command: &str, mut words: impl Iterator<Item = &'a str>) -> Result<Form, String> {
    match (words.next(), words.next(), words.next()) {
        (None, _, _) => Ok(Form::Text),
        (Some("--format"), Some(name), None) => named(name),
        (Some("--format"), None, _) => Err("`--format` takes a value".to_owned()),
        (Some("--format"), Some(_), Some(other)) | (Some(other), _, _) => {
            Err(format!("`{command}` takes no `{other}`"))
        }
    }
}

/// Returns the form of this name.
fn named(name: &str) -> Result<Form, String> {
    match name {
        "text" => Ok(Form::Text),
        "json" => Ok(Form::Json),
        "github" => Ok(Form::Github),
        other => Err(format!("`--format` takes no `{other}`")),
    }
}
