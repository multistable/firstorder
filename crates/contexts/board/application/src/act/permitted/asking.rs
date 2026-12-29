// SPDX-License-Identifier: Apache-2.0
//! What access's check says of a caller beside the permissions that their command asks: whether they read a card, and whether they hold one permission on a board or at the organisation. A read of a door's is judged here, on the board that [`as_checked`] makes of the policy's, so that a board closed to a command is closed to a read.

use access_application::{
    Asker, Card as Checked, Failure, Grants, Refused, Resource, Step, Target,
};
use board_ports::Read;
use wire::access::Permission;
use wire::board::CardId;

use super::{as_checked, persons};
use crate::commit::Sender;
use crate::judging::Judging;

/// Whoever the check is asked of, and the policy that says which boards are open. Of a turn, the board of its own card is not read, so that it is given nothing on any board, and its own card alone.
#[derive(Clone, Debug)]
pub(crate) struct Asking<'a> {
    /// The policy in force.
    pub(crate) judging: &'a Judging,
    /// The caller, with the organisation that their credential names.
    pub(crate) sender: Sender<'a>,
}

impl Asking<'_> {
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
        let asker = Asker {
            organisation: self.sender.organisation,
            caller: self.sender.caller,
            listed: &self.judging.listed,
            cites: None,
            board: None,
        };
        let resource = Resource {
            organisation: self.sender.organisation.clone(),
            target,
        };
        access_application::permitted(access, unit, &asker, &[permission], &resource).await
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
}

/// Returns whether whoever sent a command to a card that holds a newer program's line is told of that line, by what [`Asking::reads`] said of them, `judged`: where they read the card, or where it is their credential alone that stops them, as a turn's does once its attempt has ended.
pub(crate) fn told_newer(judged: &Result<(), Refused>) -> bool {
    match judged {
        Ok(()) => true,
        Err(refused) => match refused.step {
            Step::Organisation | Step::Given => false,
            Step::Ceiling | Step::Personal => true,
        },
    }
}
