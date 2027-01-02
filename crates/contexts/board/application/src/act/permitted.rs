// SPDX-License-Identifier: Apache-2.0
//! A command that its caller may send, by access's check (of a permission): what the board tells the check of the command's card, and what it answers where the check refuses.
//!
//! The check comes after the refusals that a turn's own guard gives and before anything is said of the card, its revision and a newer program's line among it, so that a card or a board that is hidden from the caller is answered as one that is not there. In `asking`, what else the check says of a caller: whether they read a card, and which boards they see.

pub(crate) mod asking;

use access_application::{
    Asker, Board, Card as Checked, Failure, Grants, Missing, Refused, Relation, Resource, Target,
};
use board_domain::{Asked, Card, TurnsCard, asked, guard};
use board_ports::Read;
use serde_json::Value;
use wire::access::{Caller, OrganisationId, Permission};
use wire::board::{ActorId, BoardId, CardId, Command, Holder, SIGNOFF, Seq};
use wire::{Code, Open, Refusal};

use crate::commit::Sender;
use crate::judging::Judging;
use crate::named::{self, Makes};
use asking::{Asking, told_newer};

/// A command that the check permitted its caller, or that a connector sends by the door of its own: the one thing of a caller's that a unit's body takes. Its fields are its file's alone, whose one function makes it, so that no command reaches the body unchecked.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Permitted<'a> {
    /// The card, as its lock read it, absent where the command makes it.
    card: Option<&'a Card>,
    /// The command.
    command: &'a Command,
    /// Who sent it.
    caller: &'a Caller,
    /// The card that a create says it grows out of, where its caller reads it: of any other, and of none, nothing is taken.
    from: Option<CardId>,
    /// The own card of the turn that sent it, where that is not `card`: of a turn that creates one, as the own card's lock read it. None of any other caller.
    own: Option<&'a Card>,
}

impl<'a> Permitted<'a> {
    /// Returns the card, the command and its caller.
    pub(crate) const fn parts(self) -> (Option<&'a Card>, &'a Command, &'a Caller) {
        (self.card, self.command, self.caller)
    }

    /// Returns the card whose reporter a create takes: the one that it says it grows out of, where its caller reads it.
    pub(crate) const fn from(self) -> Option<CardId> {
        self.from
    }

    /// Returns the line (of the log) that the turn which sent the command began by, as its own card holds it, which caused what the command writes: none of any other caller.
    pub(crate) fn began(self) -> Option<Seq> {
        let mut cards = [self.card, self.own].into_iter().flatten();
        cards.find_map(|card| card.began(self.caller))
    }

    /// Returns the line (of the log) of the held comment that the command passes on, which caused what it writes: none of any other command, nor where the card has no such comment.
    pub(crate) fn passed(self) -> Option<Seq> {
        if let Command::Pass(pass) = self.command {
            let passed = self.card?.comments.get(&pass.passes)?;
            return Some(passed.line);
        }
        None
    }

    /// Returns what a create reads of the own card of the turn that sends it: its people, who pass to the new card, and what its turns began under.
    pub(crate) fn turns_card(self) -> Option<TurnsCard> {
        self.own.map(|own| TurnsCard {
            reporter: own.reporter,
            owner: own.owner,
            began_under: own.began_under,
        })
    }
}

/// What the check of a command reads of it, but for its caller's grants.
pub(crate) struct Checking<'a> {
    /// The policy that judges it.
    pub(crate) judging: &'a Judging,
    /// The organisation that its caller's credential names.
    pub(crate) organisation: &'a OrganisationId,
    /// Who sent it.
    pub(crate) caller: &'a Caller,
    /// The command.
    pub(crate) command: &'a Command,
    /// The card that it is sent to.
    pub(crate) id: CardId,
    /// What that card's lock read, absent where the store holds no such card.
    pub(crate) read: Option<&'a Read>,
    /// What was read of the card of a turn that creates a card, by that card's lock, or that sent the command to another; absent for any other command and caller.
    pub(crate) own: Option<&'a Read>,
    /// What was read of the card that a create says it grows out of, absent where the store holds no such card.
    pub(crate) from: Option<&'a Read>,
}

