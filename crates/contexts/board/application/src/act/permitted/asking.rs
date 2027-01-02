// SPDX-License-Identifier: Apache-2.0
//! What access's check says of a caller beside the permissions that their command asks: whether they read a card, the card that a create grows out of among them, which of a board's cards they read, whether they hold one permission, or each of several, on a board or at the organisation, whether they read a board as it is configured, which boards they see, and what they hold, to be told of it. A read of a door's is judged here, and so is what a command names beside its card, each on the board that [`as_checked`] makes of the policy's, so that a board closed to a command is closed to a read.

use access_application::{
    Asker, Board as Judged, Card as Checked, Failure, Grants, Holding, Missing, Refused, Relation,
    Resource, Step, Target,
};
use board_ports::{ListReader, Read};
use wire::access::Permission;
use wire::board::{BoardId, CardId};
use wire::policy::Board;

use super::{as_asked, as_checked};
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
        let resource = Resource {
            organisation: self.sender.organisation.clone(),
            target,
        };
        access_application::permitted(access, unit, &self.asker(), permissions, &resource).await
    }

    /// Returns what the caller holds, on the grants that `unit` reads by `access`, for whoever tells them of it: nothing is refused by it, and no line of the program's log is written.
    ///
    /// # Errors
    ///
    /// Access's failure, as its calls say.
    pub(crate) async fn holding<Unit, G: Grants<Unit>>(
        &self,
        access: &G,
        unit: Unit,
    ) -> Result<(Unit, Holding), Failure> {
        access_application::holding(access, unit, &self.asker()).await
    }

    /// Returns the caller as access is handed them.
    fn asker(&self) -> Asker<'a> {
        Asker {
            organisation: self.sender.organisation,
            caller: self.sender.caller,
            listed: &self.judging.listed,
            board: self.own.clone(),
        }
    }

    /// Asks whether the caller holds `permission` on each of `targets`, in their order, on the grants that `unit` reads by `access`, and returns what each target was given with, beside what the check said of it.
    ///
    /// # Errors
    ///
    /// Access's failure, as its calls say.
    async fn holds_on_each<Unit, G: Grants<Unit>, T>(
        &self,
        access: &G,
        mut unit: Unit,
        permission: Permission,
        targets: Vec<(T, Target)>,
    ) -> Result<(Unit, Vec<(T, Result<(), Refused>)>), Failure> {
        let mut each = Vec::with_capacity(targets.len());
        for (of, target) in targets {
            let (asked, judged) = self.holds(access, unit, permission, target).await?;
            unit = asked;
            each.push((of, judged));
        }
        Ok((unit, each))
    }

    /// Asks whether the caller reads the card that the store read as `read`: `card.read` on what [`Asking::card`] says of it.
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
        let target = self.card(read, named);
        self.holds(access, unit, Permission::CardRead, target).await
    }

    /// Returns what a read of the card that the store read as `read`, and that its caller named by the id `named`, where by an id, is asked of: the card, with who each person is to it; and of a card that holds a newer program's line, which says its board alone, what [`Asking::unfolded`] says.
    pub(crate) fn card(&self, read: &Read, named: Option<CardId>) -> Target {
        match read {
            Read::Card(card) => as_asked(card, self.judging, None),
            Read::Newer {
                board,
                kind: _,
                v: _,
            } => self.unfolded(board, named),
        }
    }

    /// Returns what a read of a card of `board` that folds into nothing is asked of, since it holds a newer program's line or one that does not read, so that nobody is anyone to it: the card, by the id `named`, by which a turn sees its own; and its board, where it was named by its key, which holds no id.
    pub(crate) fn unfolded(&self, board: &BoardId, named: Option<CardId>) -> Target {
        let board = as_checked(board, self.judging);
        match named {
            Some(id) => Target::Card(Checked {
                board,
                id,
                relations: Vec::new(),
            }),
            None => Target::Board(board),
        }
    }

    /// Returns what a read of a card that is not there is asked of, so that it is refused as one of a card that is hidden, and the refusal logged: nobody's card, by the id `named`, on `board`, were it closed.
    pub(crate) const fn nobodys(board: BoardId, named: CardId) -> Target {
        Target::Card(Checked {
            board: Judged {
                id: board,
                open: false,
            },
            id: named,
            relations: Vec::new(),
        })
    }

    /// Asks whether the caller's credential holds `card.read` at all, whatever they are granted and whatever boards the policy states, so that one whose credential reads no card is told so, and not that there is none. The check is asked of the organisation, which is hidden from no caller but a turn, and what it refuses for another reason than its ceiling is no refusal here.
    ///
    /// # Errors
    ///
    /// Access's failure, as its calls say.
    pub(crate) async fn within_ceiling<Unit, G: Grants<Unit>>(
        &self,
        access: &G,
        unit: Unit,
    ) -> Result<(Unit, Result<(), Refused>), Failure> {
        let (unit, judged) = self
            .holds(access, unit, Permission::CardRead, Target::Organisation)
            .await?;
        let held = judged.or_else(|refused| match refused.step {
            Step::Ceiling => Err(refused),
            Step::Organisation | Step::Personal | Step::Given => Ok(()),
        });
        Ok((unit, held))
    }

    /// Returns the caller as the reader of a list, with which cards of each of `boards` they read, as [`Asking::reads`] says it of each card: every one, where the check gives them `card.read` on the board; else those that they reported and those that they own, each where it gives it them on a card there of which they are that and nobody is anything else; and none, asked no more, where the board is hidden from them, or their credential holds no `card.read`, which [`Asking::within_ceiling`] tells apart. A turn, which reads its own card alone, is told that it reads none.
    ///
    /// # Errors
    ///
    /// Access's failure, as its calls say.
    pub(crate) async fn reader<Unit, G: Grants<Unit>>(
        &self,
        access: &G,
        unit: Unit,
        boards: &[&BoardId],
    ) -> Result<(Unit, ListReader), Failure> {
        let actor = *self.sender.caller.actor();
        let read = Permission::CardRead;
        let whole = boards.iter().map(|&board| {
            let target = Target::Board(as_checked(board, self.judging));
            (board, target)
        });
        let (unit, whole) = self
            .holds_on_each(access, unit, read, whole.collect())
            .await?;
        let partly = |judged: &Result<(), Refused>| match judged {
            Ok(()) => false,
            Err(refused) => match refused.step {
                Step::Organisation | Step::Ceiling => false,
                Step::Personal | Step::Given => true,
            },
        };
        let as_their = |relation: Relation| {
            let boards = whole.iter().filter(|(_, judged)| partly(judged));
            let cards = boards.map(|&(board, _)| {
                let card = Target::Card(Checked {
                    board: as_checked(board, self.judging),
                    id: CardId::of_bytes([0; 16]),
                    relations: vec![(actor, relation)],
                });
                (board, card)
            });
            cards.collect()
        };
        let (unit, reported) = self
            .holds_on_each(access, unit, read, as_their(Relation::Reporter))
            .await?;
        let (unit, owned) = self
            .holds_on_each(access, unit, read, as_their(Relation::Owner))
            .await?;
        let reader = ListReader {
            actor,
            whole: given(whole),
            reported: given(reported),
            owned: given(owned),
        };
        Ok((unit, reader))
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
            let nobodys = Self::nobodys(on.id.clone(), named);
            let (unit, _) = self
                .holds(access, unit, Permission::CardRead, nobodys)
                .await?;
            return Ok((unit, None));
        };
        let (unit, judged) = self.reads(access, unit, read, Some(named)).await?;
        Ok((unit, judged.ok().map(|()| named)))
    }

    /// Asks whether the caller reads `board` as it is configured, whether or not the policy states it: `read`, the permission that such a read asks, on the board; or, where their credential does not hold it, as an automation's does not hold `board.read`, so that it reads no card, `board.manage`, since whoever may change what a board is may read it. Where they hold neither, the refusal is of `read`.
    ///
    /// # Errors
    ///
    /// Access's failure, as its calls say.
    pub(crate) async fn reads_board<Unit, G: Grants<Unit>>(
        &self,
        access: &G,
        unit: Unit,
        read: Permission,
        board: &BoardId,
    ) -> Result<(Unit, Result<(), Refused>), Failure> {
        let target = Target::Board(as_checked(board, self.judging));
        let (unit, judged) = self.holds(access, unit, read, target.clone()).await?;
        let refused = match judged {
            Err(refused) if refused.step == Step::Ceiling => refused,
            judged => return Ok((unit, judged)),
        };
        let (unit, manages) = self
            .holds(access, unit, Permission::BoardManage, target)
            .await?;
        Ok((unit, manages.map_err(|_| refused)))
    }

    /// Returns the boards of the policy that the caller sees, in its order: each that the check, asked for `board.read` on it, does not say is hidden from them, whether or not it gives them that permission, which a guest, who sees each open board, does not hold.
    ///
    /// # Errors
    ///
    /// Access's failure, as its calls say.
    pub(crate) async fn boards<Unit, G: Grants<Unit>>(
        &self,
        access: &G,
        unit: Unit,
    ) -> Result<(Unit, Vec<&'a Board>), Failure> {
        let boards = self.judging.boards.iter().map(|board| {
            let target = Target::Board(as_checked(&board.id, self.judging));
            (board, target)
        });
        let (unit, judged) = self
            .holds_on_each(access, unit, Permission::BoardRead, boards.collect())
            .await?;
        let seen = judged.into_iter().filter_map(|(board, judged)| {
            let hidden = judged.is_err_and(|refused| refused.missing == Missing::Resource);
            (!hidden).then_some(board)
        });
        Ok((unit, seen.collect()))
    }
}

/// Returns the boards of `judged` on which the check gave what was asked.
fn given(judged: Vec<(&BoardId, Result<(), Refused>)>) -> Vec<BoardId> {
    let given = judged.into_iter().filter(|(_, judged)| judged.is_ok());
    given.map(|(board, _)| board.clone()).collect()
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
