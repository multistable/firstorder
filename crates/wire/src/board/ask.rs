// SPDX-License-Identifier: Apache-2.0
//! Asks: a question put to a person, and the events and commands that put, show, answer and withdraw one.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{Addressee, AskId, CommentId, HeldFor, OptionKey, Via};
use crate::sample::Sample;
use crate::{Grows, Open};

/// What sort of question an ask is, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum AskKind {
    /// A plain question, which words answer.
    Question,
    /// Whether to accept a card's brief.
    Acceptance,
    /// Whether to sign a card's work off.
    Signoff,
    /// Whether what a person tried out does what they asked.
    Trial,
    /// Whether to pass on an agent's words, a comment that is held for the card's engineer: its question is that comment's words, and its id the comment's id. The board alone puts one, with the comment, and no answer settles it: the first comment that passes the words on does, and so does its withdrawal, with the reason that they are not passed on.
    Held,
}

impl Grows for AskKind {}

/// What an agent needs of a person, which makes it ask, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Need {
    /// Business, scope or behaviour that only a person may decide.
    ProductDecision,
    /// A fact that only a person knows or can reach.
    MissingContext,
    /// The agent cannot act or check: it lacks a place, an account or a right.
    MissingAccess,
    /// The program's own tools got in the agent's way.
    Friction,
    /// A rule asks for a person: a sign-off, an approval or a decision that someone must own.
    Governance,
    /// The agent could have found the answer itself, and chose to confirm it.
    Findable,
}

impl Grows for Need {}

/// One answer that an ask offers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AskOption {
    /// The option's key, which an answer names.
    pub key: OptionKey,
    /// What the option says.
    pub text: String,
}

/// The option that an ask takes when no one answers it in time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AskDefault {
    /// The option taken.
    pub option: OptionKey,
    /// How long after the ask was shown it is taken, in whole seconds: the unit is in the name, so that no caller sends minutes.
    pub after_seconds: Seconds,
}

/// A wait, in whole seconds, from 1.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct Seconds(NonZeroU32);

impl Seconds {
    /// Returns the wait of `seconds`.
    #[must_use]
    pub const fn new(seconds: NonZeroU32) -> Self {
        Self(seconds)
    }

    /// Returns how many seconds the wait is.
    #[must_use]
    pub const fn get(self) -> NonZeroU32 {
        self.0
    }
}

/// The payload of `ask.put`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AskPut {
    /// The ask's id.
    pub ask: AskId,
    /// What sort of question it is.
    pub kind: Open<AskKind>,
    /// Whom it is for.
    pub to: Open<Addressee>,
    /// Whether it is private: it is shown as it was put to whom it is for, to whoever asked it and to whoever holds `private.read` on the card's board, and to nobody else.
    pub private: bool,
    /// Whom its words were meant for, where they are held: the words of an agent that may have read private data, kept private for the card's engineer. Absent where they are not held.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_for: Option<HeldFor>,
    /// The question, in words.
    pub question: String,
    /// The answers that it offers. Empty where words answer it.
    pub options: Vec<AskOption>,
    /// The option that the asker recommends. Absent where it recommends none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommend: Option<OptionKey>,
    /// The option that it takes when no one answers in time. Absent where it waits for an answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<AskDefault>,
    /// Whether what its answer decides can be undone.
    pub reversible: bool,
    /// Whether the card waits on it.
    pub blocking: bool,
    /// What the agent needs, which made it ask.
    pub need: Open<Need>,
}

/// The payload of `ask.shown`: the ask reached its addressee.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AskShown {
    /// The ask.
    pub ask: AskId,
    /// Through which door it reached them.
    pub r#where: Open<Via>,
}

/// The payload of `ask.answered`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AskAnswered {
    /// The ask.
    pub ask: AskId,
    /// The option chosen. Absent where words alone answered it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option: Option<OptionKey>,
    /// The words of the answer. Absent where an option alone answered it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
}

/// The payload of `ask.withdrawn`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AskWithdrawn {
    /// The ask.
    pub ask: AskId,
    /// Why it was withdrawn, in words.
    pub reason: String,
}

/// What `ask` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Ask {
    /// The new ask's id, which the caller makes.
    pub ask: AskId,
    /// What sort of question it is.
    pub kind: AskKind,
    /// Whom it is for.
    pub to: Addressee,
    /// Whether it is private: it is shown as it was put to whom it is for, to whoever asked it and to whoever holds `private.read` on the card's board, and to nobody else. Absent where it is not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private: Option<bool>,
    /// The question, in words.
    pub question: String,
    /// The answers that it offers. Empty where words answer it.
    pub options: Vec<AskOption>,
    /// The option that the asker recommends. Absent where it recommends none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommend: Option<OptionKey>,
    /// The option that it takes when no one answers in time. Absent where it waits for an answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<AskDefault>,
    /// Whether what its answer decides can be undone. Absent where the policy says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reversible: Option<bool>,
    /// Whether the card waits on it. Absent where the policy says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocking: Option<bool>,
    /// What the agent needs, which makes it ask.
    pub need: Need,
}

