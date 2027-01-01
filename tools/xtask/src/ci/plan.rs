// SPDX-License-Identifier: Apache-2.0
//! What a run owes: the jobs, and whether it owes every check, or the checks that run no test with the tests that the change owes.
//!
//! A pull request owes what [`owed::of`] says of its change: everything, or the checks that run no test, which every change owes, with the tests of some members and of some crates. `members=` names a member only where it owes a check of the test kind: one whose checks are lints alone owes no more than the checks that run no test, which every run gives. A plan of the base that names a member or a crate that the change no longer has owes everything; one that names no crates, as a planner older than the list of crates prints it, owes every crate's tests. A change that owes every member that owes a check of the test kind, with every crate's tests, owes every check (`whole=yes`), and the plan names them all the same, with `*` for the crates, so that the jobs that run tests read what each runs from one line, whatever the run owes. Every run that owes `verify` owes `program` beside it, which builds the program as a release builds it and runs it, and `bundle` before that, which builds the app's pages, since a release build with none is refused. A run owes `render` where its change touches a file under `ui/`, whose boards and pages that job draws in a browser, or the code of the TypeScript client, which the pages are built with.
//!
//! Every pull request owes `verify`, which runs the checks that run no test, and its tests run beside it, on two machines, so that the run waits for the longer part and not for both: those of the member that holds the program's crates in `tests`, and those of every other member, the tool's among them, in `other-tests`. It owes each of the two where it owes a member's tests that the job runs ([`testing`], [`Plan::beside`]), and none of the three waits for another. Where it owes no member's tests, `members=` is empty, `whole=no`, and neither is due. No job of a pull request runs every check: each takes out the findings that the list of known findings names, and refuses an entry that the change adds with no trailer, but none says which entry covers less than it says. A push to `main` owes everything, and neither of the two: its one job `verify` runs every check, and so says which entry does. The schedule and a run by hand owe the rules of `main` too.

use std::collections::BTreeSet;
use std::path::Path;

use super::owed::{self, Owed};
use crate::checks::workspace;
use crate::finding::Failure;
use crate::members::Kind;
use crate::{members, tool};

/// The jobs that a run may owe beside the plan and `ci-ok`, which every run owes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Job {
    /// `verify`: the checks that run no test, the repository's among them, on a pull request; on every other run, every check, whole.
    Verify,
    /// `tests`: the tests of the member [`PROGRAM`] that a pull request owes, beside `verify`. No other run owes it, since `verify` runs the tests there.
    Tests,
    /// `other-tests`: the tests of every other member that a pull request owes, beside `tests`, on a machine of their own. No other run owes it, for the same reason.
    OtherTests,
    /// `bundle`: the app built into the files that the program embeds, for `program`, which waits on it. Every run that owes `program` owes it.
    Bundle,
    /// `program`: the program built as a release builds it, with the bundle, and run, its pages opened in the pinned browser among what it runs, beside `verify`, which reads nothing of it. Every run that owes `verify` owes it.
    Program,
    /// `render`: the boards of the design system, drawn in the pinned browser and measured, and the app's pages held to their signed boards, beside `verify`, no check of which starts a browser.
    Render,
    /// The advisories about the dependencies, which change with no change here.
    Advisories,
    /// The rules that GitHub applies to `main`, which change with no change here: on the schedule and by hand alone.
    Rules,
}

impl Job {
    /// Every job, in the workflow's order.
    const ALL: [Self; 8] = [
        Self::Verify,
        Self::Tests,
        Self::OtherTests,
        Self::Bundle,
        Self::Program,
        Self::Render,
        Self::Advisories,
        Self::Rules,
    ];

    /// The job's name in the workflow.
    fn name(self) -> &'static str {
        match self {
            Self::Verify => "verify",
            Self::Tests => "tests",
            Self::OtherTests => "other-tests",
            Self::Bundle => "bundle",
            Self::Program => "program",
            Self::Render => "render",
            Self::Advisories => "advisories",
            Self::Rules => "rules",
        }
    }
}

/// The member that holds the program's crates, whose tests have a machine of their own.
const PROGRAM: &str = "crates";

/// The jobs that run a pull request's tests, each on its own machine.
const TESTING: [Job; 2] = [Job::Tests, Job::OtherTests];

