// SPDX-License-Identifier: Apache-2.0
//! Checks: a named condition on a card, its state set by people, a build or the platform, and its waiver. One guard judges both commands: `check` never waives, only the actor that first set a check sets its state after, no check is named `proof`, and the three checks that board knows by name are never an agent's to set, nor let go by anyone.

use wire::access::{Caller, Role as PersonRole};
use wire::board::{
    Check, CheckName, CheckSet, CheckState, CheckWaived, PROOF, SIGNOFF, Stage, Subject, Waive,
};
use wire::log::Event;
use wire::{Code, Open};

use super::citing::{on_card, waiver_refusal};
use super::who::{Refused, Who, actor, may, refuse, words};
use crate::card::{Card, Standing};
use crate::citation::{Cited, judge_waiver_citation};
use crate::given::{Author, Given};
use crate::tags::in_effect;

/// The three checks that board knows by name, continuous integration, a sign-off and an approval: no agent sets them, and no one waives them or says that they are not needed.
pub const NEVER_WAIVED: [&str; 3] = ["ci", SIGNOFF, "approval"];

/// Every stage, in the order in which a card meets them.
const STAGES: [Stage; 5] = [
    Stage::Build,
    Stage::Brief,
    Stage::Landing,
    Stage::Merge,
    Stage::Done,
];

/// How a command says a check's state: `check` sets it, and `waive` lets it go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Saying {
    /// `check`, which sets a state.
    Set,
    /// `waive`, which lets the check go.
    Waive,
}

/// Decides a check's state.
pub(super) fn check(
    card: &Card,
    command: &Check,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    may(
        Who::of(caller),
        &[Who::Engineer, Who::Laptop, Who::Build, Who::Platform],
        "set a check",
    )?;
    if command.check.as_str() == PROOF {
        return Err(refuse(
            Code::BadRequest,
            "No check is named `proof`: say what ran on the card's change by the command `proof`, with one entry for each repository. An engineer's laptop sends it, or a build's turn.",
        ));
    }
    may_say(
        card,
        &command.check,
        command.subject,
        command.state,
        caller,
        Saying::Set,
    )?;
    let required: Vec<Stage> = in_effect(card.tags.values(), &given.tags)
        .flat_map(|(_, declared)| &declared.requires)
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
    if card.checks.iter().any(|on| on.set == set) {
        return Err(refuse(
            Code::Duplicate,
            "The check stands so already: setting it changes nothing.",
        ));
    }
    Ok(vec![Event::CheckSet(set)])
}

/// Judges whether `caller` may put the check `name` of `subject` in `state` by `saying`: the one guard of `check` and `waive`.
///
/// # Errors
///
/// Returns, in this order: `never_waivable` where one of the three checks that board knows by name would be waived or said not needed; `person_only` where an agent would set one of them, in any state; `not_yours` where any caller but the card's engineer or an owner would set `signoff`; `bad_request` where `check` would waive; and `not_yours` where `check` would set the state of a check that another actor first set.
fn may_say(
    card: &Card,
    name: &CheckName,
    subject: Subject,
    state: CheckState,
    caller: &Caller,
    saying: Saying,
) -> Result<(), Refused> {
    let named = NEVER_WAIVED.contains(&name.as_str());
    let lets_go = match state {
        CheckState::Waived | CheckState::NotNeeded => true,
        CheckState::Pending | CheckState::Passed | CheckState::Failed | CheckState::Rejected => {
            false
        }
    };
    if named && lets_go {
        return Err(refuse(
            Code::NeverWaivable,
            &format!(
                "No one waives `{name}` or says that it is not needed: continuous integration is landing's to settle, and a sign-off or an approval a person's."
            ),
        ));
    }
    if named && Who::of(caller).agent() {
        return Err(refuse(
            Code::PersonOnly,
            &format!(
                "No agent sets `{name}`, in any state: continuous integration is landing's to settle, and a sign-off or an approval a person's."
            ),
        ));
    }
    if name.as_str() == SIGNOFF && !signs_off(card, caller) {
        return Err(refuse(
            Code::NotYours,
            "Only the card's engineer, or an owner, sets `signoff`, in any state: a change's sign-off is theirs, and no other engineer's.",
        ));
    }
    if state == CheckState::Waived && saying == Saying::Set {
        return Err(refuse(
            Code::BadRequest,
            &format!(
                "`check` never sets `waived`: a check is let go by `waive`, which takes the check's subject, its name, `{name}`, and a reason. An engineer sends `waive`, or a build's turn that cites an engineer's words; any other caller asks an engineer."
            ),
        ));
    }
    let setter = card
        .checks
        .iter()
        .find(|on| on.set.check == *name && on.set.subject == Open::Known(subject))
        .map(|on| on.setter);
    if saying == Saying::Set && setter.is_some_and(|setter| setter != actor(caller)) {
        return Err(refuse(
            Code::NotYours,
            &format!(
                "Only the actor that first set `{name}` on the card sets its state, since it runs the check: another lets it go by `waive`, where it may."
            ),
        ));
    }
    Ok(())
}

/// Returns whether `caller`, whom the command table lets set a check, may set the check [`SIGNOFF`] of `card`: the card's engineer, or an owner, from a page, the command line or a connector.
fn signs_off(card: &Card, caller: &Caller) -> bool {
    match caller {
        Caller::Person {
            actor,
            role,
            surface: _,
        }
        | Caller::Connector {
            connector: _,
            actor,
            role,
        } => *role == PersonRole::Owner || card.engineer == Some(*actor),
        Caller::Laptop { actor: _, role: _ }
        | Caller::Turn(_)
        | Caller::Extension { actor: _ }
        | Caller::Automation { actor: _ }
        | Caller::Platform { actor: _ } => false,
    }
}

/// Decides a waiver: by an engineer, whose citation, where they send one, must stand on the card and is not recorded; or by a build that cites an engineer's words, which the waiver records.
pub(super) fn waive(
    card: &Card,
    command: &Waive,
    caller: &Caller,
    given: &Given,
) -> Result<Vec<Event>, Refused> {
    let who = Who::of(caller);
    let cites = if who == Who::Build {
        let cited = command
            .cites
            .and_then(|comment| card.comments.get(&comment))
            .filter(|words| words.standing == Standing::Stands)
            .map(|words| Cited {
                author: words.author,
                by: given.cited.unwrap_or(Author::Agent),
                at: words.at,
            });
        if command.cites.is_none() {
            return Err(refuse(
                Code::PersonOnly,
                "Only a person waives a check, or a build that cites an engineer's words.",
            ));
        }
        judge_waiver_citation(cited.as_ref()).map_err(waiver_refusal)?;
        command.cites
    } else {
        may(who, &[Who::Engineer], "waive a check")?;
        on_card(card, command.cites)?;
        None
    };
    let Some(on) = card
        .checks
        .iter()
        .find(|on| on.set.check == command.check && on.set.subject == Open::Known(command.subject))
    else {
        return Err(refuse(
            Code::NoCheck,
            &format!("The card has no check `{}`.", command.check),
        ));
    };
    may_say(
        card,
        &command.check,
        command.subject,
        CheckState::Waived,
        caller,
        Saying::Waive,
    )?;
    if on.set.state == Open::Known(CheckState::Waived) {
        return Err(refuse(Code::Duplicate, "The check is waived already."));
    }
    words(&command.reason, "reason")?;
    Ok(vec![Event::CheckWaived(CheckWaived {
        check: command.check.clone(),
        subject: Open::Known(command.subject),
        reason: command.reason.clone(),
        cites,
    })])
}
