// SPDX-License-Identifier: Apache-2.0
//! A person's moves: an engineer moves a card anywhere, and a reporter only withdraws their own. A move that means an act is judged as that act: into waiting to start accepts, into dropped declines and into done closes, so that a drag and a press are judged alike.

use wire::Code;
use wire::access::Role as PersonRole;
use wire::board::{ActorId, Role};

/// Judges a person's move of a card from `from` to `to`, where `role` is what the person may do, `mover` is who they are and `reporter` is who asked for the card.
///
/// # Errors
///
/// Returns `no_such_move` for a move into the role that the card is in, and `not_yours` where a reporter or a guest moves a card anywhere but into dropped, or moves another's card at all.
pub fn judge_person_move(
    from: Role,
    to: Role,
    role: PersonRole,
    mover: &ActorId,
    reporter: &ActorId,
) -> Result<(), Code> {
    if from == to {
        return Err(Code::NoSuchMove);
    }
    match role {
        PersonRole::Owner | PersonRole::Engineer => Ok(()),
        PersonRole::Reporter | PersonRole::Guest => {
            if to == Role::Dropped && mover == reporter {
                Ok(())
            } else {
                Err(Code::NotYours)
            }
        }
    }
}
