// SPDX-License-Identifier: Apache-2.0
//! The verdict on a change, as laws 6, 8, 9, 10, 16 and 27 of landing's page state: it may merge one pull, at the commit that was read; or it waits, on each thing that keeps it; or its landing ended, merged or out of time. Beside each, the named statuses that failed on its open pulls and that nothing requires.

use std::collections::{BTreeMap, BTreeSet};

use wire::Time;
use wire::board::{CheckName, SIGNOFF, Stage};
use wire::landing::{Commit, Login, OpenPull, PullRead, PullRef, RepositoryName, StatusName};
use wire::object::RepositorySpec;
use wire::policy::{Repositories, Requirement};

use crate::account::ours;
use crate::flaws::{Flaw, flaws};
use crate::order::{Apply, First, first};
use crate::policy::{naming, requires_unknown};
use crate::pulls::{Pulled, Pulls};
use crate::statuses::{Standing, Status, standing, statuses};
use crate::touches::{Touch, Touched, touches};
use crate::who_acts::WhoActs;

/// The longest that a change waits, in seconds, from when its landing began, before its landing ends out of time: three days.
pub const WAITS_AT_MOST_SECONDS: u32 = 3 * 24 * 60 * 60;

/// A change as a verdict judges it: its pulls, the requirements of the tags in effect on its card, the checks of its card that hold up `merge`, as the board gives them, whether its sign-off was given, and what each repository's own file lifts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// Its pulls, each named once.
    pub pulls: Pulls,
    /// The requirements of the tags in effect on its card, in the order of the tags and of their requirements.
    pub require: Vec<Requirement>,
    /// The checks of its card that hold up `merge`, in the order that the board gives them; [`SIGNOFF`] among them is the sign-off, said once.
    pub checks: Vec<CheckName>,
    /// Whether its sign-off was given, as the card's check [`SIGNOFF`] says.
    pub sign_off: SignOff,
    /// The protected touches that each repository's own file lifts, by the repository's name; a repository that it does not name lifts none.
    pub lifts: BTreeMap<RepositoryName, BTreeSet<Touch>>,
}

/// Whether a change's sign-off was given: the go for the whole change, as it was seen, by the addressee of its sign-off ask, who is the card's engineer, or by an admin. It is read from the card's check [`SIGNOFF`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignOff {
    /// It was given.
    Given,
    /// It was not given.
    NotGiven,
}

/// What an open pull of a change owes a sign-off for: a protected touch that one of its files shows, which the pull's repository's own file does not lift; or, as [`Touched::Unlisted`], its files not read or listed only in part, which no file lifts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Protected {
    /// The pull.
    pub pull: PullRef,
    /// The touch, with what shows it.
    pub touched: Touched,
}

/// What judging a change answers, with the named statuses that failed on its open pulls and that nothing requires, which keep nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The program may merge this pull, its own, at this commit, which is the one that was read.
    MayMerge {
        /// The pull.
        pull: PullRef,
        /// Its latest commit, as read, which the merge is pinned to.
        latest: Commit,
        /// The named statuses that failed and that nothing requires.
        unrequired: Vec<Unrequired>,
    },
    /// The change waits, on each thing that keeps it, in their order.
    Waits {
        /// What keeps it, at least one thing.
        kept: Vec<Kept>,
        /// The named statuses that failed and that nothing requires.
        unrequired: Vec<Unrequired>,
    },
    /// The change's landing ended.
    Ended {
        /// How it ended.
        ended: Ended,
        /// The named statuses that failed and that nothing requires.
        unrequired: Vec<Unrequired>,
    },
}

impl Verdict {
    /// Returns the named statuses that failed on the change's open pulls and that nothing requires.
    #[must_use]
    pub fn unrequired(&self) -> &[Unrequired] {
        match self {
            Self::MayMerge {
                pull: _,
                latest: _,
                unrequired,
            }
            | Self::Waits {
                kept: _,
                unrequired,
            }
            | Self::Ended {
                ended: _,
                unrequired,
            } => unrequired,
        }
    }
}

/// How a change's landing ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    /// Each of its repositories landed.
    Merged,
    /// It waited [`WAITS_AT_MOST_SECONDS`] from when its landing began, on these things, in their order.
    OutOfTime(Vec<Kept>),
}

