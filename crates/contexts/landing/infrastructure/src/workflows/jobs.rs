// SPDX-License-Identifier: Apache-2.0
//! A workflow's jobs, and what it and each of them say of the run's token and of the cache.

use std::collections::BTreeSet;

use landing_domain::EnvironmentName;
use landing_domain::workflows::{
    CacheAccess, Checkout, Job, JobEnvironment, JobName, RightName, Secret, TokenRights,
};
use serde_json::{Map, Value};

use super::{MOST_TEXT, MOST_VALUES, Unreadable, each_of, expressions, steps};

/// The keys that a job may have, whether it has steps or calls another workflow.
const KEYS: [&str; 22] = [
    "name",
    "needs",
    "if",
    "permissions",
    "cache-mode",
    "environment",
    "concurrency",
    "strategy",
    "runs-on",
    "snapshot",
    "container",
    "services",
    "env",
    "defaults",
    "outputs",
    "timeout-minutes",
    "cancel-timeout-minutes",
    "continue-on-error",
    "steps",
    "uses",
    "with",
    "secrets",
];

/// The keys that a job's environment may have, where it is a map.
const ENVIRONMENT_KEYS: [&str; 3] = ["name", "url", "deployment"];

/// Returns the jobs that `jobs` maps by their names. Each is given the secrets `shared`, those of the workflow's own `env`, but for one that calls another workflow, to which GitHub hands no such variable.
///
/// # Errors
///
/// [`Unreadable::Misshapen`] where there is none, or where one is of a form that the program does not read; [`Unreadable::NoMap`] where so many are given so much of `shared` that it passes what a file may hold.
pub(super) fn read(jobs: &Value, shared: &BTreeSet<Secret>) -> Result<Vec<Job>, Unreadable> {
    let jobs = jobs
        .as_object()
        .filter(|jobs| !jobs.is_empty())
        .ok_or(Unreadable::Misshapen("jobs"))?;
    if !bearable(shared, jobs.len()) {
        return Err(Unreadable::NoMap);
    }
    jobs.iter()
        .map(|(name, said)| job(name, said, shared))
        .collect()
}

/// Returns whether `secrets`, given to each of so many `jobs`, are no more values and no more text than a file may hold.
fn bearable(secrets: &BTreeSet<Secret>, jobs: usize) -> bool {
    let text: usize = secrets
        .iter()
        .map(|secret| match secret {
            Secret::Named(name) => name.as_str().len(),
            Secret::WorkedOut | Secret::Every | Secret::HandedOn => 0,
        })
        .sum();
    secrets.len().saturating_mul(jobs) <= MOST_VALUES && text.saturating_mul(jobs) <= MOST_TEXT
}

/// Returns the job `name`, of which the workflow says `said`.
fn job(name: &str, said: &Value, shared: &BTreeSet<Secret>) -> Result<Job, Unreadable> {
    let misshapen = Unreadable::Misshapen("jobs.<job>");
    let fields = said
        .as_object()
        .filter(|fields| each_of(fields, &KEYS))
        .ok_or(misshapen)?;
    let calls = match fields.get("uses") {
        None => false,
        Some(Value::String(_)) => true,
        Some(_) => return Err(misshapen),
    };
    let mut secrets = expressions::secrets(said);
    if !calls {
        secrets.extend(shared.iter().cloned());
    }
    secrets.extend(handed_on(fields.get("secrets"))?);
    Ok(Job {
        name: JobName::read(name).ok_or(misshapen)?,
        token: token(fields.get("permissions"), "jobs.<job>.permissions")?,
        cache: cache(fields.get("cache-mode"), "jobs.<job>.cache-mode")?,
        environment: environment(fields.get("environment"))?,
        secrets,
        checkout: fields
            .get("steps")
            .map_or(Ok(Checkout::NotPull), steps::checkout)?,
        calls,
    })
}

/// Returns what `said`, which stands at `place`, lets the run's token do.
///
/// # Errors
///
/// [`Unreadable::Misshapen`] with `place`, where it is of another form or gives a right in a word that the program does not know.
pub(super) fn token(said: Option<&Value>, place: &'static str) -> Result<TokenRights, Unreadable> {
    match said {
        None => Ok(TokenRights::NotSaid),
        Some(Value::String(all)) if all == "read-all" => Ok(TokenRights::Stated {
            writes: BTreeSet::new(),
        }),
        Some(Value::String(all)) if all == "write-all" => Ok(TokenRights::WritesEverything),
        Some(Value::Object(rights)) => writes(rights)
            .map(|writes| TokenRights::Stated { writes })
            .ok_or(Unreadable::Misshapen(place)),
        Some(_) => Err(Unreadable::Misshapen(place)),
    }
}

/// Returns those of `rights` that are given to write, or none where one is not of a form that the program reads.
fn writes(rights: &Map<String, Value>) -> Option<BTreeSet<RightName>> {
    let mut writes = BTreeSet::new();
    for (right, access) in rights {
        let right = RightName::read(right)?;
        match access.as_str()? {
            "write" => {
                writes.insert(right);
            }
            "read" | "none" => {}
            _ => return None,
        }
    }
    Some(writes)
}

/// Returns what `said`, which stands at `place`, asks of the repository's cache.
///
/// # Errors
///
/// [`Unreadable::Misshapen`] with `place`, where it is no word that the program knows.
pub(super) fn cache(said: Option<&Value>, place: &'static str) -> Result<CacheAccess, Unreadable> {
    match said.map(Value::as_str) {
        None => Ok(CacheAccess::NotSaid),
        Some(Some("write" | "write-only")) => Ok(CacheAccess::Filled),
        Some(Some("read" | "none")) => Ok(CacheAccess::NotFilled),
        Some(_) => Err(Unreadable::Misshapen(place)),
    }
}

/// Returns the environment that a job names by `said`: a name, or a map that holds one.
fn environment(said: Option<&Value>) -> Result<JobEnvironment, Unreadable> {
    let misshapen = Unreadable::Misshapen("jobs.<job>.environment");
    let name = match said {
        None => return Ok(JobEnvironment::NotSaid),
        Some(Value::Object(fields)) if each_of(fields, &ENVIRONMENT_KEYS) => fields.get("name"),
        Some(said) => Some(said),
    };
    let name = name.and_then(Value::as_str).ok_or(misshapen)?;
    if expressions::holds_one(name) {
        return Ok(JobEnvironment::WorkedOut);
    }
    EnvironmentName::read(name)
        .map(JobEnvironment::Named)
        .ok_or(misshapen)
}

/// Returns that a job hands every secret on to the workflow that it calls, where its `secrets` say so. Those that it hands on by name are found as every other is.
fn handed_on(said: Option<&Value>) -> Result<Option<Secret>, Unreadable> {
    match said {
        None | Some(Value::Object(_)) => Ok(None),
        Some(Value::String(word)) if word == "inherit" => Ok(Some(Secret::HandedOn)),
        Some(_) => Err(Unreadable::Misshapen("jobs.<job>.secrets")),
    }
}
