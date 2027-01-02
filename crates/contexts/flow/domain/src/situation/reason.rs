// SPDX-License-Identifier: Apache-2.0
//! The reason of a step: what made the row of the flow's page's table of steps that gives it hold.

/// What made the row that gives a card's step hold. Where the row holds in several ways, it is the first of them that holds, in the order in which the row's own function weighs them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The turn that runs reached its limit (of a turn).
    LimitReached,
    /// The card is closed: its turn that runs tells no decline, or, where none runs, it owes none to tell.
    Closed,
    /// A person holds the card.
    HeldByAPerson,
    /// Nobody whom the program knows holds the card: no one does, or a holder that a newer program wrote.
    HeldByNobody,
    /// A hold of turns stands on the card, by the tags that its situation names.
    TurnsHeld,
    /// The card's organisation is paused, by the line (of the log) that its situation names, while a turn of the card is going.
    OrganisationPaused,
    /// A pool claimed the turn that is going, and the board offers the card's move for that claim.
    TurnClaimed,
    /// A turn is going.
    TurnGoing,
    /// A turn is stopping.
    TurnStopping,
    /// The answering turn of the card's consult ended, by no stop, and the consult stands still.
    NoAnswer,
    /// The last turn ended in a way that owes a hand-on, and the card was not handed on since.
    HandOnOwed,
    /// A line (of the log) calls for a move of the platform's, and the board offers it.
    MoveOwed,
    /// The card owes a turn now, for the occasion that its step says.
    TurnOwed,
    /// The card's news gathers.
    NewsGathers,
    /// The card waits to start, is in working or lands, and is gated or untyped, and it carries no yes.
    NoYes,
    /// The card needs a person, and its last turn gives its next no kind: none ran of a kind that the program knows, or a build ran, which working would not give now.
    NeedsAPerson,
    /// The card awaits a person's sign-off.
    AwaitsSignoff,
    /// The card is open in a role that gives no turn: one that closes a card, or one that a newer program wrote.
    RoleGivesNoTurn,
    /// The card owes a build for the answer to its consult, whose ask is open, and nothing else owes it a turn.
    AnswerHeld,
    /// Nothing owes the card a turn: its session has read every line (of the log) that wakes it.
    NothingNew,
}