/// One thing that keeps a change from merging now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    /// A flaw of the change.
    Flaw(Flaw),
    /// A status that keeps the open pull of the change's first repository that has not landed.
    Status {
        /// The pull.
        pull: PullRef,
        /// The status.
        status: Status,
    },
    /// That open pull is a person's, which the program never merges: a person merges it.
    PersonMerges(PullRef),
    /// The apply of a merged pull of the change's first repository that has not landed.
    Apply {
        /// The pull.
        pull: PullRef,
        /// What keeps its apply.
        apply: Apply,
    },
    /// The change's sign-off, which it owes for these protected touches, in the order of its pulls and of their touches.
    SignOff(Vec<Protected>),
    /// A check of the card that holds up `merge`, as the board gives it.
    Check(CheckName),
}

impl Kept {
    /// Returns who acts on it, as its flaw, its status or its apply says; a person who may write to the repository, on a person's pull; and none on a sign-off or a check, whose acting the board says.
    #[must_use]
    pub const fn acts(&self) -> Option<WhoActs> {
        match self {
            Self::Flaw(flaw) => Some(flaw.acts()),
            Self::Status { pull: _, status } => Some(status.acts()),
            Self::PersonMerges(_) => Some(WhoActs::Person),
            Self::Apply { pull: _, apply } => Some(apply.acts()),
            Self::SignOff(_) | Self::Check(_) => None,
        }
    }
}

/// A named status that failed on an open pull of the change, and that nothing requires of that pull: it keeps nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unrequired {
    /// The pull.
    pub pull: PullRef,
    /// The named status.
    pub status: StatusName,
}

/// Returns the verdict on `change`, under `table`, where the program's own account is `program`, its landing began at `began`, and it is now `now`.
///
/// A change with a flaw waits on its flaws alone. Otherwise its landing ended merged where each of its repositories landed. Otherwise the first of its repositories in the table's order that has not landed decides: an open pull there may merge where nothing keeps it; else the change waits on what keeps that pull, or that repository's applies, then on its sign-off where it owes one, then on each check of the card that holds up `merge`. The check [`SIGNOFF`] is that sign-off: where the change owes it for a touch, or it was given, the check is not said again. A change that waits ended out of time once [`WAITS_AT_MOST_SECONDS`] passed from `began`.
#[must_use]
pub fn verdict(
    change: &Change,
    table: &Repositories,
    program: &Login,
    began: Time,
    now: Time,
) -> Verdict {
    let unrequired = unrequired(&change.pulls, table, &change.require);
    let found = flaws(&change.pulls, table, program);
    let owing = sign_off(change);
    let answered = owing.is_some() || given(change.sign_off);
    let checks = owing.into_iter().chain(
        change
            .checks
            .iter()
            .filter(move |check| !(answered && check.as_str() == SIGNOFF))
            .cloned()
            .map(Kept::Check),
    );
    let kept: Vec<Kept> = if found.is_empty() {
        match first(&change.pulls, table) {
            None => {
                return Verdict::Ended {
                    ended: Ended::Merged,
                    unrequired,
                };
            }
            Some(First::Applying(applying)) => applying
                .into_iter()
                .map(|(pull, apply)| Kept::Apply { pull, apply })
                .chain(checks)
                .collect(),
            Some(First::Open { repository, pull }) => {
                let owed = owed(repository, &change.require);
                let keeping: Vec<Kept> = statuses(pull, &owed, repository.merges())
                    .into_iter()
                    .map(|status| Kept::Status {
                        pull: pull.pull.clone(),
                        status,
                    })
                    .chain(
                        (!ours(&pull.author, program))
                            .then(|| Kept::PersonMerges(pull.pull.clone())),
                    )
                    .chain(checks)
                    .collect();
                if keeping.is_empty() {
                    return Verdict::MayMerge {
                        pull: pull.pull.clone(),
                        latest: pull.latest.clone(),
                        unrequired,
                    };
                }
                keeping
            }
        }
    } else {
        found.into_iter().map(Kept::Flaw).collect()
    };
    if now.seconds_since(began) >= i64::from(WAITS_AT_MOST_SECONDS) {
        Verdict::Ended {
            ended: Ended::OutOfTime(kept),
            unrequired,
        }
    } else {
        Verdict::Waits { kept, unrequired }
    }
}

