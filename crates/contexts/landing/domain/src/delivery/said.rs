// SPDX-License-Identifier: Apache-2.0
//! What a delivery (of the forge) says, as one value of a closed set, each with what was done, its act.
//!
//! It is what the forge told when it sent the delivery, and never what the forge holds now: a rule that must know that reads the forge. No value holds the words of a review or a comment, so that nothing takes them for anything but words.

use wire::Open;
use wire::landing::{
    Account, BranchName, Commit, EventName, PullRef, RepositoryName, StatusName, StatusState,
};

use super::{EnvironmentName, InstallationId};

/// What a delivery says.
///
/// Where it says who did a thing, it says the delivery's sender: the account that the forge names as who did it, which is a placeholder account of the forge's where the forge knows nobody who did, and is no proof of who acted. The program acts on none of these, nor on a pull's latest commit, so each is none where the delivery does not name it, and so is a sender that is neither a person's account nor a bot's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// Something was done to a pull.
    Pull {
        /// The pull.
        pull: PullRef,
        /// Its latest commit, as the delivery has it, where it does.
        latest: Option<Commit>,
        /// What was done.
        act: PullAct,
    },
    /// Something was done to a review of a pull: whatever the forge calls one, words alone that neither approve nor ask for changes among them. Which it is is not said, so a rule that must know reads the forge.
    Review {
        /// The pull.
        pull: PullRef,
        /// The account that did it, where the delivery names one: of a review that was taken back, whoever took it back, who need not be the reviewer.
        by: Option<Account>,
        /// What was done.
        act: ReviewAct,
    },
    /// A comment (on a pull) was written or edited.
    Comment {
        /// The pull.
        pull: PullRef,
        /// The account that did it, where the delivery names one.
        by: Option<Account>,
    },
    /// Something was done to a thread of a pull. Which thread is not said.
    Thread {
        /// The pull.
        pull: PullRef,
        /// The account that did it, where the delivery names one.
        by: Option<Account>,
        /// What was done.
        act: ThreadAct,
    },
    /// A named status reported a run on a commit.
    Status {
        /// The repository of the commit.
        repository: RepositoryName,
        /// The commit.
        commit: Commit,
        /// The status's name.
        name: StatusName,
        /// Where the run stands.
        state: Open<StatusState>,
    },
    /// A push reached the forge.
    Push {
        /// The repository.
        repository: RepositoryName,
        /// What was pushed to.
        to: PushedTo,
        /// What the push did to it.
        act: PushAct,
        /// The account that pushed, as the forge knows it, where the delivery names one, and never the name that git writes in a commit.
        by: Option<Account>,
    },
    /// A deployment reported its state.
    Deployment {
        /// The repository.
        repository: RepositoryName,
        /// The environment that it is of.
        environment: EnvironmentName,
        /// The commit that it puts there.
        commit: Commit,
        /// Where it stands, in the words of a status's state.
        state: Open<StatusState>,
    },
    /// Something was done to an installation (of the forge's app).
    Installation {
        /// The installation.
        installation: InstallationId,
        /// What was done.
        act: InstallationAct,
    },
    /// The program does not read the delivery's event, or what was done.
    Unread {
        /// The name of its event.
        event: EventName,
        /// The forge's word for what was done; none where the body has none.
        action: Option<String>,
    },
}

impl Said {
    /// Returns the pull that something was done to, by what the delivery says: none where it says none, as of a named status or a push, which name a commit, and of an event that the program does not read.
    #[must_use]
    pub const fn pull(&self) -> Option<&PullRef> {
        match self {
            Self::Pull {
                pull,
                latest: _,
                act: _,
            }
            | Self::Review {
                pull,
                by: _,
                act: _,
            }
            | Self::Comment { pull, by: _ }
            | Self::Thread {
                pull,
                by: _,
                act: _,
            } => Some(pull),
            Self::Status {
                repository: _,
                commit: _,
                name: _,
                state: _,
            }
            | Self::Push {
                repository: _,
                to: _,
                act: _,
                by: _,
            }
            | Self::Deployment {
                repository: _,
                environment: _,
                commit: _,
                state: _,
            }
            | Self::Installation {
                installation: _,
                act: _,
            }
            | Self::Unread {
                event: _,
                action: _,
            } => None,
        }
    }
}

/// What was done to a pull.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PullAct {
    /// It was opened, or opened again.
    Opened,
    /// Its commits, its title, its text, its base or its being a draft changed, or it entered or left a merge queue.
    Updated,
    /// It merged.
    Merged,
    /// It was closed without merging.
    Closed,
}

/// What was done to a review.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewAct {
    /// It was given, or edited.
    Given,
    /// It was taken back.
    TakenBack,
}

/// What was done to a thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadAct {
    /// Words of it were written, edited or removed.
    Commented,
    /// It was resolved.
    Resolved,
    /// It was opened again, after it was resolved.
    Reopened,
}

/// What a push was to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushedTo {
    /// A branch.
    Branch(BranchName),
    /// Anything else that git names a commit by, such as a tag, by its whole name, as `refs/tags/v1`.
    Elsewhere(String),
}

/// What a push did to what it was to, with its ends.
///
/// Each end of a push to a branch is a commit. Of a push to anything else it is the id that the forge gives, which of an annotated tag names the tag, an object of git's own, and no commit: a read of a commit by that id finds none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushAct {
    /// It made it.
    Made {
        /// What it stands at.
        at: Commit,
    },
    /// It moved it, forwards or not.
    Moved {
        /// What it stood at.
        from: Commit,
        /// What it stands at.
        to: Commit,
    },
    /// It removed it.
    Removed {
        /// What it stood at.
        from: Commit,
    },
}

/// What was done to an installation (of the forge's app).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallationAct {
    /// It was made.
    Made,
    /// It was suspended, so that the app may do nothing under it.
    Suspended,
    /// It was resumed, after it was suspended.
    Resumed,
    /// It was removed.
    Removed,
    /// The repositories that it covers changed. Both lists may be empty, as where it covered every repository and now covers chosen ones, so what it covers is the forge's to say.
    Repositories {
        /// Those that it covers now and did not, in the forge's order.
        added: Vec<RepositoryName>,
        /// Those that it covered and does not now, in the forge's order.
        removed: Vec<RepositoryName>,
    },
}
