// SPDX-License-Identifier: Apache-2.0
//! Landing's rules, as `dev cases` answers them: each reads its case's arguments in landing's words, as a pull as read writes them, asks landing's rule, and writes its answer in the same words.
//!
//! A status is written as `{"status": …}` and a flaw as `{"flaw": …}`, each with what it says of beside it and who acts on it under `acts`. A case whose pull is not open, for `landing.statuses`, or that names one pull twice, for `landing.flaws`, cannot be read, as one whose arguments are of another shape.

use cli::Ruled;
use landing_domain::{Flaw, Pulls, Status, WhoActs};
use serde::Deserialize;
use serde_json::{Value, json};
use wire::Outcome;
use wire::landing::{Login, PullRead, PullRef};
use wire::policy::{Repositories, Repository};

use super::args;

/// The arguments of `landing.statuses`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Statuses {
    /// The pull, as read, which must be open.
    read: PullRead,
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
    let judged = args::<Statuses>(case).and_then(|args| match &args.read {
        PullRead::Open(open) => Ok(landing_domain::statuses(open, &args.repository)),
        PullRead::Merged { pull } | PullRead::Closed { pull } => Err(format!(
            "gives a pull, {pull}, that is not open, and only an open pull is kept from merging."
        )),
    });
    match judged {
        Ok(kept) => Ruled::Outcome(Outcome::Ok(Value::Array(kept.iter().map(status).collect()))),
        Err(why) => Ruled::Unreadable(why),
    }
}

/// The flaws of a change.
pub(super) fn flaws(case: &Value) -> Ruled {
    let judged = args::<Flaws>(case).and_then(|args| {
        let pulls = Pulls::new(args.reads, args.unread).map_err(|twice| {
            format!(
                "names the pull {} twice, and a change's pulls are distinct.",
                twice.pull
            )
        })?;
        let table = Repositories {
            repository: args.repositories,
        };
        Ok(landing_domain::flaws(&pulls, &table, &args.program))
    });
    match judged {
        Ok(found) => Ruled::Outcome(Outcome::Ok(Value::Array(found.iter().map(flaw).collect()))),
        Err(why) => Ruled::Unreadable(why),
    }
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