/// The door that a caller comes by, as far as the check of a command asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Door {
    /// A connector's, which alone says that an ask reached its addressee.
    Connector,
    /// A turn's, which does no act that is a person's own.
    Turn,
    /// A laptop's, which does no act that is a person's own.
    Laptop,
    /// Any other.
    Other,
}

/// Returns the command of `checking` where its caller may send it, or its refusal, asking the check on the grants that `unit` reads by `access`.
///
/// In this order: a card that the store does not hold is `no_card`; so is one on a closed board that a turn does not see, and a create of a turn's there is `bad_ref`; a turn is held by its guard, on its own card for a create too; then the check is asked for each permission that [`asked`] names, on the card, or for a create on its board. What a connector alone sends asks no permission, and any other caller of it is refused `not_yours`; and an answer to an ask of a sort that this program does not know is refused `newer_card`: each once the check says that the card is not hidden from its caller. A card that holds a newer program's line is `newer_card` to whoever [`told_newer`] says is told of it, and `no_card` to anyone else. Last, a create's `from` is taken where its caller reads that card, as [`Asking::source`] says, and is else as a card that is not there.
///
/// # Errors
///
/// Access's failure, as its calls say.
pub(crate) async fn permitted<'a, Unit, G: Grants<Unit>>(
    access: &G,
    unit: Unit,
    checking: &Checking<'a>,
) -> Result<(Unit, Result<Permitted<'a>, Box<Refusal>>), Failure> {
    let &Checking {
        judging,
        organisation,
        caller,
        command,
        id,
        read,
        own,
        from,
    } = checking;
    let asking = Asking {
        judging,
        sender: Sender {
            organisation,
            caller,
        },
        own: own.map(|own| on_board(own).clone()),
    };
    let newer = newer(read);
    if let (Some(refusal), Some(read), Makes::Nothing | Makes::Pieces(_)) =
        (&newer, read, named::makes(command))
    {
        let (unit, judged) = asking.reads(access, unit, read, Some(id)).await?;
        let refusal = if told_newer(&judged) {
            refusal.clone()
        } else {
            no_card()
        };
        return Ok((unit, Err(refusal)));
    }
    let card = card(read);
    let sent = Permitted {
        card,
        command,
        caller,
        from: None,
        own: self::card(own),
    };
    let resource = match resource(checking, card) {
        Ok(resource) => resource,
        Err(refusal) => return Ok((unit, Err(refusal))),
    };
    let (unit, held) = held(access, unit, checking, &asking, &resource).await?;
    if let Err(refusal) = held {
        return Ok((unit, Err(refusal)));
    }
    let needs = asked(command, card, caller, &judging.tags);
    if needs == Asked::Connector && door(caller) == Door::Connector {
        return Ok((unit, Ok(sent)));
    }
    let (permissions, instead) = put(needs);
    let asker = Asker {
        organisation,
        caller,
        listed: &judging.listed,
        board: asking.own.clone(),
    };
    let (unit, judged) =
        access_application::permitted(access, unit, &asker, &permissions, &resource).await?;
    let answer = match (judged, instead) {
        (Err(refused), _) if refused.missing == Missing::Resource => Err(hidden(&resource)),
        (Ok(()) | Err(_), Some((code, sentence))) => Err(Box::new(Refusal::new(code, sentence))),
        (Err(refused), None) => Err(refusal(caller, &refused)),
        (Ok(()), None) => newer.map_or(Ok(sent), Err),
    };
    let on = match &resource.target {
        Target::Board(on) => Some(on),
        Target::Card(_) | Target::Organisation | Target::FirstPool => None,
    };
    let (Ok(sent), Some(named), Some(on)) = (&answer, named::from(command), on) else {
        return Ok((unit, answer));
    };
    let (unit, from) = asking.source(access, unit, named, from, on).await?;
    Ok((unit, Ok(Permitted { from, ..*sent })))
}