/// What `answer` takes: an option, words, or both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Answer {
    /// The ask.
    pub ask: AskId,
    /// The option chosen. Absent where words alone answer it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option: Option<OptionKey>,
    /// The words of the answer. Absent where an option alone answers it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
}

/// What `withdraw-ask` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct WithdrawAsk {
    /// The ask.
    pub ask: AskId,
    /// Why it is withdrawn, in words.
    pub reason: String,
}

/// What `confirm-shown` takes: an ask reached its addressee.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ConfirmShown {
    /// The ask.
    pub ask: AskId,
    /// Through which door it reached them.
    pub r#where: Via,
}

/// Returns the options of an ask whether to keep a column, for the samples.
fn options() -> Vec<AskOption> {
    vec![
        AskOption {
            key: OptionKey::named("keep"),
            text: "Keep the column".to_owned(),
        },
        AskOption {
            key: OptionKey::named("drop"),
            text: "Drop the column".to_owned(),
        },
    ]
}

impl Sample for AskPut {
    /// Returns a question that recommends an option and takes it by default, a sign-off that does neither, and a comment's held words.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                ask: AskId::numbered(51),
                kind: AskKind::Question.into(),
                to: Addressee::Reporter.into(),
                private: false,
                held_for: None,
                question: "Does the export keep the policy column?".to_owned(),
                options: options(),
                recommend: Some(OptionKey::named("keep")),
                default: Some(AskDefault {
                    option: OptionKey::named("keep"),
                    after_seconds: Seconds(NonZeroU32::MIN.saturating_add(4 * 60 * 60 - 1)),
                }),
                reversible: true,
                blocking: false,
                need: Need::ProductDecision.into(),
            },
            Self {
                ask: AskId::numbered(52),
                kind: AskKind::Signoff.into(),
                to: Addressee::Engineer.into(),
                private: false,
                held_for: None,
                question: "Is the export's work done?".to_owned(),
                options: Vec::new(),
                recommend: None,
                default: None,
                reversible: false,
                blocking: true,
                need: Need::Governance.into(),
            },
            Self {
                ask: AskId::from_uuid(CommentId::numbered(25).as_uuid()),
                kind: AskKind::Held.into(),
                to: Addressee::Engineer.into(),
                private: true,
                held_for: HeldFor::samples().into_iter().next(),
                question: "The export is empty where a customer has no policy.".to_owned(),
                options: Vec::new(),
                recommend: None,
                default: None,
                reversible: false,
                blocking: false,
                need: Need::Governance.into(),
            },
        ]
    }
}

impl Sample for AskShown {
    fn samples() -> Vec<Self> {
        vec![Self {
            ask: AskId::numbered(51),
            r#where: Via::Slack.into(),
        }]
    }
}

impl Sample for AskAnswered {
    /// Returns an answer by an option and words, by an option alone, and by words alone.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                ask: AskId::numbered(51),
                option: Some(OptionKey::named("drop")),
                words: Some("No reader needs it.".to_owned()),
            },
            Self {
                ask: AskId::numbered(51),
                option: Some(OptionKey::named("keep")),
                words: None,
            },
            Self {
                ask: AskId::numbered(52),
                option: None,
                words: Some("Yes, it is done.".to_owned()),
            },
        ]
    }
}

impl Sample for AskWithdrawn {
    fn samples() -> Vec<Self> {
        vec![Self {
            ask: AskId::numbered(51),
            reason: "The schema answers it.".to_owned(),
        }]
    }
}

impl Sample for Ask {
    /// Returns a private question, and a sign-off that says only what it must.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                ask: AskId::numbered(51),
                kind: AskKind::Question,
                to: Addressee::Reporter,
                private: Some(true),
                question: "Does the export keep the policy column?".to_owned(),
                options: options(),
                recommend: None,
                default: None,
                reversible: Some(true),
                blocking: None,
                need: Need::MissingContext,
            },
            Self {
                ask: AskId::numbered(52),
                kind: AskKind::Signoff,
                to: Addressee::Engineer,
                private: None,
                question: "Is the export's work done?".to_owned(),
                options: Vec::new(),
                recommend: None,
                default: None,
                reversible: None,
                blocking: None,
                need: Need::Governance,
            },
        ]
    }
}

impl Sample for Answer {
    /// Returns an answer in words, and one by an option.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                ask: AskId::numbered(51),
                option: None,
                words: Some("Keep it.".to_owned()),
            },
            Self {
                ask: AskId::numbered(51),
                option: Some(OptionKey::named("keep")),
                words: None,
            },
        ]
    }
}

impl Sample for WithdrawAsk {
    fn samples() -> Vec<Self> {
        vec![Self {
            ask: AskId::numbered(51),
            reason: "The schema answers it.".to_owned(),
        }]
    }
}

impl Sample for ConfirmShown {
    fn samples() -> Vec<Self> {
        vec![Self {
            ask: AskId::numbered(51),
            r#where: Via::Page,
        }]
    }
}