/// Returns the jobs that run the tests of `members` on a pull request. Each member's are one job's, whatever its name, so that no member is left to neither.
fn testing<'a>(members: impl Iterator<Item = &'a str>) -> BTreeSet<Job> {
    let job = |name| {
        if name == PROGRAM {
            Job::Tests
        } else {
            Job::OtherTests
        }
    };
    members.map(job).collect()
}

/// Returns, by its name, each job of [`TESTING`] that runs the tests of one of `members` and that the jobs `due` leave out, where they name the other: nothing would run those tests, and a job that is not owed may be skipped. Where `due` names neither, `verify` runs the tests, as it does on `main`.
pub(super) fn left_out(due: &[&str], members: &str) -> Vec<&'static str> {
    let named = |job: &Job| due.contains(&job.name());
    if !TESTING.iter().any(named) {
        return Vec::new();
    }
    let owed = testing(members.split_whitespace());
    let left_out = owed.into_iter().filter(|job| !named(job));
    left_out.map(Job::name).collect()
}

/// The folders whose change makes `render` due: the boards, the sheet that they link, the app and the programs that draw and measure them; and the TypeScript client's code, which is built into the app.
const DRAWN: [&str; 2] = ["ui/", "typescript/firstorder/src/"];

/// The names of the files whose change makes the advisories due, wherever they stand.
const DEPENDENCIES: [&str; 5] = [
    "Cargo.toml",
    "Cargo.lock",
    "deny.toml",
    "pnpm-lock.yaml",
    "uv.lock",
];

/// Which checks the run owes, in `verify` alone or in `verify` and the jobs of [`TESTING`].
#[derive(PartialEq, Eq)]
enum Scope {
    /// Every check.
    Whole {
        /// The members whose tests are owed: every one that owes a check of the test kind.
        members: BTreeSet<String>,
    },
    /// The checks that run no test, and the tests of these members, with the tests of `crates` among those of the member that holds them.
    Some {
        /// The members whose tests are owed.
        members: BTreeSet<String>,
        /// The crates whose tests are owed.
        crates: Crates,
    },
}

/// The crates whose tests a run owes.
#[derive(Clone, PartialEq, Eq)]
enum Crates {
    /// Every crate's, as a planner that names none owes them: `crates=*`.
    Every,
    /// These alone, by their packages' names.
    These(BTreeSet<String>),
}

impl Crates {
    /// Returns the crates of both.
    fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::These(mut ours), Self::These(theirs)) => {
                ours.extend(theirs);
                Self::These(ours)
            }
            (Self::Every, _) | (_, Self::Every) => Self::Every,
        }
    }
}

/// What a run owes.
#[derive(PartialEq, Eq)]
pub(crate) struct Plan {
    /// The jobs.
    jobs: BTreeSet<Job>,
    /// Which checks it owes.
    scope: Scope,
}

impl Plan {
    /// Returns the plan that `text` prints, or none where it is no plan: a planner that gave none owes everything.
    pub(crate) fn of(text: &str) -> Option<Self> {
        let value = |key: &str| text.lines().find_map(|line| line.strip_prefix(key));
        let named = |name: &str| Job::ALL.into_iter().find(|job| job.name() == name);
        let jobs: Option<BTreeSet<Job>> = value("due=")?.split_whitespace().map(named).collect();
        let members = value("members=")?
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        let crates = match value("crates=") {
            None | Some("*") => Crates::Every,
            Some(listed) => Crates::These(listed.split_whitespace().map(str::to_owned).collect()),
        };
        let scope = match value("whole=")? {
            "yes" => Scope::Whole { members },
            "no" => Scope::Some { members, crates },
            _ => return None,
        };
        Some(Self { jobs: jobs?, scope })
    }

    /// Returns the plan of a pull request that owes what this one and `base`'s owe, or everything where `base` is none. It owes the jobs of [`TESTING`] by what both owe, since a planner older than one of them names it nowhere.
    pub(crate) fn with(self, base: Option<Self>, root: &Path) -> Result<Self, Failure> {
        let both = match base {
            Some(base) => self.and(base, root)?,
            None => everything(root)?,
        };
        Ok(both.beside())
    }

    /// Returns the plan of a pull request with each job of [`TESTING`] among its jobs where it owes a test that the job runs, and nowhere else: its tests run beside `verify`, and not in it.
    fn beside(mut self) -> Self {
        let (Scope::Whole { members } | Scope::Some { members, crates: _ }) = &self.scope;
        self.jobs.retain(|job| !TESTING.contains(job));
        self.jobs
            .extend(testing(members.iter().map(String::as_str)));
        self
    }

