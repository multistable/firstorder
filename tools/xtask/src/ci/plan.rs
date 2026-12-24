// SPDX-License-Identifier: Apache-2.0
//! What a run owes: the jobs, and whether `verify` runs whole or only the checks of some members.
//!
//! A pull request owes the checks of each member whose folder it changes, and of each member that reads one of those; a member that owes no check is not named. A file that moves owes both its places. A change to a file that judges a change, to a file outside every member, or to nothing, owes everything, since it may change what is owed. So does a plan of the base that names a member that the change no longer has. A change that owes every member that owes a check runs `verify` whole, so that the list of known findings is judged. Every run that owes `verify` owes `program` beside it, which builds the program as a release builds it and runs it once. Every pull request owes `verify`: where it owes no member's check, `members=` is empty and `whole=no`, and `verify` runs the repository's checks alone, which is no whole run and judges no entry of the list of known findings. A push to `main` owes everything; the schedule and a run by hand owe the rules of `main` too.

use std::collections::BTreeSet;
use std::path::Path;

use super::within;
use crate::finding::Failure;
use crate::{hook, members, tool};

/// The jobs that a run may owe beside the plan and `ci-ok`, which every run owes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Job {
    /// `verify`: whole, or the repository's checks, the scan of every file for secrets among them, and those of each member that the run owes.
    Verify,
    /// `program`: the program built as a release builds it, and run once, beside `verify`, which reads nothing of it. Every run that owes `verify` owes it.
    Program,
    /// The advisories about the dependencies, which change with no change here.
    Advisories,
    /// The rules that GitHub applies to `main`, which change with no change here: on the schedule and by hand alone.
    Rules,
}

impl Job {
    /// Every job, in the workflow's order.
    const ALL: [Self; 4] = [Self::Verify, Self::Program, Self::Advisories, Self::Rules];

    /// The job's name in the workflow.
    fn name(self) -> &'static str {
        match self {
            Self::Verify => "verify",
            Self::Program => "program",
            Self::Advisories => "advisories",
            Self::Rules => "rules",
        }
    }
}

/// The names of the files whose change makes the advisories due, wherever they stand.
const DEPENDENCIES: [&str; 3] = ["Cargo.toml", "Cargo.lock", "deny.toml"];

/// What `verify` runs.
#[derive(PartialEq, Eq)]
enum Scope {
    /// Every check, once, as a person runs it.
    Whole,
    /// The checks of these members, one member at a time.
    Members(BTreeSet<String>),
}

/// What a run owes.
#[derive(PartialEq, Eq)]
pub(crate) struct Plan {
    /// The jobs.
    jobs: BTreeSet<Job>,
    /// What `verify` runs.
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
        let scope = match value("whole=")? {
            "yes" => Scope::Whole,
            "no" => Scope::Members(members),
            _ => return None,
        };
        Some(Self { jobs: jobs?, scope })
    }

    /// Returns the plan that owes what this one and `base`'s owe, or everything where `base` is none, or names a member that the change does not have.
    pub(crate) fn with(mut self, base: Option<Self>, root: &Path) -> Result<Self, Failure> {
        let Some(base) = base else {
            return everything(root);
        };
        let checked = checked(root)?;
        self.jobs.extend(base.jobs);
        self.scope = match (self.scope, base.scope) {
            (Scope::Members(_), Scope::Members(theirs))
                if theirs.iter().any(|name| !checked.contains(name)) =>
            {
                return everything(root);
            }
            (Scope::Members(mut ours), Scope::Members(theirs)) => {
                ours.extend(theirs);
                owing(ours, &checked)
            }
            (Scope::Whole, _) | (_, Scope::Whole) => Scope::Whole,
        };
        Ok(self)
    }

    /// Returns the plan as the workflow reads it: `due=`, `whole=` and `members=`, one line each.
    pub(crate) fn print(&self) -> String {
        let jobs: Vec<&str> = self.jobs.iter().map(|job| job.name()).collect();
        let (whole, members) = match &self.scope {
            Scope::Whole => ("yes", Vec::new()),
            Scope::Members(members) => ("no", members.iter().map(String::as_str).collect()),
        };
        format!(
            "due={}\nwhole={whole}\nmembers={}\n",
            jobs.join(" "),
            members.join(" ")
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
        ("pull_request", Some((base, head))) => changed(root, base, head),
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

/// Returns what the change between `base` and `head` owes.
fn changed(root: &Path, base: &str, head: &str) -> Result<Plan, Failure> {
    let files = files(root, base, head)?;
    let all = members::chosen(root, None)
        .map_err(|why| Failure::new("xtask", &why, "mend `members.toml`"))?;
    let judging = hook::held(root).map_err(|why| Failure::new("xtask", &why, "mend it"))?;
    let mut jobs = BTreeSet::from([Job::Verify, Job::Program]);
    let mut owed = BTreeSet::new();
    for file in &files {
        let member = all.iter().find(|(name, _)| within(file, name));
        let judges = judging.iter().any(|held| within(file, held));
        match member {
            Some((name, _)) if !judges => owed.insert(name.clone()),
            _ => return everything(root),
        };
        if DEPENDENCIES
            .iter()
            .any(|name| file.rsplit('/').next() == Some(name))
        {
            jobs.insert(Job::Advisories);
        }
    }
    if files.is_empty() {
        return everything(root);
    }
    // A member that reads one that is owed is owed too, until no more are.
    while let Some(reader) = all.iter().find(|(name, member)| {
        !owed.contains(name) && member.reads.iter().any(|read| owed.contains(read))
    }) {
        owed.insert(reader.0.clone());
    }
    let checked = checked(root)?;
    owed.retain(|name| checked.contains(name));
    Ok(Plan {
        jobs,
        scope: owing(owed, &checked),
    })
}

/// Returns what `verify` runs for the members `owed`: whole where they are every member that owes a check, so that the list of known findings is judged.
fn owing(owed: BTreeSet<String>, checked: &BTreeSet<String>) -> Scope {
    if owed.is_superset(checked) {
        Scope::Whole
    } else {
        Scope::Members(owed)
    }
}

/// Returns the names of the members that owe a check.
fn checked(root: &Path) -> Result<BTreeSet<String>, Failure> {
    let all = members::chosen(root, None)
        .map_err(|why| Failure::new("xtask", &why, "mend `members.toml`"))?;
    Ok(all
        .into_iter()
        .filter(|(_, member)| !member.check.is_empty())
        .map(|(name, _)| name)
        .collect())
}

/// Returns the plan that owes every job, and `verify` whole.
fn everything(root: &Path) -> Result<Plan, Failure> {
    // The file must still be read, so that a run of a tree that cannot be read fails here.
    checked(root)?;
    Ok(Plan {
        jobs: BTreeSet::from([Job::Verify, Job::Program, Job::Advisories]),
        scope: Scope::Whole,
    })
}
