// SPDX-License-Identifier: Apache-2.0
//! Landing's rules, as `dev cases` answers them: each reads its case's arguments in landing's words, a pull as a pull as read writes it and a pull's text as a string, asks landing's rule, and writes its answer in the same words.
//!
//! A card is written as its key, as `"FO-12"`. A status is written as `{"status": …}`, a flaw as `{"flaw": …}`, an apply as `{"apply": …}` and a person's merge as `{"merges": "person"}`, each with what it says of beside it and who acts on it under `acts`; the sign-off as `{"sign_off": […]}`, with each thing that owes it, and a check as `{"check": …}`, both with no `acts`, since the board says who acts on each. A verdict is written as `{"verdict": …}`, with what it says and the named statuses that failed and that nothing requires, under `unrequired`. A case whose pull is not open, or whose repository does not say what it requires, for `landing.statuses`, or that names one pull twice, for `landing.flaws` and `landing.verdict`, cannot be read, as one whose arguments are of another shape.

use cli::Ruled;
use std::collections::BTreeMap;

use landing_domain::{
    Apply, Change, Ended, Flaw, Kept, Protected, Pulls, SignOff, Status, Touch, Touched,
    Unrequired, Verdict, WhoActs,
};
use serde::Deserialize;
use serde_json::{Value, json};
use wire::Time;
use wire::board::CheckName;
use wire::landing::{Login, PullRead, PullRef};
use wire::policy::{Repositories, RepositoryEntry, Requirement};

use super::{answer, args, ruled};

/// The arguments of `landing.cards`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    /// The pull's text.
    text: String,
}

/// The arguments of `landing.statuses`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Statuses {
    /// The pull, as read, which must be open.
    read: PullRead,
    /// Its repository's entry in `repositories.toml`, which must say what the repository requires.
    repository: RepositoryEntry,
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
    repositories: Vec<RepositoryEntry>,
    /// The program's own login.
    program: Login,
}

/// The arguments of `landing.verdict`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Judged {
    /// The card's pulls that were read.
    reads: Vec<PullRead>,
    /// The card's pulls that the read did not reach.
    unread: Vec<PullRef>,
    /// The entries of `repositories.toml`, in their order.
    repositories: Vec<RepositoryEntry>,
    /// The program's own login.
    program: Login,
    /// The requirements of the tags in effect on the card, as `tags.toml` writes them.
    require: Vec<Requirement>,
    /// The checks of the card that hold up `merge`, as the board gives them.
    checks: Vec<CheckName>,
    /// When the change's landing began.
    began: Time,
    /// The time now.
    now: Time,
}

/// The cards that a pull is for, of its text.
pub(super) fn cards(case: &Value) -> Ruled {
    answer(case, |args: Text| json!(landing_domain::cards(&args.text)))
}

/// What keeps an open pull from merging, of what the forge reports of it.
pub(super) fn statuses(case: &Value) -> Ruled {
    let kept = args::<Statuses>(case).and_then(|args| {
        let repository = &args.repository.spec;
        let required = repository.required.as_deref().ok_or_else(|| {
            format!(
                "gives an entry of {} that does not say what it requires, so that what keeps a pull there is not known.",
                repository.name
            )
        })?;
        match &args.read {
            PullRead::Open(open) => Ok(landing_domain::statuses(
                open,
                required,
                repository.merges(),
            )),
            PullRead::Merged { pull, statuses: _ } | PullRead::Closed { pull } => Err(format!(
                "gives a pull, {pull}, that is not open, and only an open pull is kept from merging."
            )),
        }
    });
    ruled(kept.map(|kept| Value::Array(kept.iter().map(status).collect())))
}

/// The flaws of a change.
pub(super) fn flaws(case: &Value) -> Ruled {
    let found = args::<Flaws>(case).and_then(|args| {
        let pulls = distinct(args.reads, args.unread)?;
        let table = Repositories {
            repository: args.repositories,
        };
        Ok(landing_domain::flaws(&pulls, &table, &args.program))
    });
    ruled(found.map(|found| Value::Array(found.iter().map(flaw).collect())))
}

/// The verdict on a change.
pub(super) fn verdict(case: &Value) -> Ruled {
    let verdict = args::<Judged>(case).and_then(|args| {
        let change = Change {
            pulls: distinct(args.reads, args.unread)?,
            require: args.require,
            checks: args.checks,
            sign_off: SignOff::NotGiven,
            lifts: BTreeMap::new(),
        };
        let table = Repositories {
            repository: args.repositories,
        };
        Ok(landing_domain::verdict(
            &change,
            &table,
            &args.program,
            args.began,
            args.now,
        ))
    });
    ruled(verdict.map(|verdict| written(&verdict)))
}