/// Returns the permissions that the check is asked for a command that asks `needs`; and, where no permission gives it, `card.read`, which says whether the card is hidden from its caller, with what whoever sees the card is refused.
fn put(needs: Asked) -> (Vec<Permission>, Option<(Code, &'static str)>) {
    let instead = match needs {
        Asked::Permissions { first, also } => {
            return (std::iter::once(first).chain(also).collect(), None);
        }
        Asked::Connector => (
            Code::NotYours,
            "Only a connector says that an ask reached its addressee.",
        ),
        Asked::Unknown => (
            Code::NewerCard,
            "The ask is of a sort that a newer program wrote, and this program does not know what an answer to it decides.",
        ),
    };
    (vec![Permission::CardRead], Some(instead))
}

/// Holds a turn that sent the command of `checking` to what its guard allows of `resource`, and of its own card as it creates one, and any other caller to nothing. Where the board of `resource` is closed, and the check says that the turn, `asking`, does not see `resource`, it is told so before its guard says anything, so that it learns nothing of a closed board but its own card's.
///
/// # Errors
///
/// Access's failure, as its calls say; and inside, `no_card` or `bad_ref` in the words of what is not there; what the guard of a turn refuses; and `newer_card` where the card of a turn that creates holds a newer program's line, on which this program decides nothing.
async fn held<Unit, G: Grants<Unit>>(
    access: &G,
    mut unit: Unit,
    checking: &Checking<'_>,
    asking: &Asking<'_>,
    resource: &Resource,
) -> Result<(Unit, Result<(), Box<Refusal>>), Failure> {
    let closed = match &resource.target {
        Target::Board(board) => !board.open,
        Target::Card(card) => !card.board.open,
        Target::Organisation | Target::FirstPool => false,
    };
    if closed && door(checking.caller) == Door::Turn {
        let target = resource.target.clone();
        let (asked, judged) = asking
            .holds(access, unit, Permission::CardRead, target)
            .await?;
        unit = asked;
        if judged.is_err_and(|refused| refused.missing == Missing::Resource) {
            return Ok((unit, Err(hidden(resource))));
        }
    }
    let guarded = match named::makes(checking.command) {
        Makes::Card(_) => guard(None, checking.caller)
            .and_then(|()| newer(checking.own).map_or(Ok(()), Err))
            .and_then(|()| guard(card(checking.own), checking.caller)),
        Makes::Nothing | Makes::Pieces(_) => guard(card(checking.read), checking.caller),
    };
    Ok((unit, guarded))
}

/// Returns what the command of `checking`, sent to `card`, is checked on: for a create, the board that it names; and for any other, its card, with who each person is to it.
///
/// # Errors
///
/// `no_card` where the store holds no card that a command but a create is sent to; and what [`named::board`] refuses.
fn resource(checking: &Checking<'_>, card: Option<&Card>) -> Result<Resource, Box<Refusal>> {
    let target = match (named::makes(checking.command), card) {
        (Makes::Card(create), _) => {
            let named = named::board(create, checking.judging)?;
            Target::Board(as_checked(&named.id, checking.judging))
        }
        (Makes::Nothing | Makes::Pieces(_), None) => return Err(no_card()),
        (Makes::Nothing | Makes::Pieces(_), Some(card)) => {
            let put_to = addressee(card, checking.command, *checking.caller.actor());
            as_asked(card, checking.judging, put_to)
        }
    };
    Ok(Resource {
        organisation: checking.organisation.clone(),
        target,
    })
}

/// Returns the board `id` as the check reads it: open to its organisation where the policy of `judging` says so, and closed where it says not, or does not state the board, of which it then says nothing.
pub(crate) fn as_checked(id: &BoardId, judging: &Judging) -> Board {
    Board {
        id: id.clone(),
        open: judging.board(id).is_some_and(|board| board.open),
    }
}

/// Returns `card` as the check is asked of it under `judging`: its board, and who each person is to it, as [`persons`] says; with `put_to` as an addressee, where there is one.
pub(crate) fn as_asked(card: &Card, judging: &Judging, put_to: Option<ActorId>) -> Target {
    let mut relations = persons(card);
    relations.extend(put_to.map(|actor| (actor, Relation::Addressee)));
    Target::Card(Checked {
        board: as_checked(&card.board, judging),
        id: card.id,
        relations,
    })
}

/// Returns `actor`, who sends `command` to `card`, where the board's own rule says that what the command answers was put to them. For an answer that is the ask that it names, by [`Card::addresses`]; for the check `signoff`, what [`signs_off`] says; and any other command answers nothing, so that nobody is an addressee for it.
pub(crate) fn addressee(card: &Card, command: &Command, actor: ActorId) -> Option<ActorId> {
    if let Command::Answer(answer) = command {
        let ask = card.asks.get(&answer.ask)?;
        return card.addresses(&ask.put.to, actor).then_some(actor);
    }
    if let Command::Check(check) = command
        && check.check.as_str() == SIGNOFF
    {
        return signs_off(card, actor);
    }
    None
}

/// Returns `actor` where the check `signoff` of `card` is put to them, as it is to the card's engineer.
pub(crate) fn signs_off(card: &Card, actor: ActorId) -> Option<ActorId> {
    card.engineer.filter(|engineer| *engineer == actor)
}

/// Returns who each person is to `card`, whatever is asked of it: its reporter, its owner, its engineer and the person who holds it.
fn persons(card: &Card) -> Vec<(ActorId, Relation)> {
    let holder = match &card.holder {
        Open::Known(Holder::Person { actor }) => Some(*actor),
        Open::Known(Holder::Program | Holder::NoOne) | Open::Unknown(_) => None,
    };
    [
        (Some(card.reporter), Relation::Reporter),
        (Some(card.owner), Relation::Owner),
        (card.engineer, Relation::Engineer),
        (holder, Relation::Holder),
    ]
    .into_iter()
    .filter_map(|(person, relation)| Some((person?, relation)))
    .collect()
}

/// Returns the door that `caller` comes by.
const fn door(caller: &Caller) -> Door {
    match caller {
        Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        } => Door::Connector,
        Caller::Turn(_) => Door::Turn,
        Caller::Laptop { actor: _, role: _ } => Door::Laptop,
        Caller::Person {
            actor: _,
            role: _,
            surface: _,
        }
        | Caller::Extension { actor: _ }
        | Caller::Automation { actor: _ }
        | Caller::Platform { actor: _ } => Door::Other,
    }
}

