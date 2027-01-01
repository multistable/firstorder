// SPDX-License-Identifier: Apache-2.0
//! The words of each thing that is told of a default branch, in one table: its level, what is so, and what to change, or to look at by hand.
//!
//! They are for whoever owns the repository, who may never have met this program. So they say GitHub's own words for what is changed there, which is where the mend is made.

use wire::LineLevel;
use wire::landing::{BranchName, FilePath, GuardLine, RepositoryName};

/// Whose approval a default branch asks for, for every path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Approver {
    /// An owner of the code.
    CodeOwner,
    /// A named team.
    Team,
}

/// One thing that is told of a default branch, of a closed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Told<'a> {
    /// It takes a change by a pull request alone, which this approver has to approve, and the account that asked cannot bypass its rules.
    Approved(Approver),
    /// It takes a change only from those who may bypass its rules, and the account that asked may not.
    Closed,
    /// Nothing asks for a pull request.
    NoPull,
    /// A pull request needs nobody's approval.
    NoApproval,
    /// An owner's approval is asked for, and the repository has no owners file.
    NoOwnersFile,
    /// An owner's approval is asked for, and the owners file at this path does not plainly give every path an owner.
    SomeOwners(&'a FilePath),
    /// A named team's approval is asked for, for paths that are not plainly every one.
    SomeTeams,
    /// A count of approvals is asked for, and nobody is named.
    CountAlone,
    /// An approval still counts after a later push.
    KeptApproval,
    /// The account that asked may bypass a rule.
    MayBypass,
    /// Whether the account that asked may bypass the rules was not shown.
    BypassNotShown,
    /// No account asked, and so whether one may bypass the rules is not known.
    NoAccount,
    /// The rules were not shown.
    RulesNotShown,
    /// An older protection may guard it, which was not shown.
    OlderNotShown,
    /// An owner's approval is asked for, and the owners file was not shown.
    OwnersNotShown,
}

impl Told<'_> {
    /// Returns how the thing stands. Each risk here is the team's own to take, and so is warned of and is no failure.
    pub(super) const fn level(self) -> LineLevel {
        match self {
            Self::Approved(_) | Self::Closed => LineLevel::Ok,
            Self::NoPull
            | Self::NoApproval
            | Self::NoOwnersFile
            | Self::SomeOwners(_)
            | Self::SomeTeams
            | Self::CountAlone
            | Self::KeptApproval
            | Self::MayBypass => LineLevel::Warn,
            Self::BypassNotShown
            | Self::NoAccount
            | Self::RulesNotShown
            | Self::OlderNotShown
            | Self::OwnersNotShown => LineLevel::NotKnown,
        }
    }

    /// Returns the line that tells the thing of the branch `main` of `repository`.
    pub(super) fn line(self, repository: &RepositoryName, main: &BranchName) -> GuardLine {
        GuardLine {
            level: self.level(),
            says: self.says(repository, main),
            mend: self.mend().map(str::to_owned),
        }
    }

    /// Returns what is so of the branch `branch` of `repository`.
    fn says(self, repository: &RepositoryName, branch: &BranchName) -> String {
        let main = format!("`{branch}` of `{repository}`");
        match self {
            Self::Approved(approver) => {
                let approver = match approver {
                    Approver::CodeOwner => "a code owner",
                    Approver::Team => "a named team",
                };
                format!(
                    "{main} takes changes by pull request alone, each approved by {approver}, and the account that asked cannot bypass its rules."
                )
            }
            Self::Closed => format!(
                "{main} takes a change only from those who may bypass its rules, and the account that asked may not."
            ),
            Self::NoPull => format!(
                "An agent that writes code can push straight to {main}: no rule asks for a pull request. Nobody sees the change before it is part of the branch."
            ),
            Self::NoApproval => format!(
                "An agent can open a pull request in `{repository}` and merge it by itself: no rule of `{branch}` asks for anybody's approval."
            ),
            Self::NoOwnersFile => format!(
                "{main} asks for a code owner's approval, and the repository has no file that names one. A change can be merged with no owner asked."
            ),
            Self::SomeOwners(path) => format!(
                "{main} asks for a code owner's approval, and `{path}` names no owner for some paths. A change to those paths can be merged with no owner asked."
            ),
            Self::SomeTeams => format!(
                "{main} asks for a named team's approval of some paths, and not plainly of every one. A change to the others can be merged with nobody of that team asked."
            ),
            Self::CountAlone => format!(
                "The main branch of `{repository}` is guarded by a count of approvals alone. firstorder's app can approve a pull request that somebody else opened, and an agent that writes code holds that right while it works."
            ),
            Self::KeptApproval => format!(
                "An approval in `{repository}` still counts after a later push. An agent can add code to a pull request that was approved, and it can be merged though whoever approved it never saw that code."
            ),
            Self::MayBypass => format!(
                "The account that asked may bypass rules of {main}. Where that account is firstorder's app, those rules hold no agent back."
            ),
            Self::BypassNotShown => format!(
                "Who may bypass the rules of {main} is not known: GitHub did not show it. This is no sign that all is well."
            ),
            Self::NoAccount => format!(
                "Who may bypass the rules of {main} is not known: the command asked with no token, so GitHub answered for no account. This is no sign that all is well."
            ),
            Self::RulesNotShown => format!(
                "What the rules of {main} ask is not known: GitHub did not show them. This is no sign that all is well."
            ),
            Self::OlderNotShown => format!(
                "What guards {main} is not known: GitHub says that it is protected, and shows an older protection to an administrator alone. This is no sign that all is well."
            ),
            Self::OwnersNotShown => format!(
                "Whose approval {main} asks for is not known: it asks for a code owner's, and GitHub did not show the file that names them. This is no sign that all is well."
            ),
        }
    }

    /// Returns what to change, or to look at by hand where the thing is not known; none where it is well.
    const fn mend(self) -> Option<&'static str> {
        Some(match self {
            Self::Approved(_) | Self::Closed => return None,
            Self::NoPull => {
                "In a ruleset of the branch, ask for a pull request, and for a code owner's approval, or a named team's."
            }
            Self::NoApproval | Self::CountAlone => {
                "Ask for a code owner's approval, or a named team's."
            }
            Self::NoOwnersFile => {
                "Write the file `.github/CODEOWNERS`, and give every path an owner in its first line: `*`, and then who owns it."
            }
            Self::SomeOwners(_) => {
                "Give every path an owner in the file's first line: `*`, and then who owns it; and leave no later line without one."
            }
            Self::SomeTeams => {
                "Ask for the team's approval of `**/*`, or for a code owner's approval too."
            }
            Self::KeptApproval => {
                "In the ruleset that asks for approvals, have GitHub dismiss them when new commits are pushed."
            }
            Self::MayBypass => {
                "Take firstorder's app, and each role that it has, off the list of who may bypass the ruleset."
            }
            Self::BypassNotShown => {
                "Look at who may bypass each ruleset of the branch: firstorder's app must not be among them."
            }
            Self::NoAccount => {
                "Set `FIRSTORDER_FORGE_TOKEN` to a token of firstorder's app, or of an administrator, and ask again."
            }
            Self::RulesNotShown => {
                "Look at the rulesets of the repository and of its organisation: one of them must ask for a pull request, and for a code owner's approval, or a named team's."
            }
            Self::OlderNotShown => {
                "Look at the branch protection in the repository's settings, or ask the same in a ruleset, which GitHub shows."
            }
            Self::OwnersNotShown => {
                "Look at the file `CODEOWNERS`, in `.github`, at the repository's root or in `docs`: it must give every path an owner."
            }
        })
    }
}
