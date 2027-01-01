// SPDX-License-Identifier: Apache-2.0
//! The turn of an attempt as board and access know one: a caller by the actor of its kind's agents, for its own card, with the policy in force to judge it by. A turn's read of its card and a command that it sends are each judged so, and no other way.

use access_application::Store as Access;
use board_application::{Inbox, Judging, agent, read_judging};
use wire::access::Turn;
use wire::{Code, Open, Refusal};

use super::calls::TurnParts;
use crate::failure::Failure;
use crate::pool::AttemptBearer;

/// Returns the turn of the attempt that `bearer` is of, as a caller, with the policy in force to judge it by; or the refusal, `newer_card`, of one whose kind (of session) this program does not know, so that nobody here says what it may do. It is said to be live before anything is known of that: whoever acts for it asks whether its attempt is. An organisation whose agents of that kind have no actor yet is given one, as access's law 58 says.
///
/// # Errors
///
/// [`Failure::Board`] where the actor was not read, or the policy in force; and [`Failure::NoActor`] where the program could draw no id for an actor.
pub(super) async fn caller<A, B, P, T, S>(
    parts: &TurnParts<A, B, P, T, S>,
    bearer: &AttemptBearer,
) -> Result<Result<(Turn, Judging), Box<Refusal>>, Failure>
where
    A: Access<Unit = B::Unit>,
    B: Inbox,
{
    let kind = match &bearer.kind {
        Open::Known(kind) => *kind,
        Open::Unknown(_) => {
            let message = format!(
                "The turn is of the kind `{}`, which a newer program started, and this one does not know what a turn of it may do.",
                bearer.kind
            );
            return Ok(Err(Box::new(Refusal::new(Code::NewerCard, &message))));
        }
    };
    let (board, access) = (&parts.board, &parts.access);
    let id = parts.agent.ok_or(Failure::NoActor)?;
    let actor = agent(board, access, kind, id)
        .await
        .map_err(Failure::Board)?;
    let judging = read_judging(board, access).await.map_err(Failure::Board)?;
    let turn = Turn {
        actor,
        kind,
        card: bearer.attempt.card,
        number: bearer.attempt.turn,
        live: true,
    };
    Ok(Ok((turn, judging)))
}
