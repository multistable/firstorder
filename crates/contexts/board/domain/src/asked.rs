// SPDX-License-Identifier: Apache-2.0
//! What a command asks: the permissions that its caller needs, read from the command, its arguments, what the card holds and the policy's declared tags.
//!
//! Most commands ask the one permission of their endpoint. One whose arguments mean another act asks that act's instead: a move by anyone but a turn that accepts, declines, closes or withdraws the card, an answer that settles an acceptance, a sign-off or a trial, and the check `signoff`. Whether the caller holds what the command asks is access's to say, and is asked before the command is decided: [`decide`](crate::decide) then judges it by the caller's sort too. The board keeps rules of its own beside the check, among them: to whom an ask was put and who asked it, whose comment it is, that no person writes a note, which checks no agent sets and who first set one, and which moves the agent's table opens.

use std::collections::{BTreeMap, BTreeSet};

use wire::Open;
use wire::access::{Caller, Permission};
use wire::board::{Answer, AskKind, Command, Create, Move, Role, SIGNOFF, TagId};
use wire::endpoints::{CARD, declared};
use wire::policy::PAUSED;

use crate::card::Card;
use crate::decide::{Who, actor, judged_as, names, turn};
use crate::given::Declared;
use crate::moves::awaits_yes;

/// What a command asks of whoever sends it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// Every one of these permissions. There is always a first, so that no command is let through because nothing was asked of it.
    Permissions {
        /// The permission of the act that the command means.
        first: Permission,
        /// Those that it asks beside the first: none, but of a create that takes the card or names tags.
        also: BTreeSet<Permission>,
    },
    /// No permission, and so no permit: the command has a door of its own, which takes a connector alone, for the person whom it reached. The program's own record that an addressee read their card comes in as the platform's acts do, and not by that door.
    Connector,
    /// It cannot be said, so whoever sends it is refused: it answers an ask of a sort that this program does not know, whose answer may be a person's own act, as a sign-off's is.
    Unknown,
}

/// The permissions that are asked of somebody who acts on a card, or reads it, and that the row of no endpoint names: those that [`asked`] asks in the place of an endpoint's, where the arguments of a command mean another act, and the one that a read of the card asks for its private words.
const NO_ROWS: [Permission; 5] = [
    Permission::CardTagGuarded,
    Permission::CardVerdict,
    Permission::CardSignoff,
    Permission::CardWithdraw,
    Permission::PrivateRead,
];

/// Returns every permission that is asked of whoever acts on a card that is there, or reads it: those that the rows of its endpoints name, in the program's one table of them, and the five of no row. One that no command and no read of a card asks is not among them, whoever holds it; and a command that is added to the table brings its own.
#[must_use]
pub fn of_a_card() -> BTreeSet<Permission> {
    declared()
        .filter(|endpoint| endpoint.address.path.starts_with(CARD))
        .flat_map(|endpoint| endpoint.asks.permissions())
        .chain(NO_ROWS)
        .collect()
}

/// Returns what `command`, sent by `caller` to `card`, asks, where `tags` are the tags that the policy declares. The card is absent where the log holds none of that id, as for a create; any other command is then refused `no_card`, whatever it asks.
#[must_use]
pub fn asked(
    command: &Command,
    card: Option<&Card>,
    caller: &Caller,
    tags: &BTreeMap<TagId, Declared>,
) -> Asked {
    let first = match command {
        Command::Create(create) => {
            return Asked::Permissions {
                first: Permission::CardCreate,
                also: beside_a_create(create, caller, tags),
            };
        }
        Command::ConfirmShown(_) => return Asked::Connector,
        Command::Move(command) => by_move(command, card, caller),
        Command::Tag(tag) => by_tag(&tag.tag, tags.get(&tag.tag), caller),
        Command::Untag(untag) => by_tag(&untag.tag, judged_as(card, &untag.tag, tags), caller),
        Command::Pause(_) | Command::Resume(_) => Permission::CardPause,
        Command::Answer(answer) => match by_answer(answer, card) {
            Some(permission) => permission,
            None => return Asked::Unknown,
        },
        Command::Check(check) if check.check.as_str() == SIGNOFF => Permission::CardSignoff,
        Command::Check(_) => Permission::CardCheck,
        Command::Edit(_) => Permission::CardEdit,
        Command::Accept(_) => Permission::CardAccept,
        Command::Decline(_) => Permission::CardDecline,
        Command::Close(_) => Permission::CardClose,
        Command::Reopen(_) => Permission::CardReopen,
        Command::Split(_) => Permission::CardSplit,
        Command::Take(_) | Command::HandBack(_) => Permission::CardTake,
        Command::Assign(_) | Command::SetOwner(_) => Permission::CardAssign,
        Command::Comment(_)
        | Command::EditComment(_)
        | Command::WithdrawComment(_)
        | Command::Handover(_) => Permission::CardComment,
        Command::Pass(_) => Permission::CardPass,
        Command::Note(_) => Permission::CardNote,
        Command::Link(_) | Command::Unlink(_) => Permission::CardLink,
        Command::Attach(_) => Permission::CardAttach,
        Command::Ask(_) | Command::WithdrawAsk(_) | Command::Consult(_) => Permission::CardAsk,
        Command::Waive(_) => Permission::CardWaive,
        Command::Proof(_) => Permission::CardProof,
    };
    Asked::Permissions {
        first,
        also: BTreeSet::new(),
    }
}

