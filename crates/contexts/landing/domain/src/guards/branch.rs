// SPDX-License-Identifier: Apache-2.0
//! What is told of what guards a default branch: whether an agent can change it with nobody asked, as law 37 of landing's page states.

use wire::LineLevel;

use super::rules::{
    BranchRule, GuardsRead, LaterPush, OlderProtection, OwnersAsked, OwnersFile, Passes, PullRule,
    RuleAsks, RulesRead, TeamsAsked,
};
use super::words::{Approver, Told};

/// Returns what is told of the default branch that `read` holds, one thing at least. That it is well is told only where nothing else is.
pub(super) fn told(read: &GuardsRead) -> Vec<Told<'_>> {
    let rules = match &read.rules {
        RulesRead::NotRead => return vec![Told::RulesNotShown],
        RulesRead::Read(rules) => rules,
    };
    let asked = asked(rules);
    let mut told = Vec::new();
    told.extend((asked.level() != LineLevel::Ok).then_some(asked));
    told.extend(kept(rules).then_some(Told::KeptApproval));
    // An older protection adds to the rules that were shown, so it may ask for whatever they do not.
    if !told.is_empty() && read.older == OlderProtection::NotShown {
        told = vec![Told::OlderNotShown];
    }
    told.extend(passed(rules));
    if told.is_empty() {
        told.push(asked);
    }
    told
}

/// Returns what `rules` ask of a change, all together, since the forge holds a change to each of them: that it is well, or the first thing that lets an agent change the branch with nobody asked.
fn asked(rules: &[BranchRule]) -> Told<'_> {
    if closed(rules) {
        return Told::Closed;
    }
    let pulls = || pulls(rules);
    if pulls().next().is_none() {
        return Told::NoPull;
    }
    let owners = pulls().find_map(|pull| match &pull.owners {
        OwnersAsked::No => None,
        OwnersAsked::Yes(file) => Some(file),
    });
    let teams = |asked| pulls().any(|pull| pull.teams == asked);
    if owners == Some(&OwnersFile::EveryPath) {
        return Told::Approved(Approver::CodeOwner);
    }
    if teams(TeamsAsked::EveryPath) {
        return Told::Approved(Approver::Team);
    }
    match owners {
        Some(OwnersFile::NotRead) => Told::OwnersNotShown,
        Some(OwnersFile::Missing) => Told::NoOwnersFile,
        Some(OwnersFile::SomePaths(path)) => Told::SomeOwners(path),
        Some(OwnersFile::EveryPath) | None => {
            if teams(TeamsAsked::SomePaths) {
                Told::SomeTeams
            } else if pulls().any(|pull| pull.approvals > 0) {
                Told::CountAlone
            } else {
                Told::NoApproval
            }
        }
    }
}

/// Returns whether one of `rules` has nobody change the branch but who may pass it by.
fn closed(rules: &[BranchRule]) -> bool {
    rules.iter().any(|rule| rule.asks == RuleAsks::Nothing)
}

/// Returns what each of `rules` asks of a pull request, of those that ask for one.
fn pulls(rules: &[BranchRule]) -> impl Iterator<Item = &PullRule> {
    rules.iter().filter_map(|rule| match &rule.asks {
        RuleAsks::Nothing => None,
        RuleAsks::Pull(pull) => Some(pull),
    })
}

/// Returns whether an approval that `rules` ask for counts on after a later push: none of them takes it back. Where nobody's is asked for, or nobody can change the branch, there is none to count.
fn kept(rules: &[BranchRule]) -> bool {
    !closed(rules)
        && pulls(rules).any(approved)
        && pulls(rules).all(|pull| pull.later_push == LaterPush::KeepsIt)
}

/// Returns whether somebody has to approve a pull request for `pull` to let it through: where it asks for an owner of the code alone and the repository names none, nobody does.
fn approved(pull: &PullRule) -> bool {
    let owners = match &pull.owners {
        OwnersAsked::No | OwnersAsked::Yes(OwnersFile::Missing) => false,
        OwnersAsked::Yes(
            OwnersFile::NotRead | OwnersFile::SomePaths(_) | OwnersFile::EveryPath,
        ) => true,
    };
    owners || pull.approvals > 0 || pull.teams != TeamsAsked::No
}

/// Returns what is told of who may pass `rules` by: that the account that asked may pass one, or that it was not shown of one; none where it may pass none of them.
fn passed(rules: &[BranchRule]) -> Option<Told<'static>> {
    let any = |passes| rules.iter().any(|rule| rule.passes == passes);
    if any(Passes::May) {
        Some(Told::MayPass)
    } else {
        any(Passes::NotShown).then_some(Told::PassesNotShown)
    }
}
