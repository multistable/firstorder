// SPDX-License-Identifier: Apache-2.0
//! The four endpoints of a turn host, each asked by the token of the attempt that it runs: the read of the card that the attempt's turn works on; the board's commands, as the turn sends them, in the file `commands`; its report of how its turn goes, whose answer says whether the attempt goes on; and the attempt's end.
//!
//! A request is read in the one order that `firstorder_http` states for every endpoint that a credential opens. It takes an attempt's token and no other, of which the program keeps nothing: the token's text says whose it is, and its signature that the program said so, before any store is asked; and the card and the turn that the path names must be those of its attempt, in the text that the claim writes. Then the store's time says whether the token has ended, which is all that a store says of the token; and only then is the attempt asked for: by a report and an end in the unit that keeps them, by the read of a card after the card was read, in a unit that does nothing else, and by a command in such a unit before the board is sent it. So whoever asks of a turn that is not their token's is told that alone, whatever there is of that turn. The body of a report, of an end and of a command is read once the token was seen to last, and before the attempt is asked for; the read of a card takes none, and reads none.
//!
//! A card is told, and a command taken, while the attempt is live, and refused from then on. A report and an end are taken once it is not live too, since they are how the program hears that what it asked to go went. Whatever the four answer, a refusal too, is written with no hidden text, by [`telling`].

mod commands;
mod fixes;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::{HeaderMap, Method, Uri};
use axum::middleware::map_response;
use axum::response::Response;
use firstorder_http::{
    Asked, ELSEWHERE, PublicAddress, REPORT, Stop, answered, body, bug, ended, endpoint, shown,
};
use flow_application::{
    AttemptBearer, Failure, NoAttempt, NoBearer, NotLive, SignedAttempt, TurnCalls, Unhidden,
    Untold, attempt_of,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use wire::access::{OrganisationId, Signatures};
use wire::endpoints::{Address, END_AT, LIMIT, REPORT_AT, TURN_CARD_AT, TURN_COMMAND_AT};
use wire::{Code, Open, Refusal};

use crate::http::{failed, read_by};

pub use fixes::turns_fix;

/// What a turn host asks for itself, each of which has an endpoint: all but the commands that its turn sends.
#[derive(Clone, Copy)]
enum Act {
    /// `card`.
    Card,
    /// `report`.
    Report,
    /// `end`.
    End,
}

impl Act {
    /// Everything that a turn host asks for itself.
    const ALL: [Self; 3] = [Self::Card, Self::Report, Self::End];

    /// Returns its name, which its answer's envelope says.
    const fn name(self) -> &'static str {
        match self {
            Self::Card => "card",
            Self::Report => "report",
            Self::End => "end",
        }
    }

    /// Returns where its endpoint is mounted.
    const fn address(self) -> Address {
        match self {
            Self::Card => TURN_CARD_AT,
            Self::Report => REPORT_AT,
            Self::End => END_AT,
        }
    }
}

/// The texts by which a path names an organisation, a card of its, and a turn of that card.
type OfTurn = (String, String, String);

/// Returns the endpoints of a turn host alone, with no answer of their own to any other path. `signatures` knows the attempt tokens that the program signed. `hosts` gives what one organisation's turn hosts ask: each request asks it once at most, for the organisation that its token is of, and drops what it gave as it ends, so giving them must ask the database nothing. `public` is the address at which people's browsers reach the program, or none where nobody signs in to it from one: no browser's sign-in opens one of these, and a request that shows one beside a token is refused here as everywhere.
pub fn turn_endpoints<C, M, S>(signatures: S, hosts: M, public: Option<PublicAddress>) -> Router
where
    C: TurnCalls + 'static,
    M: Fn(&OrganisationId) -> C + Clone + Send + Sync + 'static,
    S: Signatures + Clone + 'static,
{
    let given = (signatures.clone(), hosts.clone(), public.clone());
    let commands = commands::commands(signatures, hosts, public);
    let endpoints = Act::ALL.into_iter().fold(commands, |router, act| {
        let (signatures, hosts, public) = given.clone();
        router.merge(endpoint(
            act.address(),
            move |_| act.name(),
            unread,
            move |asked, named, request| {
                let of = asked.clone();
                let taken = taken(act, of, named, request, signatures, hosts, public);
                ended(asked, taken)
            },
        ))
    });
    endpoints.route_layer(map_response(telling))
}