/// Returns what a create asks beside `card.create`: `card.take` where its caller takes the card, and for each tag that it names what adding that tag asks, so that a create carries no tag that its caller could not add.
fn beside_a_create(
    command: &Create,
    caller: &Caller,
    tags: &BTreeMap<TagId, Declared>,
) -> BTreeSet<Permission> {
    let takes = (command.take == Some(true)).then_some(Permission::CardTake);
    command
        .tags
        .iter()
        .map(|id| by_tag(id, tags.get(id), caller))
        .chain(takes)
        .collect()
}

/// Returns what a move asks. A turn's asks `card.move` whatever its target, since the agent's table alone says which moves it may make, one that closes an ungated card among them. Anyone else's asks the permission of the act that it means, as the person's table judges it.
fn by_move(command: &Move, card: Option<&Card>, caller: &Caller) -> Permission {
    if turn(caller).is_some() {
        return Permission::CardMove;
    }
    let waits = card.and_then(Card::known_role).is_some_and(awaits_yes);
    match command.to {
        Role::Dropped if card.is_some_and(|card| card.withdrawers().include(&actor(caller))) => {
            Permission::CardWithdraw
        }
        Role::Dropped if waits => Permission::CardDecline,
        Role::WaitingToStart if waits => Permission::CardAccept,
        Role::Dropped | Role::Done => Permission::CardClose,
        Role::WaitingToStart
        | Role::Intake
        | Role::WaitingForYes
        | Role::Working
        | Role::NeedsPerson
        | Role::AwaitingSignoff
        | Role::Landing => Permission::CardMove,
    }
}

/// Returns what adding or removing the tag `id` asks, by its declaration where it is judged as a declared one: `card.tag` of a plain tag, and of a setter whom the declaration names; `card.tag_guarded` of anyone else, and of a laptop whoever its person is, since a laptop is given no guarded tag. [`PAUSED`] asks `card.tag` of everyone, since no such command adds or removes it: whoever may tag at all is told which commands do.
fn by_tag(id: &TagId, declared: Option<&Declared>, caller: &Caller) -> Permission {
    if id.as_str() == PAUSED {
        return Permission::CardTag;
    }
    let laptop = match Who::of(caller) {
        Who::Laptop | Who::ReportersLaptop => true,
        Who::Engineer
        | Who::Reporter
        | Who::Build
        | Who::Investigation
        | Who::Extension
        | Who::Automation
        | Who::Platform => false,
    };
    let guarded = declared.is_some_and(|declared| {
        laptop || !declared.setters.iter().any(|setter| names(setter, caller))
    });
    if guarded {
        Permission::CardTagGuarded
    } else {
        Permission::CardTag
    }
}

/// Returns what an answer asks: the permission of the act that settles an ask of its sort, and none that can be said for a sort that this program does not know. An answer to an ask that the card does not hold asks `card.answer`.
fn by_answer(command: &Answer, card: Option<&Card>) -> Option<Permission> {
    let Some(ask) = card.and_then(|card| card.asks.get(&command.ask)) else {
        return Some(Permission::CardAnswer);
    };
    match &ask.put.kind {
        // An ask of the kind `held` takes no answer, which the board says to whom it is for.
        Open::Known(AskKind::Question | AskKind::Held) => Some(Permission::CardAnswer),
        Open::Known(AskKind::Acceptance) => Some(Permission::CardAccept),
        Open::Known(AskKind::Signoff) => Some(Permission::CardSignoff),
        Open::Known(AskKind::Trial) => Some(Permission::CardVerdict),
        Open::Unknown(_) => None,
    }
}
