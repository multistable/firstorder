// SPDX-License-Identifier: Apache-2.0
//! Each event that GitHub sends, read into what its delivery says.
//!
//! GitHub names an event in a header and, for most, what was done in the body's `action`. An action that is not read asks for no other field, so that a delivery that says nothing to the program is never refused for what it lacks.

use landing_domain::{
    EnvironmentName, EventName, InstallationAct, InstallationId, PullAct, PushAct, PushedTo,
    ReviewAct, Said, ThreadAct,
};
use serde::Deserialize;
use wire::landing::{Account, Commit, PullRef, RepositoryName};

use super::fields::{Fields, Unreadable};
use super::states::state;

/// What GitHub writes in a push where there is no commit: before a push that made what it was to, and after one that removed it.
const NO_COMMIT: &str = "0000000000000000000000000000000000000000";

/// What one event says; none where the program does not read what was done.
type Read = Result<Option<Said>, Unreadable>;

/// Returns what the delivery says whose event is `event` and whose body is `body`: [`Said::Unread`] where the program does not read that event, or what was done.
///
/// It reads what it is handed: [`verify`](super::verify) says whether the delivery is the forge's.
///
/// # Errors
///
/// [`Unreadable`], where `body` is no JSON object, or where it leaves out a field that what it says needs, or holds one in another form.
pub fn said(event: &EventName, body: &[u8]) -> Result<Said, Unreadable> {
    let fields = Fields::parse(body)?;
    // An event that is added here is added to the tests' `EVENTS` too, in `deliveries/bodies.rs`: by that list the app is held to ask for it.
    let read = match event.as_str() {
        "pull_request" => pull(&fields),
        "pull_request_review" => review(&fields),
        "issue_comment" => comment(&fields),
        "pull_request_review_comment" => thread_comment(&fields),
        "pull_request_review_thread" => thread(&fields),
        "check_run" => check_run(&fields),
        "status" => status(&fields),
        "push" => push(&fields),
        "deployment_status" => deployment(&fields),
        "installation" => installation(&fields),
        "installation_repositories" => repositories(&fields),
        _ => Ok(None),
    }?;
    Ok(read.unwrap_or_else(|| Said::Unread {
        event: event.clone(),
        action: fields.text("action").ok().map(str::to_owned),
    }))
}

/// Reads `pull_request`.
fn pull(fields: &Fields) -> Read {
    let act = match fields.text("action")? {
        "opened" | "reopened" => PullAct::Opened,
        "synchronize" | "edited" | "converted_to_draft" | "ready_for_review" | "enqueued"
        | "dequeued" => PullAct::Updated,
        "closed" => {
            if fields.value("pull_request.merged")? {
                PullAct::Merged
            } else {
                PullAct::Closed
            }
        }
        _ => return Ok(None),
    };
    Ok(Some(Said::Pull {
        pull: pull_at(fields, "pull_request.number")?,
        latest: fields.value("pull_request.head.sha")?,
        act,
    }))
}

/// Reads `pull_request_review`. The review's `state` is not read, so one of words alone, which GitHub calls `commented`, is given as any other.
fn review(fields: &Fields) -> Read {
    let act = match fields.text("action")? {
        "submitted" | "edited" => ReviewAct::Given,
        "dismissed" => ReviewAct::TakenBack,
        _ => return Ok(None),
    };
    Ok(Some(Said::Review {
        pull: pull_at(fields, "pull_request.number")?,
        by: sender(fields)?,
        act,
    }))
}

/// Reads `issue_comment`, which GitHub sends for a comment on an issue and on a pull alike: only the second holds `issue.pull_request`.
fn comment(fields: &Fields) -> Read {
    match fields.text("action")? {
        "created" | "edited" => {}
        _ => return Ok(None),
    }
    if !fields.hold("issue.pull_request") {
        return Ok(None);
    }
    Ok(Some(Said::Comment {
        pull: pull_at(fields, "issue.number")?,
        by: sender(fields)?,
    }))
}

/// Reads `pull_request_review_comment`. A comment that is removed counts, since a thread goes with its last one.
fn thread_comment(fields: &Fields) -> Read {
    match fields.text("action")? {
        "created" | "edited" | "deleted" => on_thread(fields, ThreadAct::Commented),
        _ => Ok(None),
    }
}

/// Reads `pull_request_review_thread`.
fn thread(fields: &Fields) -> Read {
    match fields.text("action")? {
        "resolved" => on_thread(fields, ThreadAct::Resolved),
        "unresolved" => on_thread(fields, ThreadAct::Reopened),
        _ => Ok(None),
    }
}

/// Reads a delivery that says that `act` was done to a thread.
fn on_thread(fields: &Fields, act: ThreadAct) -> Read {
    Ok(Some(Said::Thread {
        pull: pull_at(fields, "pull_request.number")?,
        by: sender(fields)?,
        act,
    }))
}

