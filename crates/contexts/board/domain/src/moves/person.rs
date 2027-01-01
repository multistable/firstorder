// SPDX-License-Identifier: Apache-2.0
//! A person's moves: an engineer moves a card anywhere but past a yes that it lacks, which is judged of every move apart, and anyone else only withdraws one that they reported or own. A move that means an act is judged as that act: into waiting to start accepts, into dropped declines and into done closes, so that a drag and a press are judged alike; but the move into dropped by the card's reporter or its owner withdraws it, and is no decline.

use wire::Code;
use wire::access::Role as PersonRole;
use wire::board::{ActorId, Role};

use crate::given::counts_as_engineer;
use crate::withdrawers::Withdrawers;

/// Judges a person's move of a card from `from` to `to`, where `role` is what the person may do, `mover` is who they are and `withdrawers` are who may withdraw the card.
///
/// # Errors
///
/// Returns `no_such_move` for a move into the role that the card is in, and `not_yours` where a reporter or a guest moves a card anywhere but into dropped, or moves at all a card that they neither reported nor own.
pub fn judge_person_move(
    from: Role,
    to: Role,
    role: PersonRole,
    mover: &ActorId,
    withdrawers: &Withdrawers,
) -> Result<(), Code> {
    if from == to {
        return Err(Code::NoSuchMove);
    }
    if counts_as_engineer(role) || (to == Role::Dropped && withdrawers.include(mover)) {
        Ok(())
    } else {
        Err(Code::NotYours)
    }
}
