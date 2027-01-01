// SPDX-License-Identifier: Apache-2.0
//! What is told of what guards a default branch: whether an agent can change it with nobody asked, as law 37 of landing's page states.

use wire::LineLevel;

use super::rules::{
    BranchRule, Bypass, GuardsRead, LaterPush, OlderProtection, OwnersAsked, OwnersFile, PullRule,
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
    told.extend(bypassed(rules));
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

/// Returns whether one of `rules` has nobody change the branch but who may bypass it.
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

/// Returns whether an approval that `rules` ask for still counts after a later push, and nobody of those whose approval they ask for has to see that push. One rule that takes it back does so for all. One that has somebody approve the last push takes none back, and any other person than whoever pushed will do for it: so it is enough where nobody is named, and never where an owner or a team is. Where nobody's approval is asked for, or nobody can change the branch, there is none to count.
fn kept(rules: &[BranchRule]) -> bool {
    let any = |later| pulls(rules).any(|pull| pull.later_push == later);
    if closed(rules) || any(LaterPush::TakesItBack) {
        false
    } else if pulls(rules).any(named) {
        true
    } else {
        pulls(rules).any(|pull| pull.approvals > 0) && !any(LaterPush::AsksAnybody)
    }
}

/// Returns whether an owner of the code, or somebody of a named team, has to approve a pull request for `pull` to let it through: where it asks for an owner and the repository names none, none does.
fn named(pull: &PullRule) -> bool {
    let owners = match &pull.owners {
        OwnersAsked::No | OwnersAsked::Yes(OwnersFile::Missing) => false,
        OwnersAsked::Yes(
            OwnersFile::NotRead | OwnersFile::SomePaths(_) | OwnersFile::EveryPath,
        ) => true,
    };
    owners || pull.teams != TeamsAsked::No
}

/// Returns what is told of who may bypass `rules`: that the account that asked may bypass one, or that of one this is not known, and why; none where it may bypass none of them.
fn bypassed(rules: &[BranchRule]) -> Option<Told<'static>> {
    let any = |bypass| rules.iter().any(|rule| rule.bypass == bypass);
    if any(Bypass::May) {
        Some(Told::MayBypass)
    } else if any(Bypass::NoAccount) {
        Some(Told::NoAccount)
    } else {
        any(Bypass::NotShown).then_some(Told::BypassNotShown)
    }
}
