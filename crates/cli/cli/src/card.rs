// SPDX-License-Identifier: Apache-2.0
//! What the card commands share: the key that each run makes or is given, the one way to send a command to one card, [`Sending::sent`], the answer of a call, whole whether the server did what was asked or refused it, and what each offers to run next.
//!
//! Each leaf's file holds its command's entry first, which the list names, and then what answers it. A leaf knows no server: the program hands it the transport that carries its calls, and the keys that it makes, as values.

/// The commands of the asks on a card: `card ask`, `card withdraw-ask` and `card answer`, each a leaf's file in `src/card/asks/`. The board, and access's check before it, judge who may: a leaf sends what its line says.
pub(crate) mod asks {
    pub(crate) mod answer;
    pub(crate) mod ask;
    pub(crate) mod withdraw_ask;
}
pub(crate) mod assign;
pub(crate) mod close;
pub(crate) mod comment;
pub(crate) mod create;
pub(crate) mod edit;
pub(crate) mod edit_comment;
/// The commands of the checks and of the proof of a card: `card check`, `card waive` and `card proof`, each a leaf's file in `src/card/evidence/`. The board, and access's check before it, judge who may: a leaf sends what its line says.
pub(crate) mod evidence {
    pub(crate) mod check;
    pub(crate) mod proof;
    pub(crate) mod waive;
}
pub(crate) mod hand_back;
/// The command of the organisation's cards, and of no one of them: `card list`, a leaf's file in `src/card/listing/`.
pub(crate) mod listing {
    pub(crate) mod list;
}
pub(crate) mod marks;
pub(crate) mod moves;
pub(crate) mod reopen;
pub(crate) mod show;
pub(crate) mod split;
pub(crate) mod take;
/// The command that a turn alone sends: `card consult`, a leaf's file in `src/card/turns/`. The board judges who may: a leaf sends what its line says.
pub(crate) mod turns {
    pub(crate) mod consult;
}
/// The command that says what a card waits for: `card why`, a leaf's file in `src/card/waiting/`.
pub(crate) mod waiting {
    pub(crate) mod why;
}
pub(crate) mod withdraw_comment;

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use client::{Client, Read, Stop};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use wire::board::{
    ActorId, Addressee, AskId, CardId, CommandKey, CommentId, Committed, Role, UuidId,
};
use wire::{Code, Envelope, NextAction, Param, Refusal};

use crate::Refused;
use crate::answers::{Program, misread};
use crate::card::marks::link::CARD_LINK;
use crate::card::moves::CARD_MOVE;
use crate::card::show::CARD_SHOW;
use crate::commands::Command;
use crate::describe::{describe, offered};
use crate::words::{Choice, Flag, Given, Unread, Written, fields_unread};

/// The keys that the card commands make, which the host fills from the system's randomness and hands to [`run`](crate::run), as it hands its server.
pub trait Keys {
    /// Returns a new key, which no other command was given.
    ///
    /// # Errors
    ///
    /// Where the system gives no randomness, `bug`, with what to do about it.
    fn fresh(&self) -> Result<CommandKey, Box<Refused>>;
}

/// Returns what gives a refusal of a reader of the command's words, whose sentence holds none of them, as the command line's own, with `fix`.
pub(crate) fn refusing(fix: &'static str) -> impl Fn(Refusal) -> Box<Refused> {
    move |refusal| Refused::of(refusal, fix)
}

/// Returns how an id of the sort `T` is written as a word of a line, which a caller finds as `found` says: the one statement of the form of an id that is a UUID, which [`id_of`] reads.
pub(crate) const fn an_id<T: UuidId>(found: &'static str) -> Written {
    Written {
        how: "a UUID",
        reads: |word| word.parse::<T>().is_ok(),
        found: Some(found),
    }
}

/// Returns the id that `word` gives, the value of `flag`, or the word of the place that `flag` names, where `written`, which [`an_id`] made, holds it to one: the one reader of an id that is a UUID.
///
/// # Errors
///
/// Why the form does not take a value that is no id, which the program said before the leaf ran.
pub(crate) fn id_of<T: UuidId>(
    flag: &'static str,
    word: &str,
    written: Written,
) -> Result<T, Unread> {
    word.parse().map_err(|_| written.unread(flag))
}