/// Returns `answer`, what an endpoint of a turn host answers, a result or a refusal, with no hidden text in any text of it. Whatever an endpoint of theirs answers passes here, a refusal too, so that no text that somebody gave is told as it was given. A method that no endpoint takes, at an address of theirs, is answered by none of them: it passes by, with a body that says nothing.
async fn telling(answer: Response) -> Response {
    let (head, said) = answer.into_parts();
    // Each answer is JSON that this program wrote whole. One that is none says nothing, and is answered so.
    let said = to_bytes(said, usize::MAX).await.unwrap_or_default();
    let said = serde_json::from_slice::<Value>(&said)
        .and_then(|said| serde_json::to_vec(&Unhidden(said)))
        .unwrap_or_default();
    Response::from_parts(head, Body::from(said))
}

/// Takes `request`, which asks `act` for an attempt of the turn that its path names, by `named`, on what `hosts` gives for the organisation of its token, which `signatures` knows, and returns the answer to what was `asked`. `public` is as [`turn_endpoints`] says.
async fn taken<C: TurnCalls>(
    act: Act,
    asked: Asked,
    named: OfTurn,
    request: Request,
    signatures: impl Signatures,
    hosts: impl Fn(&OrganisationId) -> C,
    public: Option<PublicAddress>,
) -> Result<Response, Stop> {
    let (head, sent) = request.into_parts();
    let entered = entered(&named, &head.headers, &signatures, hosts, public.as_ref());
    let (hosts, bearer) = entered.await?;
    match act {
        Act::Card => {
            let card = hosts.card(&bearer).await;
            let card = card.map_err(|failure| undone(&failure))?;
            answered(&asked, card.map_err(|why| untold(why, unread_card))?)
        }
        Act::Report => {
            let report = told(&asked, &head.headers, sent).await?;
            let answer = hosts.report(&bearer, report).await;
            answered(&asked, answer.map_err(|failure| failed(&failure))?)
        }
        Act::End => {
            let end = told(&asked, &head.headers, sent).await?;
            let answer = hosts.end(&bearer, &end).await;
            answered(&asked, answer.map_err(|failure| failed(&failure))?)
        }
    }
}

/// Returns what `hosts` gives for the organisation of the attempt token that `headers` show, and whom that token is of, once its text and its signature, which `signatures` knows, say an attempt of the turn that a path names, by `named`, and it lasts at the store's time. `public` is as [`turn_endpoints`] says: a browser's sign-in is as nothing here.
///
/// # Errors
///
/// What [`shown`] refuses, `bad_request` where the headers show two credentials, and what [`signed`] does, each with no store asked; what [`unproven`] does of a token that has ended; and what [`undone`] does, where the store did not say its time.
async fn entered<C: TurnCalls>(
    named: &OfTurn,
    headers: &HeaderMap,
    signatures: &impl Signatures,
    hosts: impl Fn(&OrganisationId) -> C,
    public: Option<&PublicAddress>,
) -> Result<(C, AttemptBearer), Stop> {
    let shown = shown(headers, public)?.token();
    let signed = signed(named, shown, signatures)?;
    let hosts = hosts(signed.organisation());
    let lasting = hosts.lasting(signed).await;
    let bearer = lasting
        .map_err(|failure| undone(&failure))?
        .map_err(unproven)?;
    Ok((hosts, bearer))
}

/// Reads `sent`, the body that `headers` came with, whole, as what a turn host tells the program by what was `asked`.
///
/// # Errors
///
/// `bad_request` where the body is past its limit, is no JSON or is not what the request takes, and `holds_nul` where a text of it holds a NUL character.
async fn told<T: DeserializeOwned>(
    asked: &Asked,
    headers: &HeaderMap,
    sent: Body,
) -> Result<T, Stop> {
    let body = body(headers, sent, LIMIT).await?;
    read_by(
        asked,
        &body,
        "Send the request's fields as JSON, as the contract of a turn host states them.",
    )
}

/// Returns what the attempt token that a request shows, as `shown`, says, once the organisation that a path names, by the first of `named`, is its own, `signatures` knows it, and the card and the turn that the path names, by the two others, are its attempt's. It asks no store.
///
/// # Errors
///
/// What [`unproven`] refuses, where it is no such token; and what [`no_turn`] refuses, where the path does not name that turn.
fn signed(
    (organisation, card, turn): &OfTurn,
    shown: Option<&str>,
    signatures: &impl Signatures,
) -> Result<SignedAttempt, Stop> {
    let signed = attempt_of(organisation, shown, signatures).map_err(unproven)?;
    let own = signed.attempt_ref();
    // Each has one text here, the one that the claim writes, and is compared as that and never read: a card's id is read in more forms than one, and a turn is its number with no sign and no zero before it.
    if *card != own.card.to_string() || *turn != own.turn.to_string() {
        return Err(no_turn());
    }
    Ok(signed)
}

