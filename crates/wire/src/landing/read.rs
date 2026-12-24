// SPDX-License-Identifier: Apache-2.0
//! A pull as the forge was read: its state (of a pull), and of an open one what landing judges of it.
//!
//! A pull is one value, so that a merged pull carries only the named statuses of the commit that its merge made, and a closed one nothing more. Each field is one that a law of landing's page reads; the forge's own words stop at the reader that fills these types.
//!
//! A pull as read only enters the program, as a policy file does, so each of its shapes refuses a key that it does not know: a misspelt key never reads as one left out, which could pass a pull that should wait. A sum that its tag sorts carries its shared fields in each case, never in a flattened field, since serde refuses no unknown key beside a flattened one.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Time;
use crate::landing::{
    BranchName, Commit, FilePath, Login, PullNumber, PullRef, RepositoryName, StatusName,
};
use crate::open::{Grows, Open};
use crate::sample::Sample;

/// What the forge says of one pull at one moment, sorted by its state (of a pull), which is written under the key `state`: open, with what landing judges of it; merged into its base; or closed without merging.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum PullRead {
    /// Open, with what landing judges of it.
    Open(OpenPull),
    /// Merged into its base.
    Merged {
        /// The pull.
        pull: PullRef,
        /// Its named statuses on the commit that its merge made: each run of a name, as the forge reports it. Empty where none has reported.
        statuses: Vec<StatusRun>,
    },
    /// Closed without merging.
    Closed {
        /// The pull.
        pull: PullRef,
    },
}

impl PullRead {
    /// Returns the pull that was read.
    #[must_use]
    pub const fn pull(&self) -> &PullRef {
        match self {
            Self::Open(open) => &open.pull,
            Self::Merged { pull, statuses: _ } | Self::Closed { pull } => pull,
        }
    }
}

/// What landing judges of an open pull.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenPull {
    /// The pull.
    pub pull: PullRef,
    /// The account that opened it.
    pub author: Account,
    /// Whether it is a draft, which its author has not yet offered to merge.
    pub draft: bool,
    /// Whether its branch stands in another repository, a fork, rather than in its own.
    pub fork: bool,
    /// The branch that it merges into.
    pub base: BranchName,
    /// Its repository's main branch, as the forge names it.
    pub main: BranchName,
    /// How many commits its base holds that it does not.
    pub behind: u32,
    /// Whether it conflicts with its base, so that the forge cannot merge it as it stands.
    pub conflict: bool,
    /// Its latest commit, at the tip of its branch: the one that its named statuses are reported on, and that a merge of it is pinned to.
    pub latest: Commit,
    /// Its named statuses at its latest commit: each run of a name, as the forge reports it.
    pub statuses: Vec<StatusRun>,
    /// Its open threads; a thread that was resolved is not read.
    pub threads: Vec<Thread>,
    /// Its reviews, oldest first; a comment that gives no review is not read.
    pub reviews: Vec<Review>,
    /// Its files, as the forge lists them at its latest commit. Absent where they were not read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<PullFiles>,
}

/// The files (of a pull) that the forge lists of an open pull, and whether the list holds every one of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PullFiles {
    /// The files, in the forge's order.
    pub listed: Vec<PullFile>,
    /// Whether the list holds every file that the pull changes; the forge lists a pull's files only up to a limit of its own.
    pub whole: bool,
}

/// A file (of a pull): one file that an open pull changes, as the forge lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PullFile {
    /// Its path, as the pull leaves it.
    pub path: FilePath,
    /// The path that it was renamed or copied from. Absent where it was neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<FilePath>,
    /// Its edit (of a file), from a set that may grow.
    pub edit: Open<FileEdit>,
    /// Its part of the pull's patch, as the forge shows it: empty where there is nothing to show. Absent where the forge left it out, as it does for a large file and a binary one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<String>,
}

/// An edit (of a file): how a pull changes one file, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileEdit {
    /// The pull adds it.
    Added,
    /// The pull removes it.
    Removed,
    /// The pull changes it where it stands.
    Modified,
    /// The pull moves it from another path, and may change it.
    Renamed,
    /// The pull copies it from another path, which stays, and may change it.
    Copied,
}

impl Grows for FileEdit {}

/// An account of the forge: a person's, or a bot's, which is a program's account.
#[derive(
    Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Account {
    /// A person, by their login.
    Person(Login),
    /// A program, by its login.
    Bot(Login),
}

/// One run of a named status, as the forge reports it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusRun {
    /// Its name.
    pub name: StatusName,
    /// Its state (of a status), from a set that may grow.
    pub state: Open<StatusState>,
    /// When it finished. Absent while it runs, and where the forge gives no time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Time>,
}

/// Where a run of a named status stands, from a set that may grow: a state that the program does not know is read as one that runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusState {
    /// It has not finished.
    Pending,
    /// It finished, and found nothing wrong.
    Passed,
    /// It was passed over, by the rule that runs it.
    Skipped,
    /// It was stopped before it finished.
    Cancelled,
    /// It finished, and found something wrong.
    Failed,
}

impl Grows for StatusState {}

