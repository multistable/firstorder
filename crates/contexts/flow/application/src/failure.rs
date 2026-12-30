// SPDX-License-Identifier: Apache-2.0
//! Why a use case of the flow did not do what it was asked: the board's store failed, or the flow's, or the two disagree, or access's failed, or the engine has no actor to act by, or a claim no attempt token, a pool no token or an offer's work order no signature, or a card's advance, the taking of an arrival or the try of an effect panicked.

use landing_application::Failed;
use wire::Refusal;
use wire::board::CardId;

#[cfg(test)]
mod tests;

/// Why a use case of the flow did not do what it was asked: each case of a store's failure carries it as it is, but a busy head of the log, which is a case of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The board's store failed: beginning or finishing the unit, reading its time, the feed or every organisation's head, or keeping the platform's actor.
    Board(board_application::Failure),
    /// The board's store was busy as the advance of a card, or the try of an effect that a card owes, came to write its lines: another unit held the head of the organisation's log for longer than the lock is waited for. The card's own lock was given, and every other advance and try of the organisation that writes a line would wait for the same head.
    HeadBusy,
    /// The flow's store failed.
    Flow(flow_ports::Failure),
    /// Access's store failed as a pool's token, or its maker's, was looked up, or as a pool's maker was judged and its token kept.
    Access(access_application::Failure),
    /// The flow's store holds a due time for a card that the board does not hold, or an arrival names one.
    NoSuchCard(CardId),
    /// The board refused the platform's move that it offered on the card in the same unit: the offer and the board's decision disagree. Out of reach while board's offer holds, since the move is sent as offered and the card stays locked from the offer's reading to the move.
    Refused(Box<Refusal>),
    /// The engine has no actor to act by in an organisation: the program could draw no id for the organisation's platform's actor, which it needs where access keeps none yet.
    NoActor,
    /// A `claim` has no attempt token to hand, since the program could not sign one, or a pool to be made no token of its own, since it could draw no bytes at random to write one from. What the pool claimed by such a `claim` is kept, and its next call is handed it again; of such a pool nothing is kept.
    NoToken,
    /// The engine could not have the work order of an offer (of an attempt) signed. The offer stands, as the advance's unit kept it, and no claim finds it until a later advance of its card has the order signed.
    NoSignature,
    /// A card's advance panicked, or the taking of an arrival, or the try of an effect that a card owes. The engine's loop answers it, where it caught the panic; no use case does. The unit that the advance, the taking or the try held then keeps nothing, but where the panic came once the database was asked to keep it, which leaves it unknown whether the unit was kept.
    Panicked,
}

impl Failure {
    /// Returns whether the same call, made again, may succeed: a store was busy, or was lost, and says nothing of what was asked. One that is lost as its unit was finished may have kept it.
    #[must_use]
    pub const fn may_pass(&self) -> bool {
        match self {
            Self::Board(failure) => match failure {
                board_application::Failure::Busy(_) | board_application::Failure::Lost => true,
                board_application::Failure::Raced
                | board_application::Failure::Misused(_)
                | board_application::Failure::Unread(_)
                | board_application::Failure::Corrupt(_) => false,
            },
            Self::HeadBusy => true,
            Self::Flow(failure) => match failure {
                flow_ports::Failure::Busy | flow_ports::Failure::Lost => true,
                flow_ports::Failure::Superseded
                | flow_ports::Failure::Misused(_)
                | flow_ports::Failure::Corrupt(_) => false,
            },
            Self::Access(failure) => match failure {
                access_application::Failure::Busy | access_application::Failure::Lost => true,
                access_application::Failure::Misused(_)
                | access_application::Failure::Corrupt(_) => false,
            },
            Self::NoSuchCard(_)
            | Self::Refused(_)
            | Self::NoActor
            | Self::NoToken
            | Self::NoSignature
            | Self::Panicked => false,
        }
    }

    /// Returns the failure's code, a word that names its case, the store's case within it: what a line about the failure says of it. A line of the board's log that does not read has the board's `board_corrupt`.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Board(failure) => match failure {
                board_application::Failure::Busy(_) => "board_busy",
                board_application::Failure::Lost => "board_lost",
                board_application::Failure::Raced => "board_raced",
                board_application::Failure::Misused(_) => "board_misused",
                board_application::Failure::Unread(_) | board_application::Failure::Corrupt(_) => {
                    "board_corrupt"
                }
            },
            Self::HeadBusy => "board_head_busy",
            Self::Flow(failure) => match failure {
                flow_ports::Failure::Busy => "flow_busy",
                flow_ports::Failure::Lost => "flow_lost",
                flow_ports::Failure::Superseded => "flow_superseded",
                flow_ports::Failure::Misused(_) => "flow_misused",
                flow_ports::Failure::Corrupt(_) => "flow_corrupt",
            },
            Self::Access(failure) => match failure {
                access_application::Failure::Busy => "access_busy",
                access_application::Failure::Lost => "access_lost",
                access_application::Failure::Misused(_) => "access_misused",
                access_application::Failure::Corrupt(_) => "access_corrupt",
            },
            Self::NoSuchCard(_) => "no_such_card",
            Self::Refused(_) => "refused",
            Self::NoActor => "no_actor",
            Self::NoToken => "no_token",
            Self::NoSignature => "no_signature",
            Self::Panicked => "panicked",
        }
    }
}

/// Returns the code of a reading that the forge itself failed, `failed`, a word that names its case: what a line about the failed reading says of it.
#[must_use]
pub const fn read_code(failed: Failed) -> &'static str {
    match failed {
        Failed::Refused => "forge_refused",
        Failed::Limited { until: _ } => "forge_limited",
        Failed::Unreachable => "forge_unreachable",
        Failed::Unreadable => "forge_unreadable",
    }
}
