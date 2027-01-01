// SPDX-License-Identifier: Apache-2.0
//! What the turn host of an attempt says of it: `report`, how its turn goes, with what it is answered, and `end`, how it ended. Neither names the attempt, which is the one that the request's token is of.

use schemars::{JsonSchema, Schema};
use serde::{Deserialize, Serialize};

use crate::board::Seq;
use crate::flow::{AttemptToken, Ending, Spend, UsdMicros};
use crate::sample::Sample;
use crate::{Code, Refusal};

/// What `report` takes: how the turn goes, as its turn host says it at least once a minute.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReportCall {
    /// What the turn does now. Absent where its agent has noted nothing yet, and then what an earlier report said stands, as it does where these words hold a credential: those are kept nowhere, and the rest of the report is taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doing: Option<Doing>,
    /// What this attempt alone has spent so far, and nothing of what the turn's attempts before it had.
    pub spend: Spend,
}

/// What `report` answers: whether the attempt goes on, and while it does, a token anew once the one that was shown has little of its life left.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReportAnswer {
    /// Whether the attempt is to stop: true once the program asked it to go, or holds that its claim lapsed, or that it is gone, and from then on in every answer. The turn host then ends what runs the attempt, and says by `end` how it ended.
    pub stop: bool,
    /// The token to show from now on, which lasts as long as a claim's does. There only while the attempt goes on, so never where `stop` is true, and only where less than half of the life of the one that was shown is left. The one that was shown is taken until its own end all the same, and an attempt that is to stop says its end by it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempt_token: Option<AttemptToken>,
}

/// What `end` takes: how the attempt ended, so that nothing of it runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct EndCall {
    /// How it ended.
    pub how: ToldEnding,
    /// What this attempt alone spent, and nothing of what the turn's attempts before it had.
    pub spend: Spend,
    /// The last line (of the log) about the card that its session read, by its `seq`. Absent where it names none. One that is past the start of its turn is taken as that start, the last that the program knows the attempt was given: nothing is kept of the later line that a read of the card tells.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_through: Option<Seq>,
}

/// How a turn ended, of what the turn host of its attempt says, a closed set: that a turn is lost is the program's word alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ToldEnding {
    /// It did its work, and ended by itself.
    Completed,
    /// It stopped, as the program asked it to.
    Stopped,
    /// It could not go on with its work, as where its model refused it.
    Failed,
    /// It took every step that it may take.
    OutOfSteps,
    /// It spent all that it may spend.
    OutOfMoney,
    /// It ran past its limit.
    OverDeadline,
}

impl ToldEnding {
    /// Every ending that a turn host says.
    pub const ALL: [Self; 6] = [
        Self::Completed,
        Self::Stopped,
        Self::Failed,
        Self::OutOfSteps,
        Self::OutOfMoney,
        Self::OverDeadline,
    ];
}

impl From<ToldEnding> for Ending {
    fn from(told: ToldEnding) -> Self {
        match told {
            ToldEnding::Completed => Self::Completed,
            ToldEnding::Stopped => Self::Stopped,
            ToldEnding::Failed => Self::Failed,
            ToldEnding::OutOfSteps => Self::OutOfSteps,
            ToldEnding::OutOfMoney => Self::OutOfMoney,
            ToldEnding::OverDeadline => Self::OverDeadline,
        }
    }
}

/// What a turn does now, as its agent last noted it: a text of 1 to 200 characters, in the agent's own words, which nothing in the program reads as an instruction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String")]
#[schemars(transform = Doing::bounded)]
pub struct Doing(#[schemars(length(min = 1, max = 200))] String);

impl Doing {
    /// The most characters that it holds.
    pub const MOST: usize = 200;

    /// Gives its schema its least and its greatest length, which a schema of it as it is read takes from `String` without, since it is read through `try_from`.
    fn bounded(schema: &mut Schema) {
        schema.insert("minLength".to_owned(), 1.into());
        schema.insert("maxLength".to_owned(), Self::MOST.into());
    }

    /// Returns the text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Doing {
    type Error = Refusal;

    /// Reads the text, and refuses the empty one, and one of more than [`Doing::MOST`] characters.
    fn try_from(text: String) -> Result<Self, Refusal> {
        if text.is_empty() || text.chars().count() > Self::MOST {
            return Err(Refusal::new(
                Code::Invalid,
                &format!(
                    "What a turn does now is a text of 1 to {} characters.",
                    Self::MOST
                ),
            ));
        }
        Ok(Self(text))
    }
}

/// Returns a spend of `n` millionths of a US dollar, for the samples.
fn spent(n: u64) -> Spend {
    Spend {
        usd_micros: UsdMicros::new(n).unwrap_or_default(),
    }
}

impl Sample for ReportCall {
    /// Returns a turn's first report, whose agent has noted nothing yet, and a later one.
    fn samples() -> Vec<Self> {
        vec![
            Self {
                doing: None,
                spend: spent(0),
            },
            Self {
                doing: Some(Doing("Running the tests.".to_owned())),
                spend: spent(1_250_000),
            },
        ]
    }
}

impl Sample for ReportAnswer {
    /// Returns an answer that lets the attempt go on, one that does and gives it a token anew, and one that asks it to stop.
    fn samples() -> Vec<Self> {
        let anew = AttemptToken::try_from("another-attempt-token".to_owned()).ok();
        [(false, None), (false, anew), (true, None)]
            .map(|(stop, attempt_token)| Self {
                stop,
                attempt_token,
            })
            .to_vec()
    }
}

impl Sample for EndCall {
    /// Returns an end for each ending that a turn host says, the first of which names a line (of the log).
    fn samples() -> Vec<Self> {
        ToldEnding::ALL
            .map(|how| Self {
                how,
                spend: spent(1_250_000),
                read_through: match how {
                    ToldEnding::Completed => Seq::new(3),
                    ToldEnding::Stopped
                    | ToldEnding::Failed
                    | ToldEnding::OutOfSteps
                    | ToldEnding::OutOfMoney
                    | ToldEnding::OverDeadline => None,
                },
            })
            .to_vec()
    }
}