/// An open thread: a conversation on a pull, by the account that opened it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thread {
    /// The account that opened it.
    pub by: Account,
}

/// A review: an account's word on a pull as a whole, sorted by what it says, which is written under the key `said`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "said", rename_all = "snake_case", deny_unknown_fields)]
pub enum Review {
    /// The pull may merge, as far as the reviewer is concerned.
    Approved {
        /// The account that gave it.
        by: Account,
    },
    /// The pull needs changes first.
    ChangesAsked {
        /// The account that gave it.
        by: Account,
    },
    /// The forge took back the reviewer's earlier review.
    Dismissed {
        /// The account whose review was taken back.
        by: Account,
        /// What was taken back, and by whom. Absent where the forge did not say.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dismissal: Option<Dismissal>,
    },
}

impl Review {
    /// Returns the account that gave it.
    #[must_use]
    pub const fn by(&self) -> &Account {
        match self {
            Self::Approved { by }
            | Self::ChangesAsked { by }
            | Self::Dismissed { by, dismissal: _ } => by,
        }
    }
}

/// A dismissal: what it took back, and the account that took it back, with that account's rights.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dismissal {
    /// What the dismissed review had said.
    pub was: Was,
    /// The account that dismissed it.
    pub by: Account,
    /// That account's rights in the pull's repository.
    pub rights: Rights,
}

/// What a dismissed review had said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Was {
    /// An approval.
    Approved,
    /// A request for changes.
    ChangesAsked,
}

/// What an account may do in a repository.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rights {
    /// One of the owner's own people, who may write to it.
    Write,
    /// One of the owner's own people, who may only read it.
    Read,
    /// A collaborator from outside, who is none of the owner's own people, whatever they may do.
    Outside,
}

/// Returns the files of the sample open pull, listed whole: one modified, one removed, one renamed with nothing to show, and one added whose text the forge left out.
fn files() -> PullFiles {
    let file = |path: &str, was: Option<&str>, edit: FileEdit, patch: Option<&str>| PullFile {
        path: FilePath::named(path),
        was: was.map(FilePath::named),
        edit: Open::Known(edit),
        patch: patch.map(str::to_owned),
    };
    PullFiles {
        listed: vec![
            file(
                "src/lib.rs",
                None,
                FileEdit::Modified,
                Some("@@ -1 +1 @@\n-old\n+new"),
            ),
            file(
                "tests/old.rs",
                None,
                FileEdit::Removed,
                Some("@@ -1 +0,0 @@\n-old"),
            ),
            file(
                "src/new.rs",
                Some("src/old.rs"),
                FileEdit::Renamed,
                Some(""),
            ),
            file("logo.png", None, FileEdit::Added, None),
        ],
        whole: true,
    }
}

impl Sample for PullRead {
    /// Returns an open pull of the program's, with a status of each state, an open thread, a dismissed request for changes, and a file of each edit but a copy, the renamed one with nothing to show and the added one whose text the forge left out; one whose dismissal the forge did not say, and whose files were not read; a merged pull whose merge's commit reported one status; and a closed one.
    fn samples() -> Vec<Self> {
        let pull = PullRef {
            repository: RepositoryName::named("multistable/firstorder"),
            number: PullNumber::numbered(12),
        };
        let person = Account::Person(Login::named("ada"));
        let run = |name: &str, state: StatusState, at: Option<Time>| StatusRun {
            name: StatusName::named(name),
            state: Open::Known(state),
            at,
        };
        let status = |state: StatusState, at: Option<Time>| run("ci-ok", state, at);
        let open = OpenPull {
            pull: pull.clone(),
            author: Account::Bot(Login::named("firstorder")),
            draft: false,
            fork: false,
            base: BranchName::named("main"),
            main: BranchName::named("main"),
            behind: 3,
            conflict: false,
            latest: Commit::named("4b825dc642cb6eb9a060e54bf8d69288fbee4904"),
            statuses: vec![
                status(StatusState::Pending, None),
                status(StatusState::Passed, Some(Time::sample())),
                status(StatusState::Skipped, Some(Time::sample())),
                status(StatusState::Cancelled, Some(Time::sample())),
                status(StatusState::Failed, Some(Time::sample())),
            ],
            threads: vec![Thread { by: person.clone() }],
            reviews: vec![
                Review::ChangesAsked { by: person.clone() },
                Review::Dismissed {
                    by: person.clone(),
                    dismissal: Some(Dismissal {
                        was: Was::ChangesAsked,
                        by: person.clone(),
                        rights: Rights::Write,
                    }),
                },
            ],
            files: Some(files()),
        };
        let unsaid = OpenPull {
            reviews: vec![Review::Dismissed {
                by: person,
                dismissal: None,
            }],
            files: None,
            ..open.clone()
        };
        vec![
            Self::Open(open),
            Self::Open(unsaid),
            Self::Merged {
                pull: pull.clone(),
                statuses: vec![run(
                    "apply/production",
                    StatusState::Passed,
                    Some(Time::sample()),
                )],
            },
            Self::Closed { pull },
        ]
    }
}
