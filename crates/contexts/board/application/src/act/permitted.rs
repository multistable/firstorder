// SPDX-License-Identifier: Apache-2.0
//! A command that its caller may send, by access's check (of a permission): what the board tells the check of the command's card, and what it answers where the check refuses.
//!
//! The check comes after the refusals that a turn's own guard gives and before anything is said of the card, its revision and a newer program's line among it, so that a card or a board that is hidden from the caller is answered as one that is not there.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use access_application::{Asker, Board, Failure, Grants, Missing, Refused, Relation, Resource};
use access_application::{Card as Checked, Step, Target};
use board_domain::{Asked, Author, Card, Standing, asked, decide, guard};
use board_ports::{Facts, Read};
use serde_json::Value;
use wire::access::{Caller, OrganisationId, Permission};
use wire::board::{ActorId, BoardId, CardId, Command, Holder, SIGNOFF};
use wire::{Code, Open, Refusal, Time};

use crate::judging::Judging;
use crate::named::{self, Makes};

/// A command that the check permitted its caller, or that a connector sends by the door of its own: the one thing of a caller's that a unit's body takes. Its fields are its file's alone, whose one function makes it, so that no command reaches the body unchecked.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Permitted<'a> {
    /// The card, as its lock read it, absent where the command makes it.
    card: Option<&'a Card>,
    /// The command.
    command: &'a Command,
    /// Who sent it.
    caller: &'a Caller,
}

impl<'a> Permitted<'a> {
    /// Returns the card, the command and its caller.
    pub(crate) const fn parts(self) -> (Option<&'a Card>, &'a Command, &'a Caller) {
        (self.card, self.command, self.caller)
    }

    /// Returns the sort of the author of the words that the command cites, where the card holds them.
    pub(crate) fn cited(self, judging: &Judging) -> Option<Author> {
        let comment = self.card?.comments.get(&named::cites(self.command)?)?;
        Some(judging.author(&comment.author, &comment.via))
    }

    /// Returns the person whose words a turn cites: none for any other caller, who acts by their own right, and none where the words are no person's, or do not stand on the card.
    fn cited_person(self, judging: &Judging) -> Option<ActorId> {
        let by_a_turn = match self.cited(judging)? {
            Author::Person(_) => door(self.caller) == Door::Turn,
            Author::Agent | Author::Extension | Author::Platform => false,
        };
        let comment = self.card?.comments.get(&named::cites(self.command)?)?;
        (by_a_turn && comment.standing == Standing::Stands).then_some(comment.author)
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
    /// What was read of the card of a turn that creates, absent for any other command and caller.
    pub(crate) own: Option<&'a Read>,
    /// The unit's time.
    pub(crate) now: Time,
}

/// The door that a caller comes by, as far as the check of a command asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Door {
    /// A connector's, which alone says that an ask reached its addressee.
    Connector,
    /// A turn's, which may act by a person's words.
    Turn,
    /// A laptop's, which does no act that is a person's own.
    Laptop,
    /// Any other.
    Other,
}

/// Returns the command of `checking` where its caller may send it, or its refusal, asking the check on the grants that `unit` reads by `access`.
///
/// In this order: a card that the store does not hold is `no_card`; a turn is held by its guard; then the check is asked for each permission that [`asked`] names, on the card, or for a create on its board. What a connector alone sends asks no permission, and any other caller of it is refused `not_yours`; and an answer to an ask of a sort that this program does not know is refused `newer_card`: each once the check says that the card is not hidden from its caller. A card that holds a newer program's line is `newer_card` to whoever [`sees_newer`] lets see it, and `no_card` to anyone else.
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
        now: _,
    } = checking;
    let newer = newer(read);
    if let (Some(refusal), Makes::Nothing | Makes::Pieces(_)) = (&newer, named::makes(command)) {
        let (unit, seen) =
            sees_newer(access, unit, judging, (organisation, caller), Some(id)).await?;
        let refusal = if seen { refusal.clone() } else { no_card() };
        return Ok((unit, Err(refusal)));
    }
    let card = card(read);
    let sent = Permitted {
        card,
        command,
        caller,
    };
    let resource = match resource(checking, card) {
        Ok(resource) => resource,
        Err(refusal) => return Ok((unit, Err(refusal))),
    };
    let (permissions, instead) = match asked(command, card, caller, &judging.tags) {
        Asked::Permissions { first, also } => (std::iter::once(first).chain(also).collect(), None),
        Asked::Connector if door(caller) == Door::Connector => return Ok((unit, Ok(sent))),
        Asked::Connector => (
            vec![Permission::CardRead],
            Some((
                Code::NotYours,
                "Only a connector says that an ask reached its addressee.",
            )),
        ),
        Asked::Unknown => (
            vec![Permission::CardRead],
            Some((
                Code::NewerCard,
                "The ask is of a sort that a newer program wrote, and this program does not know what an answer to it decides.",
            )),
        ),
    };
    let asker = Asker {
        organisation,
        caller,
        listed: &judging.listed,
        cites: sent.cited_person(judging),
        board: self::card(own).map(|card| card.board.clone()),
    };
    let (unit, judged) =
        access_application::permitted(access, unit, &asker, &permissions, &resource).await?;
    let answer = match (judged, instead) {
        (Err(refused), _) if refused.missing == Missing::Resource => Err(hidden(&resource)),
        (Ok(()) | Err(_), Some((code, sentence))) => Err(Box::new(Refusal::new(code, sentence))),
        (Err(refused), None) => Err(refusal(checking, sent, &refused)),
        (Ok(()), None) => newer.map_or(Ok(sent), Err),
    };
    Ok((unit, answer))
}

