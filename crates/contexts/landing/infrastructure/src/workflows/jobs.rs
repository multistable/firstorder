// SPDX-License-Identifier: Apache-2.0
//! A workflow's jobs, and what it and each of them say of the run's token and of the cache.

use std::collections::BTreeSet;

use landing_domain::EnvironmentName;
use landing_domain::workflows::{
    CacheAccess, Job, JobEnvironment, JobName, RightName, Secret, TokenRights,
};
use serde_json::{Map, Value};

use super::{Unreadable, expressions};

/// The action that checks a repository's code out.
const CHECKOUT: &str = "actions/checkout";

/// Returns the jobs that `jobs` maps by their names. Each is given the secrets `shared`, those of the workflow's own `env`, but for one that calls another workflow, to which GitHub hands no such variable.
///
/// # Errors
///
/// [`Unreadable::Misshapen`] where there is none, or where one is of a form that the program does not read.
pub(super) fn read(jobs: &Value, shared: &BTreeSet<Secret>) -> Result<Vec<Job>, Unreadable> {
    jobs.as_object()
        .filter(|jobs| !jobs.is_empty())
        .ok_or(Unreadable::Misshapen("jobs"))?
        .iter()
        .map(|(name, said)| job(name, said, shared))
        .collect()
}

/// Returns the job `name`, of which the workflow says `said`.
fn job(name: &str, said: &Value, shared: &BTreeSet<Secret>) -> Result<Job, Unreadable> {
    let misshapen = Unreadable::Misshapen("jobs.<job>");
    let fields = said.as_object().ok_or(misshapen)?;
    let calls = fields.contains_key("uses");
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
        takes_pull: takes_pull(said),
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
    let Some(said) = said else {
        return Ok(JobEnvironment::NotSaid);
    };
    let name = said
        .get("name")
        .unwrap_or(said)
        .as_str()
        .ok_or(Unreadable::Misshapen("jobs.<job>.environment"))?;
    if expressions::holds_one(name) {
        return Ok(JobEnvironment::WorkedOut);
    }
    EnvironmentName::read(name)
        .map(JobEnvironment::Named)
        .ok_or(Unreadable::Misshapen("jobs.<job>.environment"))
}

/// Returns that a job hands every secret on to the workflow that it calls, where its `secrets` say so. Those that it hands on by name are found as every other is.
fn handed_on(said: Option<&Value>) -> Result<Option<Secret>, Unreadable> {
    match said {
        None | Some(Value::Object(_)) => Ok(None),
        Some(Value::String(word)) if word == "inherit" => Ok(Some(Secret::HandedOn)),
        Some(_) => Err(Unreadable::Misshapen("jobs.<job>.secrets")),
    }
}

/// Returns whether a step anywhere in `said` checks out the code of a pull request.
fn takes_pull(said: &Value) -> bool {
    match said {
        Value::Object(fields) => {
            checks_out_pull(fields) == Some(true) || fields.values().any(takes_pull)
        }
        Value::Array(several) => several.iter().any(takes_pull),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => false,
    }
}

/// Returns whether `step` checks out the code of a pull request: its commit or its repository, as an input of the checkout names it. None where the step checks nothing out, or names neither.
fn checks_out_pull(step: &Map<String, Value>) -> Option<bool> {
    let (action, _) = step.get("uses")?.as_str()?.split_once('@')?;
    let inputs = step.get("with")?.as_object()?;
    let names = |name: &str| ["ref", "repository"].contains(&name.to_ascii_lowercase().as_str());
    Some(
        action.eq_ignore_ascii_case(CHECKOUT)
            && inputs
                .iter()
                .filter(|(name, _)| names(name))
                .filter_map(|(_, value)| value.as_str())
                .any(expressions::names_pull),
    )
}
