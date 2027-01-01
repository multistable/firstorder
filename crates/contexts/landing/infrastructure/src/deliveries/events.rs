// SPDX-License-Identifier: Apache-2.0
//! Each event that GitHub sends, read into what its delivery says.
//!
//! GitHub names an event in a header and, for most, what was done in the body's `action`. An action that is not read asks for no other field, so that a delivery that says nothing to the program is never refused for what it lacks. Nor is one for the lack of a field that the program acts on nowhere, who did a thing and a pull's latest commit, since what it told would be lost with it.

use landing_domain::{
    EnvironmentName, InstallationAct, InstallationId, PullAct, PushAct, PushedTo, ReviewAct, Said,
    ThreadAct,
};
use landing_ports::Unreadable;
use serde::Deserialize;
use wire::landing::{Account, Commit, EventName, PullRef, RepositoryName};

use super::fields::{Fields, unless_missing};
use super::states::state;

/// What GitHub writes in a push where there is no commit: before a push that made what it was to, and after one that removed it.
const NO_COMMIT: &str = "0000000000000000000000000000000000000000";

/// An event that the program reads, of a closed set. The app asks GitHub for each of them, but for the two that GitHub sends to every app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadEvent {
    /// Something was done to a pull.
    Pull,
    /// Something was done to a review.
    Review,
    /// Something was done to a comment, on a pull or on an issue.
    Comment,
    /// Something was done to a comment of a thread.
    ThreadComment,
    /// A thread was resolved, or opened again.
    Thread,
    /// A check of a commit was made, or ended.
    CheckRun,
    /// A commit was given a status.
    Status,
    /// A branch or a tag was made, moved or removed.
    Push,
    /// A deployment came to a state.
    Deployment,
    /// Something was done to an installation (of the forge's app).
    Installation,
    /// The repositories of an installation (of the forge's app) changed.
    Repositories,
}

impl ReadEvent {
    /// Every event that the program reads.
    pub const ALL: [Self; 11] = [
        Self::Pull,
        Self::Review,
        Self::Comment,
        Self::ThreadComment,
        Self::Thread,
        Self::CheckRun,
        Self::Status,
        Self::Push,
        Self::Deployment,
        Self::Installation,
        Self::Repositories,
    ];

    /// Returns GitHub's name for the event.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pull => "pull_request",
            Self::Review => "pull_request_review",
            Self::Comment => "issue_comment",
            Self::ThreadComment => "pull_request_review_comment",
            Self::Thread => "pull_request_review_thread",
            Self::CheckRun => "check_run",
            Self::Status => "status",
            Self::Push => "push",
            Self::Deployment => "deployment_status",
            Self::Installation => "installation",
            Self::Repositories => "installation_repositories",
        }
    }

    /// Returns the event whose name is `name`; none where the program does not read it.
    #[must_use]
    pub fn of(name: &EventName) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|event| event.as_str() == name.as_str())
    }
}

/// What one event says; none where the program does not read what was done.
type Read = Result<Option<Said>, Unreadable>;

/// Returns what the delivery says whose event is `event` and whose body is `body`: [`Said::Unread`] where the event is no [`ReadEvent`], or where the program does not read what was done.
///
/// It reads what it is handed: [`verify`](super::verify) says whether the delivery is the forge's.
///
/// # Errors
///
/// [`Unreadable`], where `body` is no JSON object, or where it leaves out a field that what it says needs, or holds one that it says in another form.
pub fn said(event: &EventName, body: &[u8]) -> Result<Said, Unreadable> {
    let fields = Fields::parse(body)?;
    let read = match ReadEvent::of(event) {
        Some(ReadEvent::Pull) => pull(&fields),
        Some(ReadEvent::Review) => review(&fields),
        Some(ReadEvent::Comment) => comment(&fields),
        Some(ReadEvent::ThreadComment) => thread_comment(&fields),
        Some(ReadEvent::Thread) => thread(&fields),
        Some(ReadEvent::CheckRun) => check_run(&fields),
        Some(ReadEvent::Status) => status(&fields),
        Some(ReadEvent::Push) => push(&fields),
        Some(ReadEvent::Deployment) => deployment(&fields),
        Some(ReadEvent::Installation) => installation(&fields),
        Some(ReadEvent::Repositories) => repositories(&fields),
        None => Ok(None),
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
        latest: unless_missing(fields.value("pull_request.head.sha"))?,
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

/// Returns the delivery's sender, the account that GitHub names as who did what it says: a person's or a bot's. Where GitHub knows nobody who did, it names its placeholder account, `ghost`, which is returned as any other. A delivery may name no sender, by its login or its type, or an account of another type, and then there is none, since nothing acts on it and what the delivery told would be lost with it.
fn sender(fields: &Fields) -> Result<Option<Account>, Unreadable> {
    let login = unless_missing(fields.value("sender.login"))?;
    let word = unless_missing(fields.text("sender.type"))?;
    let Some((login, word)) = login.zip(word) else {
        return Ok(None);
    };
    match word {
        "User" => Ok(Some(Account::Person(login))),
        "Bot" => Ok(Some(Account::Bot(login))),
        _ => Ok(None),
    }
}

/// Returns the id at `path`, one end of a push: a commit's, or an annotated tag's own; none where GitHub writes that there is none.
fn end(fields: &Fields, path: &'static str) -> Result<Option<Commit>, Unreadable> {
    if fields.text(path)? == NO_COMMIT {
        return Ok(None);
    }
    fields.value(path).map(Some)
}