/// The id of a card's owner, by which `card assign` names the one that it sets and `card list` the one whose cards it lists, as [`id_of`] reads it.
pub(crate) const OWNER: Written =
    an_id::<ActorId>("as `card show` of a card that they own gives it under `owner`");

/// The id of a comment on the card of a line.
const COMMENT: Written = an_id::<CommentId>("as `card show` of the card gives it under `comments`");

/// Returns the flag `name`, whose value is the id of a comment on the card of the line, as [`comment_of`] reads it, and which a line may leave out.
pub(crate) const fn naming_a_comment(name: &'static str) -> Flag {
    Flag::written(name, COMMENT)
}

/// Returns the comment that `word`, the value of `flag`, names by its id: the one reader of a comment that a line names.
///
/// # Errors
///
/// As [`id_of`] says.
pub(crate) fn comment_of(flag: &'static str, word: &str) -> Result<CommentId, Unread> {
    id_of(flag, word, COMMENT)
}

/// The id of an ask on the card of a line.
const ASK: Written = an_id::<AskId>("as `card show` of the card gives it under `asks`");

/// `--ask`, the ask on the card of the line that a command settles or shows, by its id, as [`ask_of`] reads it.
pub(crate) const NAMING_AN_ASK: Flag = Flag::written("--ask", ASK).required();

/// Returns the ask that `word`, the value of `--ask`, names by its id.
///
/// # Errors
///
/// As [`id_of`] says.
pub(crate) fn ask_of(word: &str) -> Result<AskId, Unread> {
    id_of(NAMING_AN_ASK.name, word, ASK)
}

/// `--to`, whom words on a card or an ask are for, as [`addressee`] reads it, and which a line may leave out.
pub(crate) const ADDRESSED: Flag = Flag::one_of("--to", WHOM);

/// Whom words on a card or an ask may be for.
const WHOM: Choice = Choice {
    valid: || names(&ADDRESSEES),
};

/// Each addressee of the published language: those who are someone in particular, and then everyone on the card, whom a comment is for where its line leaves `--to` out too. The language gives no list of them, so a test holds this one to the addressees that its contract publishes.
const ADDRESSEES: [Addressee; 4] = [
    Addressee::Reporter,
    Addressee::Engineer,
    Addressee::DuplicateReporters,
    Addressee::Everyone,
];

/// Returns whom `word`, the value of `--to`, names.
///
/// # Errors
///
/// Why the form does not take a value that names none of them, which the program said before the leaf ran.
pub(crate) fn addressee(word: &str) -> Result<Addressee, Unread> {
    named(&ADDRESSEES, word).ok_or_else(|| WHOM.unread(ADDRESSED.name))
}

/// Returns whether what `given` gives `command` to put on the card, for `to`, is private: absent where the line leaves `--private` out.
///
/// # Errors
///
/// `usage`, with what to do about it, where the line gives `--private` and the words are for everyone on the card: the board refuses such words, and the line is refused before it is sent, in the words of its own flags. The fix names the reporter and the engineer, who are shown private words for them. Words for the reporters of the card's duplicates are taken as private too, but are shown to none of them for being so, so the fix leaves that addressee out.
pub(crate) fn private(
    command: &Command,
    given: &Given<'_>,
    to: Option<Addressee>,
) -> Result<Option<bool>, Box<Refused>> {
    if !given.alone.contains("--private") {
        return Ok(None);
    }
    match to {
        Some(Addressee::Reporter | Addressee::Engineer | Addressee::DuplicateReporters) => {
            Ok(Some(true))
        }
        Some(Addressee::Everyone) | None => Err(Refused::usage(
            "The line gives `--private` to words that are for everyone on the card.",
            &format!(
                "Give `{}` `--to` with whom the words are for, `reporter` or `engineer`, beside `--private`; or leave `--private` out.",
                command.words
            ),
        )),
    }
}

/// A flag whose value is a JSON list of objects, which [`objects`] reads, and what the refusal of any other value says of it.
pub(crate) struct ListOf {
    /// The flag.
    pub(crate) flag: &'static str,
    /// What the list is of, as the refusal says it: `the options of an ask`.
    pub(crate) what: &'static str,
    /// The fewest objects that the list holds.
    pub(crate) least: usize,
    /// What to do about a value that is no such list, with an example of one.
    pub(crate) fix: &'static str,
}