/// Returns whether `caller`, of `organisation`, may see a card that holds a newer program's line, asking the check on the grants that `unit` reads by `access`. Such a card says neither its board nor who anyone is to it, so it is hidden from whoever may not read the cards of every board that the policy states: a guest, who sees the cards that they reported alone, an extension, and whoever holds nothing on a closed board among them. A turn sees its own card, by the card's id, `id`, which a card found by its key does not say.
///
/// # Errors
///
/// Access's failure, as its calls say.
pub(crate) async fn sees_newer<Unit, G: Grants<Unit>>(
    access: &G,
    mut unit: Unit,
    judging: &Judging,
    (organisation, caller): (&OrganisationId, &Caller),
    id: Option<CardId>,
) -> Result<(Unit, bool), Failure> {
    let asker = Asker {
        organisation,
        caller,
        listed: &judging.listed,
        cites: None,
        board: None,
    };
    for board in &judging.boards {
        let board = as_checked(&board.id, judging);
        let (permission, target) = match id {
            Some(id) => {
                let relations = Vec::new();
                let card = Checked {
                    board,
                    id,
                    relations,
                };
                (Permission::CardRead, Target::Card(card))
            }
            None => (Permission::BoardRead, Target::Board(board)),
        };
        let resource = Resource {
            organisation: organisation.clone(),
            target,
        };
        let (read, judged) =
            access_application::permitted(access, unit, &asker, &[permission], &resource).await?;
        unit = read;
        let hidden = judged.is_err_and(|refused| match refused.step {
            Step::Organisation | Step::Given => true,
            Step::Ceiling | Step::Personal => false,
        });
        if hidden {
            return Ok((unit, false));
        }
    }
    Ok((unit, true))
}