    /// Returns the plan that owes what this one and `base` owe, or everything where `base` names a member or a crate that the change does not have. A base that names no crates owes every crate's tests.
    fn and(mut self, base: Self, root: &Path) -> Result<Self, Failure> {
        let (checked, tested) = checked(root)?;
        let names: BTreeSet<String> = workspace::crates(root)?
            .into_iter()
            .map(|one| one.name)
            .collect();
        let gone = |members: &BTreeSet<String>, crates: &Crates| {
            let crates = match crates {
                Crates::Every => false,
                Crates::These(listed) => !listed.is_subset(&names),
            };
            crates || !members.is_subset(&checked)
        };
        self.jobs.extend(base.jobs);
        self.scope = match (self.scope, base.scope) {
            (
                Scope::Some {
                    members: _,
                    crates: _,
                },
                Scope::Some {
                    members: theirs,
                    crates: also,
                },
            ) if gone(&theirs, &also) => {
                return everything(root);
            }
            (
                Scope::Some {
                    members: mut ours,
                    crates,
                },
                Scope::Some {
                    members: theirs,
                    crates: also,
                },
            ) => {
                // An older planner names a member whose checks are lints alone, which the checks that run no test run.
                ours.extend(theirs.into_iter().filter(|name| tested.contains(name)));
                owing(ours, crates.and(also), &tested)
            }
            (Scope::Whole { members: _ }, _) | (_, Scope::Whole { members: _ }) => {
                Scope::Whole { members: tested }
            }
        };
        Ok(self)
    }

    /// Returns the plan as the workflow reads it: `due=`, `whole=`, `members=` and `crates=`, one line each. A whole run names every member that owes a test, and `*`, as another names every crate's tests where it owes them.
    pub(crate) fn print(&self) -> String {
        let jobs: Vec<&str> = self.jobs.iter().map(|job| job.name()).collect();
        let joined =
            |all: &BTreeSet<String>| all.iter().map(String::as_str).collect::<Vec<_>>().join(" ");
        let (whole, members, crates) = match &self.scope {
            Scope::Whole { members } => ("yes", members, &Crates::Every),
            Scope::Some { members, crates } => ("no", members, crates),
        };
        let crates = match crates {
            Crates::Every => "*".to_owned(),
            Crates::These(names) => joined(names),
        };
        format!(
            "due={}\nwhole={whole}\nmembers={}\ncrates={crates}\n",
            jobs.join(" "),
            joined(members)
        )
    }
}

/// Returns what a run started by `event` owes, given the commits that a pull request's change runs `between`.
pub(crate) fn owed(
    root: &Path,
    event: &str,
    between: Option<&(String, String)>,
) -> Result<Plan, Failure> {
    let refused = |why: &str| {
        Failure::new(
            "xtask",
            why,
            "plan the run in `.github/workflows/ci.yml`'s events alone, as it gives them",
        )
    };
    match (event, between) {
        ("pull_request", Some((base, head))) => changed(root, base, head).map(Plan::beside),
        ("pull_request", None) => Err(refused(
            "a pull request's run names no base and no head, so its change cannot be read",
        )),
        ("push", _) => everything(root),
        ("schedule" | "workflow_dispatch", _) => {
            let mut plan = everything(root)?;
            plan.jobs.insert(Job::Rules);
            Ok(plan)
        }
        (other, _) => Err(refused(&format!(
            "the event `{other}` is none that the workflow answers"
        ))),
    }
}

/// Returns the files that the change between `base` and `head` changes, from where it leaves its base. A file that moves is two files: the place it left and the place it went to.
pub(super) fn files(root: &Path, base: &str, head: &str) -> Result<Vec<String>, Failure> {
    let fails = |why: String| {
        Failure::new(
            "git",
            &why,
            "fetch every commit of the change and of its base",
        )
    };
    let words = [
        "diff",
        "--name-only",
        "--no-renames",
        "-z",
        &format!("{base}...{head}"),
    ];
    let listed = tool::git(root, &words).map_err(fails)?;
    let listed = String::from_utf8_lossy(&listed);
    let files = listed.split('\0').filter(|file| !file.is_empty());
    Ok(files.map(str::to_owned).collect())
}

