// SPDX-License-Identifier: Apache-2.0
//! What a command was answered, as the store keeps it under the command's key, so that the command sent again under its key is answered the same and writes nothing.

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{CardId, Seq};
use crate::sample::Sample;
use crate::{Code, Refusal};

/// What a committed command wrote: the card that it acted on, the card's revision after it, and the `seq` of each line that it wrote, in their order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Committed {
    /// The card that the command acted on.
    pub card: CardId,
    /// The card's revision after the command: how many lines the card has.
    pub revision: NonZeroU32,
    /// The `seq` of each line that the command wrote, in their order.
    pub seqs: Vec<Seq>,
}

/// What a command was answered: committed, or refused by a refusal that the same command meets again, and nothing else, so that no newer program adds a case. A refusal that is worth trying again is never a receipt, so that the command sent again after it is judged anew.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(into = "Answer", try_from = "Answer")]
pub struct Receipt(Answer);

/// What a receipt holds, as it is written and read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(rename = "Receipt")]
enum Answer {
    /// The command was committed, and wrote this.
    Committed(Committed),
    /// The command was refused, and is refused again unchanged.
    Refused(Box<Refusal>),
}

impl Receipt {
    /// Returns the receipt of a committed command.
    #[must_use]
    pub const fn committed(committed: Committed) -> Self {
        Self(Answer::Committed(committed))
    }

    /// Returns the receipt of a refused command, or none where `refusal` is worth trying again.
    #[must_use]
    pub fn refused(refusal: Refusal) -> Option<Self> {
        (!refusal.retryable()).then_some(Self(Answer::Refused(Box::new(refusal))))
    }

    /// Returns what the command was answered: what it wrote, or its refusal.
    ///
    /// # Errors
    ///
    /// The refusal that the command was answered with.
    pub fn answer(self) -> Result<Committed, Box<Refusal>> {
        match self.0 {
            Answer::Committed(committed) => Ok(committed),
            Answer::Refused(refusal) => Err(refusal),
        }
    }
}

impl From<Receipt> for Answer {
    fn from(receipt: Receipt) -> Self {
        receipt.0
    }
}

impl TryFrom<Answer> for Receipt {
    type Error = &'static str;

    /// Reads a receipt, which holds no refusal that is worth trying again.
    fn try_from(answer: Answer) -> Result<Self, &'static str> {
        match answer {
            Answer::Committed(committed) => Ok(Self::committed(committed)),
            Answer::Refused(refusal) => Self::refused(*refusal)
                .ok_or("a receipt holds a refusal that is worth trying again"),
        }
    }
}

impl Sample for Committed {
    /// Returns a command that wrote two lines, at the card's revision 3.
    fn samples() -> Vec<Self> {
        vec![Self {
            card: CardId::numbered(1),
            revision: NonZeroU32::MIN.saturating_add(2),
            seqs: [7, 8].into_iter().filter_map(Seq::new).collect(),
        }]
    }
}

impl Sample for Receipt {
    /// Returns a committed command's receipt, then a refused one's.
    fn samples() -> Vec<Self> {
        let committed = Committed::samples().remove(0);
        let refused = Refusal::new(
            Code::Stale,
            "The card is at revision 3, and the command expected 2.",
        );
        vec![
            Self::committed(committed),
            Self(Answer::Refused(Box::new(refused))),
        ]
    }
}