impl ListOf {
    /// Returns the refusal, `usage`, of a value of the flag that is no such list, or, where `unknown` names any, whose objects hold those fields, which no reader here knows, with what to do about it. It says nothing else of the value, which may hold a card's words.
    fn unread(&self, unknown: Vec<String>) -> Box<Refused> {
        let (flag, what) = (self.flag, self.what);
        let argument = ("argument", Value::from(flag));
        if unknown.is_empty() {
            let why = format!("This line gives `{flag}` a value that is no JSON list of {what}.");
            return Refused::usage(&why, self.fix).told([argument]);
        }
        let fields = unknown.join("`, `");
        let why = format!("This line gives `{flag}` what {what} do not hold: `{fields}`.");
        Refused::usage(&why, self.fix).told([argument, ("fields", Value::from(unknown))])
    }
}

/// Returns what the objects of the JSON list that `word`, the value of `list`'s flag, writes are, each read as a `T`, in their order, where they say all that it says.
///
/// It reads `word` twice. The first reading holds each member of the list to be an object, since a derived reader takes a list too, as its fields in their order. The second is `T`'s own, of the text and not of the first's objects, which keep the last value alone of a name that is written twice: `T`'s derived reader refuses a field given twice, so that neither of its two values is lost. It reads past a field that it does not know, as the published language does for the sake of a newer program, and so what it read, written again, is compared with what was given: a line is never sent as less than its caller wrote.
///
/// # Errors
///
/// `usage`, as [`ListOf::unread`] says it, where `word` writes no list, one of fewer objects than `list`'s fewest, or one that holds anything but objects that `T` reads; and, with the name of each, where an object holds a field that `T` does not know.
pub(crate) fn objects<T: DeserializeOwned + Serialize>(
    list: &ListOf,
    word: &str,
) -> Result<Vec<T>, Box<Refused>> {
    let given = serde_json::from_str::<Vec<Map<String, Value>>>(word).map(Value::from);
    let (Ok(given), Ok(objects)) = (given, serde_json::from_str::<Vec<T>>(word)) else {
        return Err(list.unread(Vec::new()));
    };
    let read = serde_json::to_value(&objects).unwrap_or_default();
    if objects.len() >= list.least && read == given {
        return Ok(objects);
    }
    Err(list.unread(fields_unread(&given, &read).into_iter().collect()))
}

/// Returns the name of each of `set`, the values of a set of the published language that lists none itself, in their order.
pub(crate) fn names<T: Serialize>(set: &[T]) -> Vec<String> {
    set.iter().filter_map(name).collect()
}

/// Returns the value of `set` that `word` names, as the published language writes it.
pub(crate) fn named<T: Copy + Serialize>(set: &[T], word: &str) -> Option<T> {
    let mut set = set.iter().copied();
    set.find(|value| name(value).as_deref() == Some(word))
}

/// Returns the name of `value`, as the published language writes it.
fn name<T: Serialize>(value: &T) -> Option<String> {
    match serde_json::to_value(value) {
        Ok(Value::String(name)) => Some(name),
        Ok(_) | Err(_) => None,
    }
}

/// `--expect`, the revision that a command expects its card at, which each command to one card takes.
pub(crate) const EXPECTED: Flag = Flag::written("--expect", REVISION);

/// A card's revision, as a word of a line, read as the endpoint reads it: [`wire::endpoints::revision`].
const REVISION: Written = Written {
    how: "a whole number from 1",
    reads: |word| wire::endpoints::revision(word).is_some(),
    found: Some("as `card show` of the card gives it under `revision`"),
};

/// What to do about a key that `--key` gives and that is no key.
const KEY: &str =
    "Give `--key` a key that an earlier run printed, or leave it out to make a new one.";

/// Returns the key that `given`, the value of `--key`, names; else a new one that `keys` makes.
///
/// # Errors
///
/// The refusal of a value of `--key` that is no key, `bad_key`, with what to do about it.
pub(crate) fn key(given: Option<&str>, keys: &dyn Keys) -> Result<CommandKey, Box<Refused>> {
    match given {
        Some(given) => given.parse().map_err(refusing(KEY)),
        None => keys.fresh(),
    }
}

