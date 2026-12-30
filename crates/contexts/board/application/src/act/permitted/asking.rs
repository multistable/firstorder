// SPDX-License-Identifier: Apache-2.0
//! What access's check says of a caller beside the permissions that their command asks: whether they read a card, the card that a create grows out of among them, whether they hold one permission, or each of several, on a board or at the organisation, and which boards they see. A read of a door's is judged here, and so is what a command names beside its card, each on the board that [`as_checked`] makes of the policy's, so that a board closed to a command is closed to a read.

use access_application::{
    Asker, Board as Judged, Card as Checked, Failure, Grants, Missing, Refused, Resource, Step,
    Target,
};
use board_ports::Read;
use wire::access::Permission;
use wire::board::{BoardId, CardId};
use wire::policy::Board;

use super::{as_checked, persons};
use crate::commit::Sender;
use crate::judging::Judging;

/// Whoever the check is asked of, and the policy that says which boards are open.
#[derive(Clone, Debug)]
pub(crate) struct Asking<'a> {
    /// The policy in force.
    pub(crate) judging: &'a Judging,
    /// The caller, with the organisation that their credential names.
    pub(crate) sender: Sender<'a>,
    /// The board of a turn's own card, where it was read. None for any other caller; and for a turn of which it was not read, who is then given nothing on any board, and its own card alone.
    pub(crate) own: Option<BoardId>,
}

impl<'a> Asking<'a> {
    /// Asks whether the caller holds `permission` on `target`, on the grants that `unit` reads by `access`.
    ///
    /// # Errors
    ///
    /// Access's failure, as its calls say.
    pub(crate) async fn holds<Unit, G: Grants<Unit>>(
        &self,
        access: &G,
        unit: Unit,
        permission: Permission,
        target: Target,
    ) -> Result<(Unit, Result<(), Refused>), Failure> {
        self.holds_each(access, unit, &[permission], target).await
    }

    /// Asks whether the caller holds each of `permissions`, one at the least, on `target`, on the grants that `unit` reads by `access`: a refusal is of the first in their order that the caller lacks.
    ///
    /// # Errors
    ///
    /// Access's failure, as its calls say.
    pub(crate) async fn holds_each<Unit, G: Grants<Unit>>(
        &self,
        access: &G,
        unit: Unit,
        permissions: &[Permission],
        target: Target,
    ) -> Result<(Unit, Result<(), Refused>), Failure> {
        let asker = Asker {
            organisation: self.sender.organisation,
            caller: self.sender.caller,
            listed: &self.judging.listed,
            cites: None,
            board: self.own.clone(),
        };
        let resource = Resource {
            organisation: self.sender.organisation.clone(),
            target,
        };
        access_application::permitted(access, unit, &asker, permissions, &resource).await
    }

    /// Asks whether the caller reads the card that the store read as `read`: `card.read` on the card, with who each person is to it. A card that holds a newer program's line says its board alone, so nobody is anyone to it: it is asked of by the id `named`, by which a turn sees its own card, and where it was named by its key, which holds no id, on its board.
    ///
    /// # Errors
    ///
    /// Access's failure, as its calls say.
    pub(crate) async fn reads<Unit, G: Grants<Unit>>(
        &self,
        access: &G,
        unit: Unit,
        read: &Read,
        named: Option<CardId>,
    ) -> Result<(Unit, Result<(), Refused>), Failure> {
        let (board, id, relations) = match read {
            Read::Card(card) => (&card.board, Some(card.id), persons(card)),
            Read::Newer {
                board,
                kind: _,
                v: _,
            } => (board, named, Vec::new()),
        };
        let board = as_checked(board, self.judging);
        let target = match id {
            Some(id) => Target::Card(Checked {
                board,
                id,
                relations,
            }),
            None => Target::Board(board),
        };
        self.holds(access, unit, Permission::CardRead, target).await
    }

    /// Returns `named`, the card that a create on the board `on` says it grows out of, where the store holds it, as `read`, and the caller reads it; and none else. The check is asked whether or not the store holds the card, and of one that it does not hold as of nobody's card on `on`, were it closed, so that a member and a guest are refused, and the refusal logged, of a card that is not there as of one that is hidden from them.
    ///
    /// # Errors
    ///
    /// Access's failure, as its calls say.
    pub(crate) async fn source<Unit, G: Grants<Unit>>(
        &self,
        access: &G,
        unit: Unit,
        named: CardId,
        read: Option<&Read>,
        on: &Judged,
    ) -> Result<(Unit, Option<CardId>), Failure> {
        let Some(read) = read else {
            let nobodys = Target::Card(Checked {
                board: Judged {
                    id: on.id.clone(),
                    open: false,
                },
                id: named,
                relations: Vec::new(),
            });
            let (unit, _) = self
                .holds(access, unit, Permission::CardRead, nobodys)
                .await?;
            return Ok((unit, None));
        };
        let (unit, judged) = self.reads(access, unit, read, Some(named)).await?;
        Ok((unit, judged.ok().map(|()| named)))
    }

    /// Returns the boards of the policy that the caller sees, in its order: each that the check, asked for `board.read` on it, does not say is hidden from them, whether or not it gives them that permission, which a guest, who sees each open board, does not hold.
    ///
    /// # Errors
    ///
    /// Access's failure, as its calls say.
    pub(crate) async fn boards<Unit, G: Grants<Unit>>(
        &self,
        access: &G,
        mut unit: Unit,
    ) -> Result<(Unit, Vec<&'a Board>), Failure> {
        let mut seen = Vec::new();
        for board in &self.judging.boards {
            let target = Target::Board(as_checked(&board.id, self.judging));
            let (asked, judged) = self
                .holds(access, unit, Permission::BoardRead, target)
                .await?;
            unit = asked;
            if !judged.is_err_and(|refused| refused.missing == Missing::Resource) {
                seen.push(board);
            }
        }
        Ok((unit, seen))
    }
}

/// Returns whether whoever sent a command to a card that holds a newer program's line is told of that line, by what [`Asking::reads`] said of them, `judged`: where they read the card, or where they are a turn and what stops them is that its attempt has ended. A caller whose credential reads no card, as an automation's does not, is told of no such line.
pub(crate) fn told_newer(judged: &Result<(), Refused>) -> bool {
    match judged {
        Ok(()) => true,
        Err(refused) => match refused.step {
            Step::Organisation | Step::Given => false,
            Step::Ceiling => refused.missing == Missing::NotLive,
            Step::Personal => true,
        },
    }
}