/// Returns the card that `read` folded: none where there is none, or where it holds a line that a newer program wrote.
pub(crate) fn card(read: Option<&Read>) -> Option<&Card> {
    match read {
        Some(Read::Card(card)) => Some(card),
        Some(Read::Newer {
            board: _,
            kind: _,
            v: _,
        })
        | None => None,
    }
}

/// Returns the board of the card that the store read as `read`.
pub(crate) const fn on_board(read: &Read) -> &BoardId {
    match read {
        Read::Card(card) => &card.board,
        Read::Newer {
            board,
            kind: _,
            v: _,
        } => board,
    }
}

/// Refuses a card that holds a line that a newer program wrote, on which this program decides nothing; none where `read` holds no such line.
fn newer(read: Option<&Read>) -> Option<Box<Refusal>> {
    match read {
        Some(Read::Newer { board: _, kind, v }) => Some(Box::new(Refusal::new(
            Code::NewerCard,
            &format!(
                "The card holds a line of the kind `{kind}` in its shape {v}, which a newer program wrote: this program decides nothing on it."
            ),
        ))),
        Some(Read::Card(_)) | None => None,
    }
}

/// Refuses a command to a card that is not there, and, in the same words, one to a card that is hidden from its caller.
pub(crate) fn no_card() -> Box<Refusal> {
    Box::new(Refusal::new(Code::NoCard, "No card has this id."))
}

