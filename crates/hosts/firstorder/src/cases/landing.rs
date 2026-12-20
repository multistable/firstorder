// SPDX-License-Identifier: Apache-2.0
//! Landing's rules, as `dev cases` answers them: each reads its case's arguments in landing's words, as a pull as read writes them, asks landing's rule, and writes its answer in the same words.
//!
//! A status is written as `{"status": …}` and a flaw as `{"flaw": …}`, each with what it says of beside it and who acts on it under `acts`.

use cli::Ruled;
use landing_domain::{Flaw, Status, WhoActs};
use serde::Deserialize;
use serde_json::{Value, json};
use wire::landing::{Login, OpenPull, PullRead, PullRef};
use wire::policy::{Repositories, Repository};

use super::answer;

/// The arguments of `landing.statuses`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Statuses {
    /// The open pull, as read.
    pull: OpenPull,
    /// Its repository's entry in `repositories.toml`.
    repository: Repository,
}

/// The arguments of `landing.flaws`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Flaws {
    /// The card's pulls that were read.
    reads: Vec<PullRead>,
    /// The card's pulls that the read did not reach.
    unread: Vec<PullRef>,
    /// The entries of `repositories.toml`, in their order.
    repositories: Vec<Repository>,
    /// The program's own login.
    program: Login,
}

/// What keeps an open pull from merging, of what the forge reports of it.
pub(super) fn statuses(case: &Value) -> Ruled {
    answer(case, |args: Statuses| {
        let kept = landing_domain::statuses(&args.pull, &args.repository);
        Value::Array(kept.iter().map(status).collect())
    })
}

/// The flaws of a change.
pub(super) fn flaws(case: &Value) -> Ruled {
    answer(case, |args: Flaws| {
        let table = Repositories {
            repository: args.repositories,
        };
        let found = landing_domain::flaws(&args.reads, &args.unread, &table, &args.program);
        Value::Array(found.iter().map(flaw).collect())
    })
}

/// Writes a status that keeps a pull, with who acts on it.
fn status(status: &Status) -> Value {
    let acts = acts(status.acts());
    match status {
        Status::Failed(name) => json!({"status": "failed", "name": name.as_str(), "acts": acts}),
        Status::Waiting(name) => json!({"status": "waiting", "name": name.as_str(), "acts": acts}),
        Status::Conflict => json!({"status": "conflict", "acts": acts}),
        Status::Behind(by) => json!({"status": "behind", "by": by, "acts": acts}),
        Status::Thread(by) => json!({"status": "thread", "by": by, "acts": acts}),
        Status::ChangesAsked(by) => json!({"status": "changes_asked", "by": by, "acts": acts}),
    }
}

/// Writes a flaw of a change, with who acts on it.
fn flaw(flaw: &Flaw) -> Value {
    let acts = acts(flaw.acts());
    match flaw {
        Flaw::NoPull => json!({"flaw": "no_pull", "acts": acts}),
        Flaw::Unread(pull) => json!({"flaw": "unread", "pull": pull, "acts": acts}),
        Flaw::Unnamed(pull) => json!({"flaw": "unnamed", "pull": pull, "acts": acts}),
        Flaw::Draft(pull) => json!({"flaw": "draft", "pull": pull, "acts": acts}),
        Flaw::OtherBase(pull) => json!({"flaw": "other_base", "pull": pull, "acts": acts}),
        Flaw::Fork(pull) => json!({"flaw": "fork", "pull": pull, "acts": acts}),
        Flaw::OtherBot(pull) => json!({"flaw": "other_bot", "pull": pull, "acts": acts}),
        Flaw::Closed(pull) => json!({"flaw": "closed", "pull": pull, "acts": acts}),
        Flaw::Several { repository, pulls } => json!({
            "flaw": "several",
            "repository": repository.as_str(),
            "pulls": pulls.iter().map(|number| number.get()).collect::<Vec<_>>(),
            "acts": acts,
        }),
    }
}

/// Writes who acts.
const fn acts(who: WhoActs) -> &'static str {
    match who {
        WhoActs::Nobody => "nobody",
        WhoActs::Author => "author",
        WhoActs::Opener => "opener",
        WhoActs::Person => "person",
    }
}