/// Reads `check_run`, whose result stands in `conclusion` once its `status` is `completed`.
fn check_run(fields: &Fields) -> Read {
    match fields.text("action")? {
        "created" | "completed" => {}
        _ => return Ok(None),
    }
    let word = match fields.text("check_run.status")? {
        "completed" => fields.text("check_run.conclusion")?,
        running => running,
    };
    Ok(Some(Said::Status {
        repository: repository(fields)?,
        commit: fields.value("check_run.head_sha")?,
        name: fields.value("check_run.name")?,
        state: state(word),
    }))
}

/// Reads `status`, a commit's status, which has no action.
fn status(fields: &Fields) -> Read {
    Ok(Some(Said::Status {
        repository: repository(fields)?,
        commit: fields.value("sha")?,
        name: fields.value("context")?,
        state: state(fields.text("state")?),
    }))
}

/// Reads `push`, which has no action. Who pushed is its `sender`, an account, and not its `pusher`, a name and an address as git writes them.
fn push(fields: &Fields) -> Read {
    let full = fields.text("ref")?;
    let to = match full.strip_prefix("refs/heads/") {
        Some(branch) => PushedTo::Branch(branch.parse().map_err(|_| Unreadable::Misshapen("ref"))?),
        None if full.starts_with("refs/") => PushedTo::Elsewhere(full.to_owned()),
        None => return Err(Unreadable::Misshapen("ref")),
    };
    let act = match (end(fields, "before")?, end(fields, "after")?) {
        (None, Some(at)) => PushAct::Made { at },
        (Some(from), Some(to)) => PushAct::Moved { from, to },
        (Some(from), None) => PushAct::Removed { from },
        (None, None) => return Err(Unreadable::Misshapen("after")),
    };
    Ok(Some(Said::Push {
        repository: repository(fields)?,
        to,
        act,
        by: sender(fields)?,
    }))
}

/// Reads `deployment_status`.
fn deployment(fields: &Fields) -> Read {
    match fields.text("action")? {
        "created" => {}
        _ => return Ok(None),
    }
    let environment = "deployment.environment";
    Ok(Some(Said::Deployment {
        repository: repository(fields)?,
        environment: EnvironmentName::read(fields.text(environment)?)
            .ok_or(Unreadable::Misshapen(environment))?,
        commit: fields.value("deployment.sha")?,
        state: state(fields.text("deployment_status.state")?),
    }))
}

/// Reads `installation`.
fn installation(fields: &Fields) -> Read {
    let act = match fields.text("action")? {
        "created" => InstallationAct::Made,
        "suspend" => InstallationAct::Suspended,
        "unsuspend" => InstallationAct::Resumed,
        "deleted" => InstallationAct::Removed,
        _ => return Ok(None),
    };
    on_installation(fields, act)
}

/// A repository of an installation's lists.
#[derive(Deserialize)]
struct Covered {
    /// Its name.
    full_name: RepositoryName,
}

/// Reads `installation_repositories`.
fn repositories(fields: &Fields) -> Read {
    match fields.text("action")? {
        "added" | "removed" => {}
        _ => return Ok(None),
    }
    let named = |path| -> Result<Vec<RepositoryName>, Unreadable> {
        let covered: Vec<Covered> = fields.value(path)?;
        Ok(covered.into_iter().map(|one| one.full_name).collect())
    };
    let act = InstallationAct::Repositories {
        added: named("repositories_added")?,
        removed: named("repositories_removed")?,
    };
    on_installation(fields, act)
}

/// Reads a delivery that says that `act` was done to an installation.
fn on_installation(fields: &Fields, act: InstallationAct) -> Read {
    Ok(Some(Said::Installation {
        installation: InstallationId::numbered(fields.value("installation.id")?),
        act,
    }))
}

/// Returns the repository that the delivery is of.
fn repository(fields: &Fields) -> Result<RepositoryName, Unreadable> {
    fields.value("repository.full_name")
}

/// Returns the pull of the delivery's repository whose number stands at `number`.
fn pull_at(fields: &Fields, number: &'static str) -> Result<PullRef, Unreadable> {
    Ok(PullRef {
        repository: repository(fields)?,
        number: fields.value(number)?,
    })
}

/// Returns the delivery's sender, the account that GitHub names as who did what it says: a person's or a bot's, and no other type of account. Where GitHub knows nobody who did, it names its placeholder account, `ghost`, which is returned as any other. A push and a review thread's event may name no sender, and are then refused.
fn sender(fields: &Fields) -> Result<Account, Unreadable> {
    let login = fields.value("sender.login")?;
    match fields.text("sender.type")? {
        "User" => Ok(Account::Person(login)),
        "Bot" => Ok(Account::Bot(login)),
        _ => Err(Unreadable::Misshapen("sender.type")),
    }
}

/// Returns the id at `path`, one end of a push: a commit's, or an annotated tag's own; none where GitHub writes that there is none.
fn end(fields: &Fields, path: &'static str) -> Result<Option<Commit>, Unreadable> {
    if fields.text(path)? == NO_COMMIT {
        return Ok(None);
    }
    fields.value(path).map(Some)
}