/// Refuses a command on `resource`, which is hidden from its caller, as one that is not there: a card, or a board in the words of one that the policy does not state.
fn hidden(resource: &Resource) -> Box<Refusal> {
    match &resource.target {
        Target::Board(board) => Box::new(named::unknown(&board.id)),
        Target::Card(_) | Target::Organisation | Target::FirstPool => no_card(),
    }
}

/// Returns what the check's refusal `refused` answers `caller`, who sent a command: `person_only` where the act is a person's own, which neither a laptop nor a turn ever does; and else what [`unpermitted`] says, where no grant or relation gives it them, or their credential does not hold it.
fn refusal(caller: &Caller, refused: &Refused) -> Box<Refusal> {
    let permission = refused.permission;
    let an_agents = match door(caller) {
        Door::Laptop | Door::Turn => permission.personal(),
        Door::Connector | Door::Other => false,
    };
    let own_act = match refused.missing {
        Missing::OwnAct => true,
        Missing::Ceiling => an_agents,
        Missing::Resource
        | Missing::OwnCard
        | Missing::NotLive
        | Missing::Grant
        | Missing::Exceeds
        | Missing::Place => false,
    };
    if !own_act {
        return unpermitted(refused);
    }
    let sentence =
        format!("Only a person may do this, never an agent: `{permission}` is a person's own act.");
    let refusal = Refusal::new(Code::PersonOnly, &sentence);
    Box::new(refusal.with_details(facts(refused).into_iter().collect()))
}

/// Returns what the check's refusal `refused` answers a caller from whom nothing that they named is hidden, which whoever asks says first: `not_permitted`, one refusal for an act on a card that is no person's own, and for each on what is no card, as the organisation's settings, a pool of its and a board as it is configured are, those of a context above among them.
#[must_use]
pub fn unpermitted(refused: &Refused) -> Box<Refusal> {
    let why = match refused.missing {
        Missing::Ceiling => unheld(refused.permission),
        Missing::Resource
        | Missing::OwnCard
        | Missing::NotLive
        | Missing::OwnAct
        | Missing::Grant
        | Missing::Exceeds
        | Missing::Place => ungranted(refused.permission),
    };
    not_permitted(refused, &why)
}

/// Returns why a caller whose credential does not hold `permission` may not act.
fn unheld(permission: Permission) -> String {
    format!("their credential does not hold `{permission}`, whatever they are granted.")
}

/// Returns why a caller may not act where nothing of theirs gives `permission`.
fn ungranted(permission: Permission) -> String {
    format!("no grant or relation of theirs gives `{permission}` here.")
}

/// Returns what every refusal of the check tells a program: the step that refused, and the permission.
fn facts(refused: &Refused) -> [(String, Value); 2] {
    [
        ("step".to_owned(), refused.step.to_string().into()),
        (
            "permission".to_owned(),
            refused.permission.to_string().into(),
        ),
    ]
}

/// Returns the refusal `not_permitted` of the check's `refused`, for the reason `why`, with what is missing and the roles whose holders can give it.
fn not_permitted(refused: &Refused, why: &str) -> Box<Refusal> {
    let ask: Vec<&str> = refused.ask.iter().map(|role| role.id()).collect();
    let more = [
        ("missing".to_owned(), refused.missing.to_string().into()),
        ("ask".to_owned(), ask.into()),
    ];
    let refusal = Refusal::new(
        Code::NotPermitted,
        &format!("This caller may not do this: {why}"),
    );
    Box::new(refusal.with_details(facts(refused).into_iter().chain(more).collect()))
}
