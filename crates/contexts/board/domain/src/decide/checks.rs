// SPDX-License-Identifier: Apache-2.0
//! Checks: a named condition on a card, its state set by people, a build or the platform, and its waiver, which no one gives to continuous integration, a sign-off or an approval.

use wire::access::Caller;
use wire::board::{Check, CheckSet, CheckState, CheckWaived, Event, Role, Stage, Waive};
use wire::{Code, Open};

use super::moving::citation_refusal;
use super::who::{Refused, Who, may, refuse, words};
use crate::card::{Card, Standing};
use crate::citation::{Cited, judge_waiver_citation};
use crate::given::{Author, Given};

/// The checks that no one may waive: continuous integration, a sign-off and an approval.
pub const NEVER_WAIVED: [&str; 3] = ["ci", "signoff", "approval"];

/// Every stage, in the order in which a card meets them.
const STAGES: [Stage; 5] = [
    Stage::Build,
    Stage::Brief,
    Stage::Landing,
    Stage::Merge,
    Stage::Done,
];

/// The checks that only a person passes: a sign-off and an approval.
const PERSONS: [&str; 2] = ["signoff", "approval"];

/// Decides a check's state.
pub(super) fn check(
    card: &Card,
    command: &Check,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    let who = Who::of(caller);
    may(
        who,
        &[Who::Engineer, Who::Laptop, Who::Build, Who::Platform],
        "set a check",
    )?;
    let passes = match command.state {
        CheckState::Passed | CheckState::Waived | CheckState::NotNeeded => true,
        CheckState::Pending | CheckState::Failed | CheckState::Rejected => false,
    };
    if who.agent() && passes && PERSONS.contains(&command.check.as_str()) {
        return Err(refuse(
            Code::PersonSignoff,
            &format!(
                "Only a person passes the check `{}`, never an agent.",
                command.check
            ),
        ));
    }
    let required: Vec<Stage> = card
        .tags
        .keys()
        .filter_map(|name| given.tags.get(name))
        .flat_map(|declared| &declared.requires)
        .filter(|required| required.check == command.check)
        .map(|required| required.before)
        .collect();
    let stages = STAGES
        .into_iter()
        .filter(|stage| required.contains(stage))
        .map(Open::Known)
        .collect();
    let set = CheckSet {
        check: command.check.clone(),
        subject: Open::Known(command.subject),
        stages,
        state: Open::Known(command.state),
        url: command.url.clone(),
        detail: command.detail.clone(),
    };
    if card.checks.contains(&set) {
        return Err(refuse(
            Code::Duplicate,
            "The check stands so already: setting it changes nothing.",
        ));
    }
    Ok(vec![Event::CheckSet(set)])
}

/// Decides a waiver: by an engineer, or by a build that cites an engineer's words.
pub(super) fn waive(
    card: &Card,
    command: &Waive,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    let who = Who::of(caller);
    if who == Who::Build {
        let cited = command
            .cites
            .and_then(|comment| card.comments.get(&comment))
            .filter(|words| words.standing == Standing::Stands)
            .map(|words| Cited {
                author: words.author,
                sort: given.cited.unwrap_or(Author::Agent),
                at: words.at,
            });
        if command.cites.is_none() {
            return Err(refuse(
                Code::PersonOnly,
                "Only a person waives a check, or a build that cites an engineer's words.",
            ));
        }
        judge_waiver_citation(cited.as_ref())
            .map_err(|code| citation_refusal(code, Role::WaitingToStart))?;
    } else {
        may(who, &[Who::Engineer], "waive a check")?;
    }
    let Some(set) = card
        .checks
        .iter()
        .find(|set| set.check == command.check && set.subject == Open::Known(command.subject))
    else {
        return Err(refuse(
            Code::NoCheck,
            &format!("The card has no check `{}`.", command.check),
        ));
    };
    if NEVER_WAIVED.contains(&command.check.as_str()) {
        return Err(refuse(
            Code::NeverWaivable,
            &format!(
                "No one may waive `{}`: continuous integration, a sign-off and an approval are never waived.",
                command.check
            ),
        ));
    }
    if set.state == Open::Known(CheckState::Waived) {
        return Err(refuse(Code::Duplicate, "The check is waived already."));
    }
    words(&command.reason, "reason")?;
    Ok(vec![Event::CheckWaived(CheckWaived {
        check: command.check.clone(),
        subject: Open::Known(command.subject),
        reason: command.reason.clone(),
        cites: command.cites,
    })])
}
