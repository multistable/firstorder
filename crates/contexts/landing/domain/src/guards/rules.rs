// SPDX-License-Identifier: Apache-2.0
//! What guards a repository, as the forge was read to say it: its default branch, each rule of that branch that guards it, and the workflows.
//!
//! Each thing that the forge did not show is a case of its own here, never folded into one that says that there is none, so that a silence is never told as well.

use wire::landing::{BranchName, Commit, FilePath};

use crate::workflows::Workflows;

/// What guards one repository, at one commit of its default branch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuardsRead {
    /// The default branch.
    pub branch: BranchName,
    /// The commit that it stood at, where the workflows and the owners file were read.
    pub commit: Commit,
    /// Its rules.
    pub rules: RulesRead,
    /// Whether an older protection may guard it beside its rules.
    pub older: OlderProtection,
    /// The workflows.
    pub workflows: Workflows,
}

/// The rules of the default branch that guard it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RulesRead {
    /// They were not read, or not all of them, so that nothing is known of what they ask.
    NotRead,
    /// They were read; empty where no rule guards it.
    Read(Vec<BranchRule>),
}

/// A rule that guards the default branch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchRule {
    /// What it asks.
    pub asks: RuleAsks,
    /// Whether the account that asked may bypass it.
    pub bypass: Bypass,
}

/// What a rule asks of a change to the default branch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleAsks {
    /// That nobody make one, but who may bypass the rule.
    Nothing,
    /// That it come by a pull request, which meets this.
    Pull(PullRule),
}

/// What a rule asks of a pull request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullRule {
    /// How many people have to approve it, whoever they are.
    pub approvals: u32,
    /// Whether an owner of the code has to.
    pub owners: OwnersAsked,
    /// Whether a named team has to.
    pub teams: TeamsAsked,
    /// What becomes of an approval after a later push.
    pub later_push: LaterPush,
}

/// Whether a rule asks for the approval of an owner of the code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnersAsked {
    /// It does not.
    No,
    /// It does, and the owners file, which says who they are, says this.
    Yes(OwnersFile),
}

/// What the owners file says: the file of the repository that gives paths their owners.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnersFile {
    /// It was not read, and so whose approval is asked for is not known.
    NotRead,
    /// The repository has none, so that no path has an owner.
    Missing,
    /// It stands at this path, and does not plainly give every path an owner.
    SomePaths(FilePath),
    /// It gives every path an owner.
    EveryPath,
}

/// Whether a rule asks for the approval of a named team.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeamsAsked {
    /// It does not.
    No,
    /// It does, for paths that are not plainly every one.
    SomePaths,
    /// It does, for every path.
    EveryPath,
}

/// What becomes of an approval after a later push to the pull request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaterPush {
    /// It still counts.
    KeepsIt,
    /// It still counts, and the last push needs the approval of somebody who did not push it, whoever that is.
    AsksAnybody,
    /// It is taken back.
    TakesItBack,
}

/// Whether the account that asked the forge may bypass a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bypass {
    /// It may not.
    Never,
    /// It may, always or by a pull request alone.
    May,
    /// The forge did not say, or said it in a word that the program does not know.
    NotShown,
    /// No account asked, so that there is none of which the forge could say it.
    NoAccount,
}

/// Whether an older protection may guard the default branch: a rule of the forge's from before its rulesets, which it shows to an administrator alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OlderProtection {
    /// None does, as the forge says.
    None,
    /// One may: the forge says that the branch is protected, and not that no older protection does it.
    NotShown,
}