/// Returns what the change between `base` and `head` owes: what [`owed::of`] says of it, with `render` where it changes a file under [`DRAWN`], and the advisories where it changes one that [`DEPENDENCIES`] names.
fn changed(root: &Path, base: &str, head: &str) -> Result<Plan, Failure> {
    let files = files(root, base, head)?;
    let mut jobs = BTreeSet::from([Job::Verify, Job::Bundle, Job::Program]);
    let drawn = |file: &String| DRAWN.iter().any(|folder| file.starts_with(folder));
    if files.iter().any(drawn) {
        jobs.insert(Job::Render);
    }
    let named = |file: &String| file.rsplit('/').next().unwrap_or_default().to_owned();
    if files
        .iter()
        .map(named)
        .any(|name| DEPENDENCIES.contains(&name.as_str()))
    {
        jobs.insert(Job::Advisories);
    }
    let (mut members, crates) = match owed::of(root, base, head)? {
        Owed::Everything => return everything(root),
        Owed::Some { members, crates } => (members, crates),
    };
    let (_, tested) = checked(root)?;
    members.retain(|name| tested.contains(name));
    // Every crate's tests, named one by one, are every crate's.
    let every = workspace::crates(root)?;
    let crates = if every.iter().all(|one| crates.contains(&one.name)) {
        Crates::Every
    } else {
        Crates::These(crates)
    };
    Ok(Plan {
        jobs,
        scope: owing(members, crates, &tested),
    })
}

/// Returns which checks a run owes that owes the tests of the members `owed` and of `crates`: every one where they are every member that owes a check of the test kind (`tested`), with every crate's tests.
fn owing(owed: BTreeSet<String>, crates: Crates, tested: &BTreeSet<String>) -> Scope {
    if owed.is_superset(tested) && crates == Crates::Every {
        Scope::Whole { members: owed }
    } else {
        Scope::Some {
            members: owed,
            crates,
        }
    }
}

/// Returns the names of the members that owe a check, and of those among them that owe a check of the test kind, which `verify --tests` runs.
fn checked(root: &Path) -> Result<(BTreeSet<String>, BTreeSet<String>), Failure> {
    let all = members::all(root)?;
    let (mut checked, mut tested) = (BTreeSet::new(), BTreeSet::new());
    for (name, member) in all {
        if member
            .check
            .iter()
            .any(|(_, check)| check.kind == Kind::Test)
        {
            tested.insert(name.clone());
        }
        if !member.check.is_empty() {
            checked.insert(name);
        }
    }
    Ok((checked, tested))
}

/// Returns the plan that owes every check, by every job but `rules`, which the schedule and a run by hand owe, and those of [`TESTING`], which a pull request owes ([`Plan::beside`]).
fn everything(root: &Path) -> Result<Plan, Failure> {
    let (_, tested) = checked(root)?;
    Ok(Plan {
        jobs: BTreeSet::from([
            Job::Verify,
            Job::Bundle,
            Job::Program,
            Job::Render,
            Job::Advisories,
        ]),
        scope: Scope::Whole { members: tested },
    })
}

#[cfg(test)]
mod tests {
    use super::Job;

    /// The repository's own workflow.
    const WORKFLOW: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/workflows/ci.yml"
    );

    /// `ci-ok` waits for each job that a plan may owe, so that it judges none that has not ended.
    ///
    /// Scenario: the jobs that `ci-ok` waits for, and the jobs that there are, are read from the repository's own workflow.
    ///
    /// Expected behavior:
    /// - `ci-ok` waits for the plan and for each job that a plan may owe, in the workflow's order, and for no other;
    /// - the workflow holds each of them, by the name that the plan gives it.
    #[test]
    fn ci_ok_waits_for_each_job_that_a_plan_may_owe() {
        let workflow = std::fs::read_to_string(WORKFLOW).unwrap();
        let (_, own) = workflow.split_once("\n  ci-ok:\n").unwrap();
        let waits = own.lines().next().unwrap().trim();

        let named: Vec<&str> = std::iter::once("plan")
            .chain(Job::ALL.map(Job::name))
            .collect();

        assert_eq!(waits, format!("needs: [{}]", named.join(", ")));
        for job in named {
            assert!(workflow.contains(&format!("\n  {job}:\n    ")), "{job}");
        }
    }
}
