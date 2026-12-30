// SPDX-License-Identifier: Apache-2.0
//! What access's check says of a caller beside the permissions that their command asks: whether they read a card, the card that a create grows out of among them, which of a board's cards they read, whether they hold one permission on a board or at the organisation, and which boards they see. A read of a door's is judged here, and so is what a command names beside its card, each on the board that [`as_checked`] makes of the policy's, so that a board closed to a command is closed to a read.

use access_application::{
    Asker, Board as Judged, Card as Checked, Failure, Grants, Missing, Refused, Relation, Resource,
    Step, Target,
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

/// Which cards of a board a caller reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Share {
    /// Every card.
    Whole,
    /// No card but their own: those that they reported, and those that they own, each where it says so.
    Theirs {
        /// Whether they read the cards that they reported.
        reported: bool,
        /// Whether they read the cards that they own.
        owned: bool,
    },
}

impl Share {
    /// No card.
    const NONE: Self = Self::Theirs {
        reported: false,
        owned: false,
    };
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

    /// Returns which cards of the board `board` the caller reads, as [`Asking::reads`] says it of each: every one, where the check gives them `card.read` on the board; else those that they reported and those that they own, each where it gives it them on a card there of which they are that and nobody is anything else; and none, asked no more, where the board is hidden from them, or their credential holds no `card.read`, which [`Asking::within_ceiling`] tells apart. A turn, which reads its own card alone, is told that it reads none.
    ///
    /// # Errors
    ///
    /// Access's failure, as its calls say.
    pub(crate) async fn share<Unit, G: Grants<Unit>>(
        &self,
        access: &G,
        unit: Unit,
        board: &BoardId,
    ) -> Result<(Unit, Share), Failure> {
        let board = as_checked(board, self.judging);
        let whole = Target::Board(board.clone());
        let (mut unit, judged) = self
            .holds(access, unit, Permission::CardRead, whole)
            .await?;
        let Err(refused) = judged else {
            return Ok((unit, Share::Whole));
        };
        match refused.step {
            Step::Organisation | Step::Ceiling => return Ok((unit, Share::NONE)),
            Step::Personal | Step::Given => {}
        }
        let mut reads = [false; 2];
        for (reads, relation) in reads.iter_mut().zip([Relation::Reporter, Relation::Owner]) {
            let card = Target::Card(Checked {
                board: board.clone(),
                id: CardId::of_bytes([0; 16]),
                relations: vec![(*self.sender.caller.actor(), relation)],
            });
            let (asked, judged) = self.holds(access, unit, Permission::CardRead, card).await?;
            unit = asked;
            *reads = judged.is_ok();
        }
        let [reported, owned] = reads;
        Ok((unit, Share::Theirs { reported, owned }))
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