/// Returns the revision of the card that `given`, the value of `--expect`, names, where it is given.
///
/// # Errors
///
/// Why the form does not take a value that is no revision, which the program said before the leaf ran.
fn expect(given: Option<&str>) -> Result<Option<NonZeroU32>, Unread> {
    let Some(given) = given else {
        return Ok(None);
    };
    wire::endpoints::revision(given)
        .map(Some)
        .ok_or_else(|| REVISION.unread(EXPECTED.name))
}

/// Why a command to one card was refused before any call.
pub(crate) enum Unsent {
    /// The line's form does not take a value, as an id that is none, which the program said before the leaf ran.
    Unread(Unread),
    /// The leaf does not take a value, as an empty name, by a refusal that says what to do about it.
    Refused(Box<Refused>),
}

impl From<Unread> for Unsent {
    fn from(unread: Unread) -> Self {
        Self::Unread(unread)
    }
}

impl From<Box<Refused>> for Unsent {
    fn from(refused: Box<Refused>) -> Self {
        Self::Refused(refused)
    }
}

/// A command to one card, the first word by place of its line, as its leaf hands it over, but for what the leaf makes once the run has its key, [`Made`]. A leaf says nothing here of its card or of what is printed: the command's form does.
pub(crate) struct Sending<'a> {
    /// The leaf's entry of the list, whose form takes the card first by place, by its id or its key, and `--expect` and `--key`.
    pub(crate) entry: &'a Command,
    /// What the form read of the line.
    pub(crate) given: &'a Given<'a>,
}

/// What a leaf makes of its words once the run has its key.
pub(crate) struct Made {
    /// The command to send.
    pub(crate) command: wire::board::Command,
    /// Each id that the leaf made from the key, under the name that it is printed by; none where the command makes nothing.
    pub(crate) ids: Vec<(&'static str, Value)>,
}

impl Sending<'_> {
    /// Sends by one call the command that `make` makes with the run's key, which `--key` gives or the program makes, to the card of the line at the revision of `--expect`, where the line gives one, and answers what it wrote, or the refusal whole. It prints the arguments of the line as [`Command::args`] gives them, the run's key among them and the revision as its number, and the ids made; and offers `card show` of the card, or, once refused, what [`called`] says, the line as [`Command::again`] writes it, under the run's key, among it. A line whose key does not read, or whose own words its leaf does not take, in that order, is refused before any call, and prints its arguments as [`Command::args`] gives them too, and no key or id that the run would have made; it offers `describe` alone.
    pub(crate) fn sent(
        self,
        program: &Program<'_>,
        make: impl FnOnce(&CommandKey) -> Result<Made, Unsent>,
    ) -> Envelope<Read<Committed>> {
        let Self { entry, given } = self;
        let Some(&card) = given.places.first() else {
            return misread(entry, &Unread::Places(given.places.len()));
        };
        let read = key(given.value("--key"), program.keys)
            .map_err(Unsent::from)
            .and_then(|key| {
                let built = make(&key)?;
                Ok((key, built, expect(given.value("--expect"))?))
            });
        let (key, Made { command, ids }, expect) = match read {
            Ok(read) => read,
            Err(Unsent::Unread(unread)) => return misread(entry, &unread),
            Err(Unsent::Refused(refused)) => {
                return refused.envelope(entry, entry.args(given), None);
            }
        };
        let given = given.clone().with("--key", key.as_str());
        let mut args = entry.args(&given);
        args.extend(ids.into_iter().map(|(name, id)| (name.to_owned(), id)));
        if let Some(expect) = expect {
            args.insert("expect".to_owned(), Value::from(expect.get()));
        }
        let sent = Client::new(program.transport).send(card, &command, &key, expect);
        let next = vec![show(card)];
        let again = entry.again(&given);
        called(program, entry, card, sent, args, next, again)
    }
}

/// The codes of the refusals whose fix sends the caller to the card, to read what it holds or how it stands before it sends anything more: no repeat mends one of them. The server's fix of each names the card view, and no other code's does, which the program's test of what it offers holds.
const LOOKS: &[Code] = &[
    Code::Stale,
    Code::Duplicate,
    Code::NoComment,
    Code::NoAsk,
    Code::NoLink,
    Code::NoTag,
    Code::AlreadySettled,
    Code::Held,
    Code::BeforeAcceptance,
    Code::NoSuchMove,
];

