// SPDX-License-Identifier: Apache-2.0
//! What a caller may do to a card: the sort of caller, as the command table of `docs/spec/board.md` names it, and the guards that hold for an agent's turn. Access says who the caller is, and what they may send, which is asked first.
//!
//! The commands that a build's or an investigation's turn may send are the lists of those built-in kinds of session, held here until access reads the policy's list for each kind. The guards of a turn stay here.

use serde_json::{Map, Value};
use wire::access::{Caller, Kind, Turn};
use wire::board::{ActorId, Addressee, Via};
use wire::{Code, Open, Refusal};

use crate::card::Card;
use crate::given::counts_as_engineer;

/// A caller, by the rights that the command table of `docs/spec/board.md` gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Who {
    /// An engineer or an owner, from a page, the command line or a connector.
    Engineer,
    /// A reporter or a guest, from a page, the command line or a connector.
    Reporter,
    /// A laptop session of an engineer or an owner.
    Laptop,
    /// A laptop session of a reporter or a guest, which has a reporter's rights.
    ReportersLaptop,
    /// A build's turn.
    Build,
    /// An investigation's turn.
    Investigation,
    /// An extension.
    Extension,
    /// An automation, to which the table gives nothing.
    Automation,
    /// The platform.
    Platform,
}

impl Who {
    /// Returns the sort of `caller`.
    pub(crate) const fn of(caller: &Caller) -> Self {
        match caller {
            Caller::Person {
                actor: _,
                role,
                surface: _,
            }
            | Caller::Connector {
                connector: _,
                actor: _,
                role,
            } => {
                if counts_as_engineer(*role) {
                    Self::Engineer
                } else {
                    Self::Reporter
                }
            }
            Caller::Laptop { actor: _, role } => {
                if counts_as_engineer(*role) {
                    Self::Laptop
                } else {
                    Self::ReportersLaptop
                }
            }
            Caller::Turn(turn) => match turn.kind {
                Kind::Build => Self::Build,
                Kind::Investigate => Self::Investigation,
            },
            Caller::Extension { actor: _ } => Self::Extension,
            Caller::Automation { actor: _ } => Self::Automation,
            Caller::Platform { actor: _ } => Self::Platform,
        }
    }

    /// Returns whether the caller is an agent: a laptop session or a turn.
    pub(crate) const fn agent(self) -> bool {
        match self {
            Self::Laptop | Self::ReportersLaptop | Self::Build | Self::Investigation => true,
            Self::Engineer
            | Self::Reporter
            | Self::Extension
            | Self::Automation
            | Self::Platform => false,
        }
    }

    /// Returns whether the caller speaks for an engineer: an engineer or an owner, or their laptop.
    pub(crate) const fn engineer(self) -> bool {
        match self {
            Self::Engineer | Self::Laptop => true,
            Self::Reporter
            | Self::ReportersLaptop
            | Self::Build
            | Self::Investigation
            | Self::Extension
            | Self::Automation
            | Self::Platform => false,
        }
    }
}

/// Refuses a caller whom the command table of `docs/spec/board.md` does not give `command`: an agent where only people may, else `not_yours`.
///
/// # Errors
///
/// Returns `person_only` or `not_yours` where `who` is not among `may`.
pub(crate) fn may(who: Who, may: &[Who], command: &str) -> Result<(), Refused> {
    if may.contains(&who) {
        return Ok(());
    }
    let agents_may = may.iter().any(|sort| sort.agent());
    if who.agent() && !agents_may {
        return Err(refuse(
            Code::PersonOnly,
            &format!("Only a person may {command}, never an agent."),
        ));
    }
    Err(refuse(
        Code::NotYours,
        &format!(
            "This caller may not {command}: the command table of docs/spec/board.md gives it to others."
        ),
    ))
}

/// Who stopped a card's work, as the line that stopped it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StoppedBy {
    /// The program, by itself.
    Program,
    /// Any other actor: a person, by an act of their own or by an agent on their laptop, or whoever else could.
    Actor(ActorId),
}

impl StoppedBy {
    /// Returns who wrote a line by `actor` that came through `via`.
    pub(super) const fn of(actor: ActorId, via: &Open<Via>) -> Self {
        match via {
            Open::Known(Via::Engine) => Self::Program,
            Open::Known(
                Via::Page
                | Via::Cli
                | Via::Laptop
                | Via::Turn
                | Via::Linear
                | Via::Slack
                | Via::Extension
                | Via::Automation,
            )
            | Open::Unknown(_) => Self::Actor(actor),
        }
    }
}

/// Judges whether `caller` lets a card's work go on that `by` stopped, whatever stopped it, which `stop` names for the refusal's sentence. A person who acts by themselves does, whoever stopped it. An agent does where its own person stopped it, by an act of theirs or by an agent of theirs, and nowhere else, since an agent works and stops things, and a person says yes.
///
/// # Errors
///
/// Returns `person_only` where an agent would let go on what somebody else stopped, or the program, by a sentence that says which.
pub(super) fn lets_go_on(by: StoppedBy, caller: &Caller, stop: &str) -> Result<(), Refused> {
    let whose = match by {
        StoppedBy::Actor(by) if by == actor(caller) => return Ok(()),
        StoppedBy::Actor(_) => "somebody else's",
        StoppedBy::Program => "the program's",
    };
    if Who::of(caller).agent() {
        Err(refuse(
            Code::PersonOnly,
            &format!(
                "The {stop} is {whose}, and an agent lets a card's work go on only where its own person stopped it."
            ),
        ))
    } else {
        Ok(())
    }
}