/// Answers a request of `method` to `uri`, whose path one of the endpoints of a turn host holds, and whose `{org}`, `{card}`, `{turn}` or `{command}` is no text once its percent-encoding is read: `bad_request`, before anything else is read.
fn unread(method: &Method, uri: &Uri) -> Response {
    firstorder_http::unread(
        method,
        uri,
        "an `{org}`, a `{card}`, a `{turn}` or a `{command}`",
        &format!(
            "Name the organisation and the card each by its id, the turn by its number, and a command by its name, as `{TURN_CARD_AT}`, `{TURN_COMMAND_AT}`, `{REPORT_AT}` and `{END_AT}` take them."
        ),
    )
}

/// The refusal of a turn host's request whose store failed as `failure`, as the end of its token was judged or as its attempt was asked for: `busy` for a failure that may pass, in words that are true of both, and `bug` for any other, by its code alone. It is for what wrote nothing yet: the judging of a token's end, the read of a card, and a command that did not reach the board. A report or an end that failed may have been kept, and is refused by [`failed`].
fn undone(failure: &Failure) -> Stop {
    if failure.may_pass() {
        return Stop::new(
            Code::Busy,
            "The store did not answer in time, or the connection to it went, before it said that the token lasts and its attempt is live, so nothing that the request asks was done.",
            AGAIN,
        );
    }
    bug(failure.code())
}

/// What to do about a request that read nothing, since a store was busy.
const AGAIN: &str = "Make the same request again once the store answers.";

/// The refusal of a turn that is not told its card, or of a command that it sent, for the reason `why`: that its attempt is not live, before anything else; or what the board refused, in the board's words and with what `fix` says to do about its code, where a failure of a store's is answered as [`bug`] says.
fn untold(why: Untold, fix: impl Fn(&Open<Code>) -> &'static str) -> Stop {
    let refusal = match why {
        Untold::NotLive(why) => return not_live(why),
        Untold::Refused(refusal) => refusal,
    };
    let code = refusal.code();
    if code == Code::Bug
        && let Some(failure) = refusal.reason()
    {
        return bug(failure);
    }
    Stop::of(*refusal, fix(&code))
}

/// Returns what to do about a refusal of `code` that the read of a turn's card meets.
fn unread_card(code: &Open<Code>) -> &'static str {
    if *code == Code::Busy {
        AGAIN
    } else if *code == Code::NewerCard {
        "Ask again once the server runs a program as new as the one that wrote what the refusal names."
    } else {
        REPORT
    }
}

/// The refusal of a request that shows no live attempt token, for the reason `none`, in access's words, with a fix for whoever runs the turn host.
fn unproven(none: NoAttempt) -> Stop {
    let none = NoBearer::from(none);
    let fix = match none {
        NoBearer::Unknown => {
            "Send the request with the token that the attempt's claim handed, whose text begins with `fo_attempt_`."
        }
        NoBearer::Elsewhere => ELSEWHERE,
        NoBearer::Ended => {
            "End what runs the attempt: the answer to a report gives another token only before the one that it shows has ended."
        }
    };
    Stop::of(none.refusal(), fix)
}

/// The refusal of a request whose address does not name the turn of its token's attempt in the text that the claim writes: it names another turn, or writes the card or the turn in any other text. It says no more, so that nothing is told of the turn that the address names.
fn no_turn() -> Stop {
    Stop::new(
        Code::NoTurn,
        "The address is of another turn than the one whose attempt the request's token is of, or writes that turn's card or its number in another text than the attempt's claim gave.",
        "Name in the address the turn whose attempt the token is of: its card by the card's id, and the turn by its number, both as the attempt's claim gave them.",
    )
}

/// The refusal of a request for an attempt that is not live, for the reason `why`, which its `reason` names.
fn not_live(why: NotLive) -> Stop {
    let (reason, message) = match why {
        NotLive::Gone => (
            "gone",
            "The attempt that the request's token is of is gone.",
        ),
        NotLive::Stopped => (
            "stopped",
            "The attempt that the request's token is of was stopped.",
        ),
        NotLive::Lapsed => (
            "lapsed",
            "The claim of the attempt that the request's token is of lapsed.",
        ),
    };
    Stop::of(
        Refusal::new(Code::NotLive, message).with_reason(reason),
        "End what runs the attempt: an attempt that is no longer live never is again.",
    )
}
