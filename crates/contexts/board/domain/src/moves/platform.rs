// SPDX-License-Identifier: Apache-2.0
//! The platform's own moves: each row opens a move from one of its roles into one role, for one of its codes, its `why`. The table's codes are the whole set of values of `why`.

use wire::Code;
use wire::board::{PlatformCommand, Role, Why};

/// Whether a row of the platform's table moves a card that the program holds, or only one that a person holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// The program holds the card, or no one does: a person's hold stops the platform.
    ByTheProgram,
    /// A person holds the card, and their pull requests move it.
    ByAPerson,
}

/// A row of the platform's table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlatformRow {
    /// The roles that the card may leave.
    pub from: &'static [Role],
    /// The role that it enters.
    pub to: Role,
    /// The codes that the move may be made for.
    pub why: &'static [Why],
    /// Who must hold the card.
    pub held: Held,
}

/// Every open role: all but done and dropped.
const OPEN: &[Role] = &[
    Role::Intake,
    Role::WaitingForYes,
    Role::WaitingToStart,
    Role::Working,
    Role::NeedsPerson,
    Role::AwaitingSignoff,
    Role::Landing,
];

/// The roles that wait for a person's yes.
const AWAITING: &[Role] = &[Role::Intake, Role::WaitingForYes];

/// The platform's table.
pub const PLATFORM_MOVES: [PlatformRow; 13] = [
    program(AWAITING, Role::WaitingToStart, &[Why::Accepted]),
    program(
        AWAITING,
        Role::Dropped,
        &[Why::Declined, Why::Duplicate, Why::Withdrawn],
    ),
    program(&[Role::WaitingToStart], Role::Working, &[Why::Begun]),
    program(
        &[Role::Working, Role::Landing, Role::NeedsPerson],
        Role::AwaitingSignoff,
        &[Why::SignoffNeeded],
    ),
    program(&[Role::AwaitingSignoff], Role::Landing, &[Why::SignedOff]),
    program(
        &[Role::AwaitingSignoff],
        Role::Working,
        &[Why::ChangesAsked, Why::SignoffVoided],
    ),
    program(&[Role::Landing], Role::Working, &[Why::BuildOwed]),
    program(
        &[Role::Working, Role::Landing],
        Role::NeedsPerson,
        &[Why::HandedOn],
    ),
    program(&[Role::NeedsPerson], Role::Working, &[Why::Answered]),
    program(&[Role::Landing], Role::Done, &[Why::AllMerged]),
    program(&[Role::Done], Role::Working, &[Why::Reverted]),
    PlatformRow {
        from: &[Role::Intake, Role::WaitingForYes, Role::WaitingToStart],
        to: Role::Working,
        why: &[Why::PullOpened],
        held: Held::ByAPerson,
    },
    PlatformRow {
        from: OPEN,
        to: Role::Done,
        why: &[Why::LastMerged],
        held: Held::ByAPerson,
    },
];

/// Returns a row for a card that the program holds.
const fn program(from: &'static [Role], to: Role, why: &'static [Why]) -> PlatformRow {
    PlatformRow {
        from,
        to,
        why,
        held: Held::ByTheProgram,
    }
}

/// Returns the platform's moves that its table opens of a card in `from`, where `held` says who holds the card, in the table's order: each into its row's role, for one of its row's codes.
#[must_use]
pub fn platform_moves(from: Role, held: Held) -> Vec<PlatformCommand> {
    PLATFORM_MOVES
        .iter()
        .filter(|row| row.held == held && row.from.contains(&from))
        .flat_map(|row| {
            row.why.iter().map(|why| PlatformCommand::Move {
                to: row.to,
                why: *why,
            })
        })
        .collect()
}

/// Judges the platform's move of a card from `from` to `to` for `why`, where `held` says who holds the card.
///
/// # Errors
///
/// Returns `taken` where only a row for a card that the program holds opens the move and a person holds it, and `no_such_move` where no row opens it.
pub fn judge_platform_move(from: Role, to: Role, why: Why, held: Held) -> Result<(), Code> {
    let rows = PLATFORM_MOVES
        .iter()
        .filter(|row| row.from.contains(&from) && row.to == to && row.why.contains(&why));
    let mut found = None;
    for row in rows {
        if row.held == held {
            return Ok(());
        }
        found = Some(row.held);
    }
    match found {
        Some(Held::ByTheProgram) => Err(Code::Taken),
        Some(Held::ByAPerson) | None => Err(Code::NoSuchMove),
    }
}
