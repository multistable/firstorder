// SPDX-License-Identifier: Apache-2.0
//! What a run owes: the jobs, and the members whose checks `verify` runs.
//!
//! A pull request owes the checks of each member whose folder it changes, and of each member that reads one of those; a member that owes no check is not named. A change to a file that judges a change, to a file outside every member, or to nothing, owes everything, since it may change what is owed. A push to `main` owes everything; the schedule and a run by hand owe the rules of `main` too.

use std::collections::BTreeSet;
use std::path::Path;

use crate::finding::Failure;
use crate::{hook, members, tool};

/// The jobs that a run may owe beside the plan and `ci-ok`, which every run owes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Job {
    /// The checks of the members that the run owes, and the scan of every file for secrets.
    Verify,
    /// The advisories about the dependencies, which change with no change here.
    Advisories,
    /// The rules that GitHub applies to `main`, which change with no change here: on the schedule and by hand alone.
    Rules,
}

impl Job {
    /// Every job, in the workflow's order.
    const ALL: [Self; 3] = [Self::Verify, Self::Advisories, Self::Rules];

    /// The job's name in the workflow.
    fn name(self) -> &'static str {
        match self {
            Self::Verify => "verify",
            Self::Advisories => "advisories",
            Self::Rules => "rules",
        }
    }
}

/// The names of the files whose change makes the advisories due, wherever they stand.
const DEPENDENCIES: [&str; 3] = ["Cargo.toml", "Cargo.lock", "deny.toml"];

/// What a run owes.
#[derive(PartialEq, Eq)]
pub(crate) struct Plan {
    /// The jobs.
    jobs: BTreeSet<Job>,
    /// The members, by name.
    members: BTreeSet<String>,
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
        Some(Self {
            jobs: jobs?,
            members,
        })
    }

    /// Returns the plan that owes what this one and `base`'s owe, or everything where `base` is none.
    pub(crate) fn with(mut self, base: Option<Self>, root: &Path) -> Result<Self, Failure> {
        let Some(base) = base else {
            return everything(root);
        };
        self.jobs.extend(base.jobs);
        self.members.extend(base.members);
        Ok(self)
    }

    /// Returns the plan as the workflow reads it: `due=` and `members=`, one line each.
    pub(crate) fn print(&self) -> String {
        let jobs: Vec<&str> = self.jobs.iter().map(|job| job.name()).collect();
        let members: Vec<&str> = self.members.iter().map(String::as_str).collect();
        format!("due={}\nmembers={}\n", jobs.join(" "), members.join(" "))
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

/// Returns what the change between `base` and `head` owes.
fn changed(root: &Path, base: &str, head: &str) -> Result<Plan, Failure> {
    let fails = |why: String| {
        Failure::new(
            "git",
            &why,
            "fetch every commit of the change and of its base",
        )
    };
    let listed = tool::git(
        root,
        &["diff", "--name-only", "-z", &format!("{base}...{head}")],
    )
    .map_err(fails)?;
    let listed = String::from_utf8_lossy(&listed).into_owned();
    let files: Vec<&str> = listed.split('\0').filter(|file| !file.is_empty()).collect();
    let all = members::chosen(root, None)
        .map_err(|why| Failure::new("xtask", &why, "mend `members.toml`"))?;
    let judging = hook::held(root).map_err(|why| Failure::new("xtask", &why, "mend it"))?;
    let within =
        |file: &str, folder: &str| file == folder || file.starts_with(&format!("{folder}/"));
    let mut plan = Plan {
        jobs: BTreeSet::from([Job::Verify]),
        members: BTreeSet::new(),
    };
    for file in &files {
        let member = all.iter().find(|(name, _)| within(file, name));
        let judges = judging.iter().any(|held| within(file, held));
        match member {
            Some((name, _)) if !judges => plan.members.insert(name.clone()),
            _ => return everything(root),
        };
        if DEPENDENCIES
            .iter()
            .any(|name| file.rsplit('/').next() == Some(name))
        {
            plan.jobs.insert(Job::Advisories);
        }
    }
    if files.is_empty() {
        return everything(root);
    }
    // A member that reads one that is owed is owed too, until no more are.
    while let Some(reader) = all.iter().find(|(name, member)| {
        !plan.members.contains(name) && member.reads.iter().any(|read| plan.members.contains(read))
    }) {
        plan.members.insert(reader.0.clone());
    }
    plan.members.retain(|name| {
        all.iter()
            .any(|(owner, member)| owner == name && !member.check.is_empty())
    });
    Ok(plan)
}

/// Returns the plan that owes every job and every member.
fn everything(root: &Path) -> Result<Plan, Failure> {
    let all = members::chosen(root, None)
        .map_err(|why| Failure::new("xtask", &why, "mend `members.toml`"))?;
    let checked = all
        .into_iter()
        .filter(|(_, member)| !member.check.is_empty());
    let members = checked.map(|(name, _)| name).collect();
    let jobs = BTreeSet::from([Job::Verify, Job::Advisories]);
    Ok(Plan { jobs, members })
}
