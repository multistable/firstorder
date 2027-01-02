// SPDX-License-Identifier: Apache-2.0
//! Why a card waits, as it is told: the station that the card is at, the code and the one sentence of its state (of a card), whom it waits on, what in the policy decides it where the policy does, and since when; and, of the same moment, its time, the card's revision, and what is told of the attempt of its turn, in `told`.

mod told;

use std::num::NonZeroU32;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::board::{PolicyNumber, Seq};
use crate::sample::Sample;
use crate::{Grows, Open, Time};

pub use told::{AttemptIs, AttemptTold, DoingTold};

/// Why a card waits, or that it waits for nothing: what holds of it, whom it waits on, and since when. It names no person, no pool and no board, so that whoever may read the card may read all of it, but for what its turn does, which is left out where the turn's words are held and its reader is not shown them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardWhy {
    /// Which part of a card's way it is in. Absent on a closed card, and where a newer program wrote the role of its column.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub station: Option<Open<Station>>,
    /// What holds of the card.
    pub code: Open<StateCode>,
    /// The same, as one sentence or two for a person, with no time in it.
    pub says: String,
    /// Whom the card waits on, by their role alone. Absent where the code is `closed`, of a card that waits on nobody.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waits_on: Option<Open<WaitsOn>>,
    /// What in the policy decides it. Absent where the policy decides nothing of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<PolicyRow>,
    /// Since when it holds.
    pub since: Since,
    /// The time of all that is told here, by the server's clock. Absent from the answer of an earlier program, which did not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub now: Option<Time>,
    /// How many lines of the log are about the card at that time. Absent from the answer of an earlier program, which did not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<NonZeroU32>,
    /// What is told of the attempt that the card's turn runs as. Absent where no turn runs, where its attempt is gone, and from the answer of an earlier program, which did not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempt: Option<AttemptTold>,
}

/// What in the policy in force decides why a card waits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PolicyRow {
    /// The id of the tag, or the name of the type of card, that decides it, as the code says which.
    pub key: String,
    /// The number of the policy that says so.
    pub number: PolicyNumber,
}

/// Since when what holds of a card does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Since {
    /// The time.
    pub at: Time,
    /// The `seq` of the line (of the log) that says it, which its reader may not be one to read. Absent where no line does, as of a time that the program alone keeps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<Seq>,
}

/// Which part of a card's way it is in, from a set that may grow: the kind of its agent while one has it, else what its column's role says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum Station {
    /// It came in, and is looked at before its yes.
    Intake,
    /// It has its yes, and waits for its work to start.
    Queue,
    /// It is being built.
    Build,
    /// It is being investigated.
    Investigate,
    /// Its work is done, and is being verified.
    Verify,
    /// Its work is landing.
    Land,
}

impl Grows for Station {}

/// Whom a card waits on, from a set that may grow: a role, and never a person's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum WaitsOn {
    /// The program itself, and no person.
    Program,
    /// An admin of the organisation.
    Admin,
    /// An engineer.
    Engineer,
    /// Whoever asked for the card.
    Reporter,
    /// Anyone on the card.
    Anyone,
}

impl Grows for WaitsOn {}

/// What holds of a card, from a set that may grow: one code for each state (of a card).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum StateCode {
    /// It owes a turn now, and nothing holds the turn back.
    Calling,
    /// Its news gathers before a turn begins for it.
    Gathering,
    /// It owes a turn, or its turn's next attempt, and its organisation has no pool.
    NowhereToRun,
    /// It owes a turn, and an attempt of an earlier one is not known to be gone.
    LastNotGone,
    /// Its turn is offered, and no pool has claimed it.
    InLine,
    /// No runner (of a pool) calls for the pool that its turn is offered to, or that claimed an attempt of the card which is not known to be gone, and which nobody has just heard of.
    Offline,
    /// Its turn is offered to a pool that has no slot of its kind.
    NoRoom,
    /// A pool claimed its turn, and what runs it is heard of.
    AtWork,
    /// An attempt of its turn was lost, and the next is not offered yet.
    AnotherCalled,
    /// Its attempt was not heard of for as long as a claim lasts, and is not known to be gone.
    GoneQuiet,
    /// Its turn, or the attempt of its turn, has to stop, and has not ended.
    Stopping,
    /// A person holds it.
    Taken,
    /// The tag `paused` holds its turns.
    Paused,
    /// Another tag of the policy holds its turns, and `paused` does not.
    HeldByTag,
    /// It owes a turn, which the pause of its organisation keeps back.
    OrganisationPaused,
    /// It was declined, and its reporter was not told yet.
    DeclineUntold,
    /// It was looked at, stands short of the gate and carries no yes, which an engineer gives it.
    AwaitsYes,
    /// It waits for a yes, and a tag of the policy says that nobody gives it one.
    NobodyAccepts,
    /// It has its yes and stands short of the gate, and nothing new was said since it was looked at: an engineer moves it on.
    HasItsYes,
    /// It is past the gate, and carries no yes.
    NoYes,
    /// It was put to a person, and its last turn gives its next no kind.
    PutToAPerson,
    /// An investigation answered what its build asked, and the answer is held for its engineer.
    AnswerHeld,
    /// An ask on it is open.
    Asked,
    /// The program handed it on, and nothing new was said since.
    HandedOn,
    /// Its last turn did its work, and nothing new was said since.
    NothingNew,
    /// It awaits a person's sign-off.
    AwaitsSignoff,
    /// Its work waits to land.
    Landing,
    /// The program fails at it, again and again.
    Late,
    /// No engine has the lease (of the engine), so that no card of any organisation moves.
    StoodStill,
    /// It owes a step that begins no turn and stops none: its turn's end, its hand-on or a move of the platform's.
    NextStepOwed,
    /// It is closed.
    Closed,
}

impl Grows for StateCode {}

impl Sample for CardWhy {
    /// Returns why a card waits that a tag of the policy holds, one that the program is late with while its turn runs, whose time no line (of the log) says, and one that is closed.
    fn samples() -> Vec<Self> {
        let at = Time::sample();
        let says = "Why this card waits, in one sentence.".to_owned();
        let held = Self {
            station: Some(Station::Build.into()),
            code: StateCode::Paused.into(),
            says,
            waits_on: Some(WaitsOn::Engineer.into()),
            policy: Some(PolicyRow {
                key: "paused".to_owned(),
                number: PolicyNumber::new(NonZeroU32::MIN),
            }),
            since: Since {
                at,
                line: Seq::new(12),
            },
            now: Some(at),
            revision: Some(NonZeroU32::MIN.saturating_add(6)),
            attempt: None,
        };
        let late = Self {
            code: StateCode::Late.into(),
            waits_on: Some(WaitsOn::Program.into()),
            policy: None,
            since: Since { at, line: None },
            attempt: Some(AttemptTold::samples().remove(0)),
            ..held.clone()
        };
        let closed = Self {
            station: None,
            code: StateCode::Closed.into(),
            waits_on: None,
            policy: None,
            ..held.clone()
        };
        vec![held, late, closed]
    }
}
