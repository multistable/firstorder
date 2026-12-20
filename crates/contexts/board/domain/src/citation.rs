// SPDX-License-Identifier: Apache-2.0
//! A cited comment: a person's own words on the card, which let an agent make the move or the waiver that they ask for.
//!
//! A citation is judged in an order of its own, before the move: the move takes one; the comment is on the card; a person wrote it; it came after the card's brief, for a move; and its author may make the act.

use wire::access::Role as PersonRole;
use wire::board::{ActorId, Role};
use wire::{Code, Time};

use crate::given::Author;

/// A comment that a command cites, as the card and the given facts say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cited {
    /// Who wrote it.
    pub author: ActorId,
    /// What sort of actor they are, and their role where they are a person.
    pub sort: Author,
    /// When it was first written.
    pub at: Time,
}

/// Returns whether a move into `to` may cite a person's words: into waiting to start, which accepts, or into dropped, which withdraws.
#[must_use]
pub const fn citable(to: Role) -> bool {
    match to {
        Role::WaitingToStart | Role::Dropped => true,
        Role::Intake
        | Role::WaitingForYes
        | Role::Working
        | Role::NeedsPerson
        | Role::AwaitingSignoff
        | Role::Landing
        | Role::Done => false,
    }
}

/// Judges a citation of `cited` for a move into `to`, on a card whose reporter is `reporter` and whose brief, where it has one, was handed in at `brief_at`.
///
/// # Errors
///
/// Returns the first refusal that holds, in this order: `not_citable`, `not_on_card` where `cited` is absent, `not_a_person`, `before_brief`, then `not_an_engineer` for an acceptance or `not_the_reporter` for a withdrawal.
pub fn judge_citation(
    to: Role,
    cited: Option<&Cited>,
    reporter: &ActorId,
    brief_at: Option<Time>,
) -> Result<(), Code> {
    if !citable(to) {
        return Err(Code::NotCitable);
    }
    let Some(cited) = cited else {
        return Err(Code::NotOnCard);
    };
    let role = person(cited.sort)?;
    if brief_at.is_some_and(|brief| cited.at.seconds_since(brief) <= 0) {
        return Err(Code::BeforeBrief);
    }
    if to == Role::WaitingToStart {
        return engineer(role);
    }
    if cited.author == *reporter {
        Ok(())
    } else {
        Err(Code::NotTheReporter)
    }
}

/// Judges a citation of `cited` for a waiver, which may cite words from before the brief, since what it waives is the acceptance.
///
/// # Errors
///
/// Returns `not_on_card` where `cited` is absent, `not_a_person`, then `not_an_engineer`.
pub fn judge_waiver_citation(cited: Option<&Cited>) -> Result<(), Code> {
    let Some(cited) = cited else {
        return Err(Code::NotOnCard);
    };
    let role = person(cited.sort)?;
    engineer(role)
}

/// Returns whether a person of `role` may accept: an engineer or an owner.
const fn engineer(role: PersonRole) -> Result<(), Code> {
    match role {
        PersonRole::Owner | PersonRole::Engineer => Ok(()),
        PersonRole::Reporter | PersonRole::Guest => Err(Code::NotAnEngineer),
    }
}

/// Returns the role of a person who wrote words, and refuses words that no person wrote.
const fn person(sort: Author) -> Result<PersonRole, Code> {
    match sort {
        Author::Person(role) => Ok(role),
        Author::Agent | Author::Extension | Author::Platform => Err(Code::NotAPerson),
    }
}
