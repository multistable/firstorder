// SPDX-License-Identifier: Apache-2.0
//! Whether the reader of a card is shown what a turn that runs on it does, as its turn host reports it. It is no line (of the log) and no comment, so it stands nowhere on the card, and a context above keeps it; its reader is whoever would be shown a comment for everyone that the turn wrote then.

use access_application::{Grants, Resource, Target};
use board_domain::{Card, Keeping};
use board_ports::Failure;
use wire::access::{Caller, Kind, Permission};
use wire::board::ActorId;

use super::feed::NOTED_FOR;
use super::{Reader, Said, Words, asking};
use crate::act::permitted::as_checked;
use crate::commit::Sender;
use crate::in_force::access_failed;
use crate::judging::Judging;

/// Returns whether `sender`, who reads `card` under `judging`, is shown what a turn of `kind` that runs on it does, with `unit`, by which the grants are read of `access`. They are where the turn's words are not held; and where they are, as [`Keeping::of_a_turn`] says, where a private note of the turn's would be shown them: as the card's engineer, as a turn of the same kind, or as one who holds `private.read` on the card's board. It refuses nobody, and no line of the program's log says that they are not shown it.
///
/// # Errors
///
/// The failure of the store of the grants.
pub async fn shown_doing<Unit: Send, A: Grants<Unit>>(
    access: &A,
    unit: Unit,
    card: &Card,
    judging: &Judging,
    sender: &Sender<'_>,
    kind: Kind,
) -> Result<(Unit, Words), Failure> {
    let said = Said {
        author: author(sender.caller, kind),
        to: &NOTED_FOR,
        private: match Keeping::of_a_turn(kind, judging.may_read, card.began_under) {
            Keeping::AsSent => false,
            Keeping::Held => true,
        },
    };
    let reader = Reader {
        actor: *sender.caller.actor(),
        private: false,
    };
    // The grants are read only where the words hang on them.
    match said.read_by(card, reader) {
        Words::Shown => return Ok((unit, Words::Shown)),
        Words::Withheld => {}
    }
    let (unit, holding) = asking(judging, sender)
        .holding(access, unit)
        .await
        .map_err(access_failed)?;
    let board = Resource {
        organisation: sender.organisation.clone(),
        target: Target::Board(as_checked(&card.board, judging)),
    };
    let private = holding.holds(Permission::PrivateRead, &board);
    Ok((unit, said.read_by(card, Reader { private, ..reader })))
}

/// Returns the actor of the turns of `kind` where `caller` is one of them, since the turns of a kind are one actor. None for anyone else, who wrote no word of theirs.
const fn author(caller: &Caller, kind: Kind) -> Option<ActorId> {
    match caller {
        Caller::Turn(turn) => match (turn.kind, kind) {
            (Kind::Build, Kind::Build) | (Kind::Investigate, Kind::Investigate) => Some(turn.actor),
            (Kind::Build, Kind::Investigate) | (Kind::Investigate, Kind::Build) => None,
        },
        Caller::Person {
            actor: _,
            role: _,
            surface: _,
        }
        | Caller::Laptop { actor: _, role: _ }
        | Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        }
        | Caller::Extension { actor: _ }
        | Caller::Automation { actor: _ }
        | Caller::Platform { actor: _ } => None,
    }
}
