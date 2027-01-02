// SPDX-License-Identifier: Apache-2.0
//! A consult: a question that a build's turn puts to an investigation of its own card, the event and the command that ask it, the event and the command of the hand-over that answers it, the event by which it goes unanswered, and what a card's view shows of it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{ActorId, CommentId, ConsultId};
use crate::sample::Sample;
use crate::{Grows, Open, Time};

/// What `consult` takes: the consult's id, which the caller makes, and the question.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Consult {
    /// The consult's id, which the caller makes.
    pub consult: ConsultId,
    /// What the turn asks, in words. It is refused empty.
    pub question: String,
}

/// The payload of `consult.asked`: a build's turn put a question to an investigation of its own card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ConsultAsked {
    /// The consult's id.
    pub consult: ConsultId,
    /// What the turn asks, in its own words.
    pub question: String,
}

/// What `handover` takes: the answer, and the id of the comment that holds it. It names no consult, since it answers the one that stands on the card.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Handover {
    /// The new comment's id, which the caller makes.
    pub comment: CommentId,
    /// The answer, which is the comment's words. It is refused empty.
    pub text: String,
}

/// The payload of `handover.given`: an investigation's turn answered the consult that stood on its own card, by a comment. It holds none of the answer's words: the comment's own line, of the same unit, does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HandoverGiven {
    /// The consult that it answers.
    pub consult: ConsultId,
    /// The comment that holds the answer.
    pub comment: CommentId,
}

/// The payload of `consult.unanswered`: the program says that no investigation answers a consult.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ConsultUnanswered {
    /// The consult.
    pub consult: ConsultId,
    /// Why nothing answers it.
    pub why: Open<UnansweredWhy>,
}

/// Why no investigation answers a consult, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum UnansweredWhy {
    /// The investigation that was begun for it ended, and settled it by nothing that it wrote.
    TurnEnded,
    /// The pool that the card's turns go to has no slot for an investigation, so none was begun.
    NoSlot,
}

impl Grows for UnansweredWhy {}

/// A consult on a card: what was asked, who asked it and when, and, once it stands no more, how it was settled and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ConsultView {
    /// Its id.
    pub consult: ConsultId,
    /// Who asked it: the actor of the organisation's builds. So its question is an agent's words, and never the program's.
    pub asker: ActorId,
    /// When it was asked.
    pub at: Time,
    /// Its question, in the words of the build that asked it.
    pub question: String,
    /// Whether its question holds hidden text. Absent where it holds none.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub question_hides: bool,
    /// How it was settled. Absent while it stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settled: Option<Open<ConsultSettling>>,
    /// When it was settled. Absent while it stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settled_at: Option<Time>,
    /// Why nothing answers it. Absent where it did not go unanswered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<Open<UnansweredWhy>>,
    /// The comment that answers it, which shows its words to whoever may read them. Absent where nothing answered it, and from the answer of an earlier program, which did not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<CommentId>,
}

/// How a consult was settled, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum ConsultSettling {
    /// It went unanswered, as the program says, and why.
    Unanswered,
    /// Its card was closed while it stood. Nothing asks it again, though the card is opened again.
    CardClosed,
    /// An investigation's turn answered it, by the comment that `comment` names. It stays answered, though that comment is withdrawn.
    Answered,
}

impl Grows for ConsultSettling {}

/// The question that the samples ask.
const ASKED: &str = "Does any export of this year hold a policy with no end date?";

impl Sample for Consult {
    fn samples() -> Vec<Self> {
        vec![Self {
            consult: ConsultId::numbered(70),
            question: ASKED.to_owned(),
        }]
    }
}

impl Sample for ConsultAsked {
    /// Returns what is written of each sample of what `consult` takes.
    fn samples() -> Vec<Self> {
        Consult::samples()
            .into_iter()
            .map(|Consult { consult, question }| Self { consult, question })
            .collect()
    }
}

impl Sample for Handover {
    fn samples() -> Vec<Self> {
        vec![Self {
            comment: CommentId::numbered(28),
            text: "Two exports do, both of March.".to_owned(),
        }]
    }
}

impl Sample for HandoverGiven {
    /// Returns what is written of each sample of what `handover` takes, beside its comment.
    fn samples() -> Vec<Self> {
        Handover::samples()
            .into_iter()
            .map(|Handover { comment, text: _ }| Self {
                consult: ConsultId::numbered(70),
                comment,
            })
            .collect()
    }
}

impl Sample for ConsultUnanswered {
    /// Returns one whose investigation ended, and one for which none was begun.
    fn samples() -> Vec<Self> {
        [UnansweredWhy::TurnEnded, UnansweredWhy::NoSlot]
            .map(|why| Self {
                consult: ConsultId::numbered(70),
                why: why.into(),
            })
            .to_vec()
    }
}

impl Sample for ConsultView {
    /// Returns a consult that went unanswered, whose question holds hidden text; one whose card was closed while it stood; one that stands; and one that a comment answers.
    fn samples() -> Vec<Self> {
        let stands = Self {
            consult: ConsultId::numbered(72),
            asker: ActorId::numbered(7),
            at: Time::sample(),
            question: ASKED.to_owned(),
            question_hides: false,
            settled: None,
            settled_at: None,
            why: None,
            comment: None,
        };
        let unanswered = Self {
            consult: ConsultId::numbered(70),
            question: format!("{ASKED}\u{e0041}"),
            question_hides: true,
            settled: Some(ConsultSettling::Unanswered.into()),
            settled_at: Some(Time::sample()),
            why: Some(UnansweredWhy::TurnEnded.into()),
            ..stands.clone()
        };
        let closed = Self {
            consult: ConsultId::numbered(71),
            settled: Some(ConsultSettling::CardClosed.into()),
            settled_at: Some(Time::sample()),
            ..stands.clone()
        };
        let answered = Self {
            consult: ConsultId::numbered(73),
            settled: Some(ConsultSettling::Answered.into()),
            settled_at: Some(Time::sample()),
            comment: Some(CommentId::numbered(32)),
            ..stands.clone()
        };
        vec![unanswered, closed, stands, answered]
    }
}