/// Refuses an automation, whatever it sends to a card: no row of the command table of `docs/spec/board.md` is an automation's, whatever the row says of every caller, as a comment's does, or of anyone, as a create's does. Every other caller passes, and is judged by its command's row.
///
/// # Errors
///
/// Returns `not_yours` where the caller is an automation.
pub(crate) fn tabled(caller: &Caller) -> Result<(), Refused> {
    match Who::of(caller) {
        Who::Automation => Err(refuse(
            Code::NotYours,
            "An automation acts on no card: the command table of docs/spec/board.md gives it nothing.",
        )),
        Who::Engineer
        | Who::Reporter
        | Who::Laptop
        | Who::ReportersLaptop
        | Who::Build
        | Who::Investigation
        | Who::Extension
        | Who::Platform => Ok(()),
    }
}

/// Holds a turn to its own card, and on it to the time while its attempt runs and the program holds the card. Every other caller passes.
///
/// # Errors
///
/// Returns, in this order: `not_yours` where the card is not the turn's, before any other reason; then `not_live` where the turn's attempt ended, and `taken` where a person holds the card.
pub(crate) fn turn_guard(caller: &Caller, card: &Card) -> Result<(), Refused> {
    let Some(turn) = turn(caller) else {
        return Ok(());
    };
    if turn.card != card.id {
        return Err(refuse(
            Code::NotYours,
            "The card is not the one that this turn works on, and a turn acts on its own card alone.",
        ));
    }
    live(turn)?;
    if card.held_by_a_person() {
        return Err(refuse(
            Code::Taken,
            "A person took the card over, and no agent acts on it until they hand it back.",
        ));
    }
    Ok(())
}

/// Returns the turn that `caller` is, where it is one.
pub(crate) const fn turn(caller: &Caller) -> Option<&Turn> {
    match caller {
        Caller::Turn(turn) => Some(turn),
        Caller::Person {
            actor: _,
            role: _,
            surface: _,
        }
        | Caller::Laptop { actor: _, role: _ }
        | Caller::Extension { actor: _ }
        | Caller::Automation { actor: _ }
        | Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        }
        | Caller::Platform { actor: _ } => None,
    }
}

/// Refuses a turn whose attempt has ended.
///
/// # Errors
///
/// Returns `not_live` where the attempt has ended.
pub(crate) fn live(turn: &Turn) -> Result<(), Refused> {
    if turn.live {
        Ok(())
    } else {
        Err(refuse(
            Code::NotLive,
            "This turn's attempt has ended, so it no longer works on the card.",
        ))
    }
}

/// Returns the actor of `caller`.
pub(crate) fn actor(caller: &Caller) -> ActorId {
    *caller.actor()
}

/// A refusal as a rule makes it, its code, its sentence and its facts, made whole as a [`Refusal`] where `decide` answers.
#[derive(Debug)]
pub(crate) struct Refused {
    /// What kind of failure it is.
    code: Code,
    /// What went wrong, in a sentence.
    sentence: String,
    /// The facts of the failure, which the sentence does not say. Absent where there are none.
    details: Option<Map<String, Value>>,
}

impl Refused {
    /// Returns its code.
    pub(crate) const fn code(&self) -> Code {
        self.code
    }

    /// Returns its sentence.
    pub(crate) fn sentence(&self) -> &str {
        &self.sentence
    }

    /// Returns the refusal with `details`, the facts of the failure, each under its key.
    pub(super) fn with_details(self, details: Map<String, Value>) -> Self {
        Self {
            details: Some(details),
            ..self
        }
    }
}

impl From<Refused> for Refusal {
    fn from(refused: Refused) -> Self {
        let refusal = Self::new(refused.code, &refused.sentence);
        match refused.details {
            Some(details) => refusal.with_details(details),
            None => refusal,
        }
    }
}

/// Returns the refusal of `code` that `sentence` words.
pub(crate) fn refuse(code: Code, sentence: &str) -> Refused {
    Refused {
        code,
        sentence: sentence.to_owned(),
        details: None,
    }
}

/// Returns whether words for `to` are private, as `said`: absent, they are not. Words that are for everyone on the card are shown to every reader of it, so none are private too: whoever sent them so would show what they meant to hide.
///
/// # Errors
///
/// Returns `bad_request` where the words are private and for everyone.
pub(crate) fn private(said: Option<bool>, to: Addressee) -> Result<bool, Refused> {
    let private = said.unwrap_or(false);
    if private && to == Addressee::Everyone {
        return Err(refuse(
            Code::BadRequest,
            "The words are private and for everyone on the card, who would all be shown them: name whom they are for, or send them open.",
        ));
    }
    Ok(private)
}

/// Refuses empty words.
///
/// # Errors
///
/// Returns `empty_words` where `words` holds nothing but white space.
pub(crate) fn words(words: &str, what: &str) -> Result<(), Refused> {
    if words.trim().is_empty() {
        Err(refuse(
            Code::EmptyWords,
            &format!("The {what} is empty: give it words."),
        ))
    } else {
        Ok(())
    }
}