/// Returns the pulls of a change, or says why a change that names one twice cannot be read.
fn distinct(reads: Vec<PullRead>, unread: Vec<PullRef>) -> Result<Pulls, String> {
    Pulls::new(reads, unread).map_err(|twice| {
        format!(
            "names the pull {} twice, and a change's pulls are distinct.",
            twice.pull
        )
    })
}

/// Writes a verdict: what it says, and the named statuses that failed and that nothing requires.
fn written(verdict: &Verdict) -> Value {
    let named: Vec<Value> = verdict.unrequired().iter().map(unrequired).collect();
    let all = |kept: &[Kept]| kept.iter().map(keeps).collect::<Vec<_>>();
    match verdict {
        Verdict::MayMerge {
            pull,
            latest,
            unrequired: _,
        } => json!({
            "verdict": "may_merge", "pull": pull, "latest": latest, "unrequired": named,
        }),
        Verdict::Waits {
            kept,
            unrequired: _,
        } => json!({"verdict": "waits", "kept": all(kept), "unrequired": named}),
        Verdict::Ended {
            ended: Ended::Merged,
            unrequired: _,
        } => json!({"verdict": "ended", "how": "merged", "unrequired": named}),
        Verdict::Ended {
            ended: Ended::OutOfTime(kept),
            unrequired: _,
        } => json!({
            "verdict": "ended", "how": "out_of_time", "kept": all(kept), "unrequired": named,
        }),
    }
}

/// Writes one thing that keeps a change: a flaw as [`flaw`] writes it, a status as [`status`] writes it with its pull, an apply with its pull, a person's merge, the sign-off with the protected touches that owe it, or a check.
fn keeps(kept: &Kept) -> Value {
    match kept {
        Kept::Flaw(found) => flaw(found),
        Kept::Status {
            pull,
            status: keeping,
        } => {
            let mut written = status(keeping);
            if let Some(fields) = written.as_object_mut() {
                fields.insert("pull".to_owned(), json!(pull));
            }
            written
        }
        Kept::PersonMerges(pull) => {
            json!({"merges": "person", "pull": pull, "acts": acts(WhoActs::Person)})
        }
        Kept::Apply { pull, apply } => {
            let who = acts(apply.acts());
            match apply {
                Apply::Unreported(beginning) => json!({
                    "apply": "unreported", "pull": pull, "beginning": beginning.as_str(), "acts": who,
                }),
                Apply::Waiting(name) => json!({
                    "apply": "waiting", "pull": pull, "name": name.as_str(), "acts": who,
                }),
                Apply::Failed(name) => json!({
                    "apply": "failed", "pull": pull, "name": name.as_str(), "acts": who,
                }),
            }
        }
        Kept::SignOff(owed) => json!({"sign_off": owed.iter().map(protected).collect::<Vec<_>>()}),
        Kept::Check(check) => json!({"check": check}),
    }
}

/// Writes what owes a sign-off: a protected touch, with its pull, the touch by its name on landing's page, and the path of the file that shows it; or a pull whose files were not read or were listed only in part, as `"files": "unlisted"`, which no file lifts, apart from the touch `unshown`.
fn protected(owed: &Protected) -> Value {
    match &owed.touched {
        Touched::File { touch, path } => {
            json!({"pull": owed.pull, "touch": named(*touch), "path": path})
        }
        Touched::Unlisted => json!({"pull": owed.pull, "files": "unlisted"}),
    }
}

/// Returns the name of `touch` on landing's page.
const fn named(touch: Touch) -> &'static str {
    match touch {
        Touch::Dependencies => "dependencies",
        Touch::Build => "build",
        Touch::Ci => "ci",
        Touch::Agent => "agent",
        Touch::Guides => "guides",
        Touch::Tests => "tests",
        Touch::Binary => "binary",
        Touch::Hidden => "hidden",
        Touch::Unshown => "unshown",
    }
}

/// Writes a named status that failed and that nothing requires, with its pull.
fn unrequired(found: &Unrequired) -> Value {
    json!({"pull": found.pull, "name": found.status.as_str()})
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
        Flaw::RequiredUnknown(pull) => {
            json!({"flaw": "required_unknown", "pull": pull, "acts": acts})
        }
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
