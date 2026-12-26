// SPDX-License-Identifier: Apache-2.0
//! The cut: which pieces of a project's plan may be made cards, and the decision of making one, judged again under the project's lock, with the card that it makes as a value; nothing is written here.

use std::num::NonZeroU32;

use wire::board::plan::{Id, Piece, PieceHolder, Plan};
use wire::board::{ActorId, BoardId, CardId, CardType, Holder, Role, TagName};
use wire::landing::RepositoryName;
use wire::{Code, Refusal};

use crate::plan::{PieceState, PlanGiven, passed, piece_state, state::landed};

/// What a cut is judged beside of the project that it is sent to, which its plan does not hold.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    /// The project's card, which a piece's card grows out of.
    pub card: CardId,
    /// The project's board, which a piece's card is made on.
    pub board: BoardId,
    /// Who asked for the project.
    pub reporter: ActorId,
    /// The project's owner, who owns each piece's card.
    pub owner: ActorId,
    /// The project's engineer, who holds the card of a piece that a person works.
    pub engineer: ActorId,
    /// The newest revision of its plan that was accepted; none where none was.
    pub accepted: Option<NonZeroU32>,
    /// Whether a hold of turns stands on the project, by whichever tag in effect on its card holds its turns, so that none of its pieces is cut. No line of the log says so of a project yet, so it is given.
    pub turns_held: bool,
}

/// The card that a cut makes, in the role that waits to start, accepted in the cut's own commit, `from` the project, and with none of the project's tags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CutCard {
    /// Its role: waiting to start.
    pub role: Role,
    /// Its holder: the program, or the project's engineer where a person works the piece.
    pub holder: Holder,
    /// Its board, the project's.
    pub board: BoardId,
    /// The card that it grows out of, the project's.
    pub from: CardId,
    /// Its owner, the project's.
    pub owner: ActorId,
    /// Its engineer, the project's.
    pub engineer: ActorId,
    /// Its reporter, the project's.
    pub reporter: ActorId,
    /// Its type, the piece's.
    pub r#type: CardType,
    /// Its title, the piece's.
    pub title: String,
    /// Its brief, the piece's.
    pub brief: String,
    /// The repositories that its change reaches, the piece's.
    pub repositories: Vec<RepositoryName>,
    /// Its tags, the piece's, and none of the project's.
    pub tags: Vec<TagName>,
}

/// What a cut writes in one commit: the piece's card, its acceptance, and on the project the piece that was cut, from which revision, and as which card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    /// The piece.
    pub piece: Id,
    /// The revision that it was cut from.
    pub revision: NonZeroU32,
    /// The card that it makes.
    pub card: CutCard,
}

/// Returns the ids of the pieces of `plan`, the newest accepted revision of a project's plan, that are ready, in the plan's order: each is cut once, by its own cut.
#[must_use]
pub fn ready(plan: &Plan, given: &PlanGiven) -> Vec<Id> {
    plan.piece
        .iter()
        .filter(|piece| {
            piece_state(&piece.id, plan, &given.cut, &given.milestones) == PieceState::Ready
        })
        .map(|piece| piece.id.clone())
        .collect()
}

/// Decides the cut of the piece `id` from `plan`, the revision numbered `revision` of the plan of `project`, beside what `given` says of the project.
///
/// # Errors
///
/// Returns the first refusal that holds, in this order: a revision that is not the newest accepted, `stale`; a project on which a hold of turns stands, `held`; a piece that is cut already, `piece_already_cut`, as a plan that changes one is; a piece that the revision does not hold, `no_such_move`; one that has no brief, `no_brief`; and one that needs a piece that has not landed or a milestone that has not passed, `no_such_move`.
pub fn decide_cut(
    id: &Id,
    revision: NonZeroU32,
    plan: &Plan,
    project: &Project,
    given: &PlanGiven,
) -> Result<Cut, Box<Refusal>> {
    let refused = |code: Code, message: String| Box::new(Refusal::new(code, &message));
    if project.accepted != Some(revision) {
        return Err(refused(Code::Stale, stale(id, revision, project.accepted)));
    }
    if project.turns_held {
        return Err(refused(
            Code::Held,
            format!(
                "The piece `{id}` is not cut while a hold of turns stands on its project: lift the hold first."
            ),
        ));
    }
    if let Some(cut) = given.cut.get(id) {
        return Err(refused(
            Code::PieceAlreadyCut,
            format!(
                "The piece `{id}` is cut already, as the card {}: a piece is cut once.",
                cut.card
            ),
        ));
    }
    let Some(piece) = plan.piece.iter().find(|piece| piece.id == *id) else {
        return Err(refused(
            Code::NoSuchMove,
            format!(
                "The piece `{id}` is no piece of the revision {revision}: cut one that it holds."
            ),
        ));
    };
    match piece_state(id, plan, &given.cut, &given.milestones) {
        PieceState::Ready => {}
        PieceState::Coarse => {
            return Err(refused(
                Code::NoBrief,
                format!(
                    "The piece `{id}` has no brief, so it is coarse: give it one in a revision of the plan, and accept that revision."
                ),
            ));
        }
        PieceState::Waiting => {
            return Err(refused(Code::NoSuchMove, waiting(piece, given)));
        }
        PieceState::Cut | PieceState::Landed | PieceState::Closed | PieceState::Dropped => {
            return Err(refused(
                Code::PieceAlreadyCut,
                format!("The piece `{id}` is cut already: a piece is cut once."),
            ));
        }
    }
    let holder = match piece.holder {
        PieceHolder::Program => Holder::Program,
        PieceHolder::Person => Holder::Person {
            actor: project.engineer,
        },
    };
    Ok(Cut {
        piece: id.clone(),
        revision,
        card: CutCard {
            role: Role::WaitingToStart,
            holder,
            board: project.board.clone(),
            from: project.card,
            owner: project.owner,
            engineer: project.engineer,
            reporter: project.reporter,
            r#type: piece.r#type.clone(),
            title: piece.title.clone(),
            brief: piece.brief.clone().unwrap_or_default(),
            repositories: piece.repositories.clone(),
            tags: piece.tags.clone(),
        },
    })
}

/// Returns the sentence of the `stale` of a cut of the piece `id` from `revision`, where `accepted` is the newest accepted revision of its project's plan, or none.
fn stale(id: &Id, revision: NonZeroU32, accepted: Option<NonZeroU32>) -> String {
    accepted.map_or_else(
        || format!("The piece `{id}` is cut from the revision {revision}, and its project's plan has no accepted revision: accept one first."),
        |accepted| format!("The piece `{id}` is cut from the revision {revision}, and its project's newest accepted revision is {accepted}: cut it from that revision."),
    )
}

/// Returns the sentence of the refusal of a cut of `piece` while it waits: each id that it needs of a piece that has not landed or a milestone that has not passed.
fn waiting(piece: &Piece, given: &PlanGiven) -> String {
    let missing: Vec<String> = piece
        .needs
        .iter()
        .filter(|needed| !landed(needed, &given.cut) && !passed(needed, &given.milestones))
        .map(|needed| format!("`{needed}`"))
        .collect();
    format!(
        "The piece `{}` is cut once what it needs has landed or passed, and this has not: {}.",
        piece.id,
        missing.join(", ")
    )
}