/// The codes that send a turn to its card beside [`LOOKS`], as the fix that the server gives a turn says, where a person's fix says another thing; and `no_turn`, whose line names another card than the turn's, or its own by its key.
const LOOKS_OF_A_TURN: &[Code] = &[
    Code::NoCard,
    Code::NoCheck,
    Code::BadRef,
    Code::NoBrief,
    Code::NoTurn,
];

/// Returns the id of the card of the turn that runs the line; none where no turn does. It is the one card that a turn reads, so what a turn is offered names no other.
pub(crate) fn of_the_turn(program: &Program<'_>) -> Option<String> {
    let attempt = program.transport.attempt()?;
    Some(attempt.card.to_string())
}

/// Returns the envelope of `command`, which ran with `args` and called the server of `program` for `card`, named by its id or its key, as the server answered it: `result`, with `next`; or the refusal whole, as the server wrote it, with `card show` of the card and then `describe` after it where its code is one of [`LOOKS`], and else with what [`offered`] offers, `again`, the same line, among it. Where a turn runs the line, the card shown is the turn's own, for a code of [`LOOKS_OF_A_TURN`] too. A refusal made before any call is a part's, which [`Refused::envelope`](crate::Refused::envelope) answers, or one of [`Unsent`].
pub(crate) fn called<R>(
    program: &Program<'_>,
    command: &Command,
    card: &str,
    result: Result<R, Box<Stop>>,
    args: Map<String, Value>,
    next: Vec<NextAction>,
    again: NextAction,
) -> Envelope<R> {
    let line = command.line();
    match result {
        Ok(result) => Envelope::answered(&line, result, next).with_args(args),
        Err(stop) => {
            let Stop { refusal, fix } = *stop;
            let own = of_the_turn(program);
            let more = own.as_ref().map_or(&[][..], |_| LOOKS_OF_A_TURN);
            let mut looks = LOOKS.iter().chain(more);
            let next = if looks.any(|code| refusal.code() == *code) {
                vec![show(own.as_deref().unwrap_or(card)), describe()]
            } else {
                offered(&refusal, Some(again))
            };
            Envelope::passed(&line, refusal, fix, next).with_args(args)
        }
    }
}

/// Returns the id of the card that `named`, the value of `--card` of a line that reads a list, names, where it is given: the id itself, or, for a key, the id of the card that `client` reads by it, since the endpoint of a list takes an id alone.
///
/// # Errors
///
/// As [`Client::card`].
pub(crate) fn by_id(client: &Client<'_>, named: Option<&str>) -> Result<Option<CardId>, Box<Stop>> {
    let Some(named) = named else {
        return Ok(None);
    };
    if let Ok(id) = named.parse() {
        return Ok(Some(id));
    }
    client.card(named).map(|card| Some(card.value.id))
}

/// Returns `card show` of `card`, as a next action.
pub(crate) fn show(card: &str) -> NextAction {
    NextAction::literal(&CARD_SHOW.with(&[card]), CARD_SHOW.says)
}

/// Returns `card move` of `card` to a role that its caller chooses among the roles, as a next action.
pub(crate) fn moving(card: &str) -> NextAction {
    let role = Param {
        choices: Some(roles()),
        description: Some("The role to move the card to.".to_owned()),
        ..Param::default()
    };
    NextAction {
        params: Some(BTreeMap::from([("role".to_owned(), role)])),
        ..NextAction::literal(
            &format!("{} <role>", CARD_MOVE.with(&[card])),
            CARD_MOVE.says,
        )
    }
}

/// Returns `card link` of `card` to a pull request, by its address, as a next action.
pub(crate) fn linking(card: &str) -> NextAction {
    let address = Param {
        description: Some("The pull request's address, written `owner/name#number`.".to_owned()),
        ..Param::default()
    };
    let line = CARD_LINK.with(&[card, "--kind", "pull", "--address"]);
    NextAction {
        params: Some(BTreeMap::from([("address".to_owned(), address)])),
        ..NextAction::literal(&format!("{line} <address>"), CARD_LINK.says)
    }
}

/// Returns each role's name, as the published language writes it, in the order of the board's columns.
pub(crate) fn roles() -> Vec<String> {
    Role::ALL
        .iter()
        .map(|role| role.name().to_owned())
        .collect()
}

#[cfg(test)]
mod tests;