/// Returns what the command of `checking`, sent to `card`, is checked on: for a create, the board that it names; and for any other, its card, with who each person is to it.
///
/// # Errors
///
/// `no_card` where the store holds no card that a command but a create is sent to; what the guard of a turn refuses; `bad_ref` as [`named::board`] says; and `newer_card` where the card of a turn that creates holds a newer program's line, since its board is not known.
fn resource(checking: &Checking<'_>, card: Option<&Card>) -> Result<Resource, Box<Refusal>> {
    let target = match (named::makes(checking.command), card) {
        (Makes::Card(create), _) => {
            guard(None, checking.caller)?;
            newer(checking.own).map_or(Ok(()), Err)?;
            let named = named::board(create, checking.judging)?;
            Target::Board(as_checked(&named.id, checking.judging))
        }
        (Makes::Nothing | Makes::Pieces(_), None) => return Err(no_card()),
        (Makes::Nothing | Makes::Pieces(_), Some(card)) => {
            guard(Some(card), checking.caller)?;
            Target::Card(Checked {
                board: as_checked(&card.board, checking.judging),
                id: card.id,
                relations: relations(card, checking.command, *checking.caller.actor()),
            })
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

/// Returns who each person is to `card`, for `command`, which `actor` sends: its reporter, its owner, its engineer and the person who holds it, and `actor` as an addressee where the board's own rule says that what the command answers was put to them. For an answer that is the ask that it names, by [`Card::addresses`]; for the check `signoff`, the card's engineer; and any other command answers nothing, so that nobody is an addressee for it.
fn relations(card: &Card, command: &Command, actor: ActorId) -> Vec<(ActorId, Relation)> {
    let holder = match &card.holder {
        Open::Known(Holder::Person { actor }) => Some(*actor),
        Open::Known(Holder::Program | Holder::NoOne) | Open::Unknown(_) => None,
    };
    let mut put = false;
    if let Command::Answer(answer) = command {
        let ask = card.asks.get(&answer.ask);
        put = ask.is_some_and(|ask| card.addresses(&ask.put.to, actor));
    }
    if let Command::Check(check) = command {
        put = check.check.as_str() == SIGNOFF && card.engineer == Some(actor);
    }
    [
        (Some(card.reporter), Relation::Reporter),
        (Some(card.owner), Relation::Owner),
        (card.engineer, Relation::Engineer),
        (holder, Relation::Holder),
        (put.then_some(actor), Relation::Addressee),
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
        | Caller::Platform { actor: _ } => Door::Other,
    }
}

/// Returns the card that `read` folded: none where there is none, or where it holds a line that a newer program wrote.
pub(crate) fn card(read: Option<&Read>) -> Option<&Card> {
    match read {
        Some(Read::Card(card)) => Some(card),
        Some(Read::Newer { kind: _, v: _ }) | None => None,
    }
}

/// Refuses a card that holds a line that a newer program wrote, on which this program decides nothing; none where `read` holds no such line.
fn newer(read: Option<&Read>) -> Option<Box<Refusal>> {
    match read {
        Some(Read::Newer { kind, v }) => Some(Box::new(Refusal::new(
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

/// Returns what the check's refusal `refused` answers whoever sent `sent`: `person_only` where the act is a person's own, which a laptop never does and a turn only by citing them; and `not_permitted` for anything else that no grant or relation gives whoever was judged, the caller or the person whose words a turn cites, or that the caller's credential does not hold. A turn whose cited words are no person's, or do not stand on the card, is refused as the board refuses the citation.
fn refusal(checking: &Checking<'_>, sent: Permitted<'_>, refused: &Refused) -> Box<Refusal> {
    let permission = refused.permission;
    let (own_act, why) = match refused.missing {
        Missing::OwnAct => (true, String::new()),
        Missing::Ceiling => (
            door(sent.caller) == Door::Laptop && permission.personal(),
            unheld(permission),
        ),
        Missing::Resource
        | Missing::OwnCard
        | Missing::NotLive
        | Missing::Grant
        | Missing::Exceeds
        | Missing::Place => {
            let cited = sent.cited_person(checking.judging);
            let whose = cited.map_or("theirs", |_| "the person whose words they cite");
            (false, ungranted(whose, permission))
        }
    };
    if own_act {
        return citation(checking, sent).unwrap_or_else(|| {
            let sentence = format!(
                "Only a person may do this, never an agent: `{permission}` is a person's own act."
            );
            let refusal = Refusal::new(Code::PersonOnly, &sentence);
            Box::new(refusal.with_details(facts(refused).into_iter().collect()))
        });
    }
    not_permitted(refused, &why)
}

/// Returns what the check's refusal `refused` answers a caller who acts by their own right on what is no card and no board, as the organisation's settings are, and whom nothing is hidden from: `not_permitted`.
pub(crate) fn unpermitted(refused: &Refused) -> Box<Refusal> {
    let why = match refused.missing {
        Missing::Ceiling => unheld(refused.permission),
        Missing::Resource
        | Missing::OwnCard
        | Missing::NotLive
        | Missing::OwnAct
        | Missing::Grant
        | Missing::Exceeds
        | Missing::Place => ungranted("theirs", refused.permission),
    };
    not_permitted(refused, &why)
}

/// Returns why a caller whose credential does not hold `permission` may not act.
fn unheld(permission: Permission) -> String {
    format!("their credential does not hold `{permission}`, whatever its person is granted.")
}

/// Returns why a caller may not act where nothing of `whose` gives `permission`.
fn ungranted(whose: &str, permission: Permission) -> String {
    format!("no grant or relation of {whose} gives `{permission}` here.")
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

/// Returns the board's own refusal of the words that `sent` cites, where it cites some: the command decided as it stands, on given facts that no citation reads.
fn citation(checking: &Checking<'_>, sent: Permitted<'_>) -> Option<Box<Refusal>> {
    named::cites(sent.command)?;
    let board = checking.judging.board(&sent.card?.board)?;
    let facts = Facts {
        today: BTreeMap::new(),
        from_reporter: None,
        cause: None,
    };
    let cited = sent.cited(checking.judging);
    let given = checking.judging.given(board, NonZeroU32::MIN, facts, cited);
    decide(sent.card, sent.command, sent.caller, &given, checking.now).err()
}