/// Returns whether `sign_off` was given.
const fn given(sign_off: SignOff) -> bool {
    match sign_off {
        SignOff::Given => true,
        SignOff::NotGiven => false,
    }
}

/// Returns the sign-off that `change` owes, none where it was given or where it owes none: each protected touch that a file of each of its open pulls shows, in their order and in the order of their touches, that the pull's repository's own file does not lift; and each of those pulls whose files were not read, or were listed only in part, whatever its repository's file lifts, since a lift names a touch that a file shows.
fn sign_off(change: &Change) -> Option<Kept> {
    match change.sign_off {
        SignOff::Given => return None,
        SignOff::NotGiven => {}
    }
    let owed: Vec<Protected> = change
        .pulls
        .each()
        .filter_map(|(_, pulled)| open(pulled))
        .flat_map(|open| {
            let lifted = change.lifts.get(&open.pull.repository);
            touches(open.files.as_ref())
                .into_iter()
                .filter(move |touched| match touched {
                    Touched::File { touch, path: _ } => {
                        touch.protected() && !lifted.is_some_and(|lifts| lifts.contains(touch))
                    }
                    Touched::Unlisted => true,
                })
                .map(|touched| Protected {
                    pull: open.pull.clone(),
                    touched,
                })
        })
        .collect();
    (!owed.is_empty()).then_some(Kept::SignOff(owed))
}

/// Returns the pull as read of `pulled`, where it is open.
fn open(pulled: Pulled<'_>) -> Option<&OpenPull> {
    match pulled {
        Pulled::Read(PullRead::Open(open)) => Some(open),
        Pulled::Read(
            PullRead::Merged {
                pull: _,
                statuses: _,
            }
            | PullRead::Closed { pull: _ },
        )
        | Pulled::Unread => None,
    }
}

/// Returns the named statuses that an open pull of `repository` owes, in their order: the repository's own required ones, which its entry says, since a change with an open pull where it does not has a flaw, and is judged by its flaws alone; then each that a requirement of `require` names before `merge` of that repository.
fn owed(repository: &RepositorySpec, require: &[Requirement]) -> Vec<StatusName> {
    repository
        .required
        .iter()
        .flatten()
        .cloned()
        .chain(tagged(&repository.name, require))
        .collect()
}

/// Returns the named statuses that a requirement of `require` names before `merge` of `repository`, in their order.
fn tagged<'a>(
    repository: &'a RepositoryName,
    require: &'a [Requirement],
) -> impl Iterator<Item = StatusName> + 'a {
    require
        .iter()
        .filter_map(move |requirement| match requirement {
            Requirement::Status {
                status,
                repository: Some(named),
                before: Stage::Merge,
            } if named == repository => Some(status.clone()),
            Requirement::Status {
                status: _,
                repository: _,
                before: Stage::Brief | Stage::Build | Stage::Landing | Stage::Merge | Stage::Done,
            }
            | Requirement::Check {
                check: _,
                before: _,
            } => None,
        })
}

/// Returns, for each open pull of `pulls` in their order, each named status that failed on it and that nothing requires of it, neither its repository's entry in `table` nor a requirement of `require`, once, in the order of its first run. Of a pull whose repository's entry does not say what it requires it returns none, since the repository may require each.
fn unrequired(pulls: &Pulls, table: &Repositories, require: &[Requirement]) -> Vec<Unrequired> {
    pulls
        .each()
        .filter_map(|(_, pulled)| open(pulled))
        .filter(|open| !requires_unknown(table, &open.pull.repository))
        .flat_map(|open| {
            let required: BTreeSet<StatusName> = naming(table, &open.pull.repository)
                .flat_map(|repository| repository.required.iter().flatten().cloned())
                .chain(tagged(&open.pull.repository, require))
                .collect();
            let mut seen = BTreeSet::new();
            open.statuses
                .iter()
                .map(|run| &run.name)
                .filter(|name| !required.contains(*name) && seen.insert(*name))
                .filter(|name| standing(name, &open.statuses) == Standing::Failed)
                .map(|name| Unrequired {
                    pull: open.pull.clone(),
                    status: name.clone(),
                })
                .collect::<Vec<_>>()
        })
        .collect()
}
