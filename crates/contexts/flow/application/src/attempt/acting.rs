// SPDX-License-Identifier: Apache-2.0
//! A command that a turn sends, while its attempt is live. What the turn may send, and what its command does, is the board's to say, by the one way in that a person's command takes; whether the attempt that sends it is live is the flow's.

use std::num::NonZeroU32;

use access_application::Store as Access;
use board_application::{Addressed, Inbox, Sender, Sent, acted_on, begin, commit};
use flow_ports::TurnHosts;
use wire::access::Caller;
use wire::board::{Command, CommandKey, Committed};

use super::caller::caller;
use super::calls::TurnParts;
use super::card::Untold;
use super::check::{Hold, check};
use crate::failure::Failure;
use crate::pool::AttemptBearer;

/// A command as a turn sends it. The card that it acts on is the turn's own, or, of a create, the one that it makes, so that nothing here names another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Acting {
    /// The command.
    pub command: Command,
    /// Its key, which the turns of one kind (of session) share, since they are one actor.
    pub key: CommandKey,
    /// The revision that the turn read its card at, where it says one: at another, nothing is written.
    pub expect: Option<NonZeroU32>,
}

/// Sends `acting` for the turn of the attempt that `bearer` is of, as [`TurnCalls::act`](super::TurnCalls::act) says.
///
/// # Errors
///
/// As it fails.
pub(super) async fn act<A, B, P, T, S>(
    parts: &TurnParts<A, B, P, T, S>,
    bearer: &AttemptBearer,
    acting: &Acting,
) -> Result<Result<Committed, Untold>, Failure>
where
    A: Access<Unit = B::Unit>,
    B: Inbox,
    T: TurnHosts<Unit = B::Unit>,
{
    // What the command is judged by is read before the attempt is asked for. A stop is missed that
    // is kept from that answer until the command's own unit is: through what the board reads first,
    // that unit's waits for its locks, the card's among them, and one second run of it.
    let caller = caller(parts, bearer).await;
    let unit = begin(&parts.board).await.map_err(Failure::Board)?;
    // The unit wrote nothing, and is dropped.
    let (_, _, live) = check(&parts.hosts, unit, bearer, Hold::Shared).await?;
    if let Err(why) = live {
        return Ok(Err(Untold::NotLive(why)));
    }
    let (turn, judging) = match caller? {
        Ok(caller) => caller,
        Err(refusal) => return Ok(Err(Untold::Refused(refusal))),
    };
    let card = acted_on(turn.card, &acting.command);
    let sender = Sender {
        organisation: &parts.organisation,
        caller: &Caller::Turn(turn),
    };
    let sent = Sent {
        card: &Addressed::Id(card),
        command: &acting.command,
        key: &acting.key,
        expect: acting.expect,
    };
    let committed = commit(&parts.board, &parts.access, &judging, &sender, &sent).await;
    Ok(committed.map_err(Untold::Refused))
}
