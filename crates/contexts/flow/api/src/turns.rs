// SPDX-License-Identifier: Apache-2.0
//! The three endpoints of a turn host, each asked by the token of the attempt that it runs: the read of the card that the attempt's turn works on; its report of how its turn goes, whose answer says whether the attempt goes on; and the attempt's end.
//!
//! A request is read in the one order that `firstorder_http` states for every endpoint that a credential opens. It takes an attempt's token and no other, of which the program keeps nothing: the token's text says whose it is, and its signature that the program said so, before any store is asked; and the card and the turn that the path names must be those of its attempt, in the text that the claim writes. Then the store's time says whether the token has ended, which is all that a store says of the token; and only then is the attempt asked for: by a report and an end in the unit that keeps them, and by the read of a card after the card was read, in a unit that does nothing else. So whoever asks of a turn that is not their token's is told that alone, whatever there is of that turn. The body of a report and of an end is read once the token was seen to last, and before the attempt is asked for; the read of a card takes none, and reads none.
//!
//! A card is told while the attempt is live, and refused from then on. A report and an end are taken once it is not live too, since they are how the program hears that what it asked to go went. Whatever the three answer, a refusal too, is written with no hidden text, by [`telling`].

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
    Failure, NoAttempt, NoBearer, NotLive, SignedAttempt, TurnCalls, Unhidden, Untold, attempt_of,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use wire::access::{OrganisationId, Signatures};
use wire::endpoints::{Address, END_AT, LIMIT, REPORT_AT, TURN_CARD_AT};
use wire::{Code, Refusal};

use crate::http::{failed, read_by};

/// What a turn host asks, each of which has an endpoint.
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
    /// Everything that a turn host asks.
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
    let given = (signatures, hosts, public);
    let endpoints = Act::ALL.into_iter().fold(Router::new(), |router, act| {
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

/// Returns `answer`, what an endpoint of a turn host answers, a result or a refusal, with no hidden text in any text of it. Every answer to a turn host passes here, so that none is told a text as it was given.
async fn telling(answer: Response) -> Response {
    let (head, said) = answer.into_parts();
    // Each answer is JSON that this program wrote whole. One that is none, as that of a method that no endpoint takes, says nothing, and is answered so.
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
    let shown = shown(&head.headers, public.as_ref())?.token();
    let signed = signed(&named, shown, &signatures)?;
    let hosts = hosts(signed.organisation());
    let lasting = hosts.lasting(signed).await;
    let bearer = lasting
        .map_err(|failure| undone(&failure))?
        .map_err(unproven)?;
    match act {
        Act::Card => {
            let card = hosts.card(&bearer).await;
            let card = card.map_err(|failure| undone(&failure))?.map_err(untold)?;
            answered(&asked, card)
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

/// Answers a request of `method` to `uri`, whose path one of the endpoints of a turn host holds, and whose `{org}`, `{card}` or `{turn}` is no text once its percent-encoding is read: `bad_request`, before anything else is read.
fn unread(method: &Method, uri: &Uri) -> Response {
    firstorder_http::unread(
        method,
        uri,
        "an `{org}`, a `{card}` or a `{turn}`",
        &format!(
            "Name the organisation and the card each by its id, and the turn by its number, as `{TURN_CARD_AT}`, `{REPORT_AT}` and `{END_AT}` take them."
        ),
    )
}

/// The refusal of a turn host's request whose store failed as `failure`, as the end of its token was judged or as its attempt was asked for: `busy` for a failure that may pass, in words that are true of both, and `bug` for any other, by its code alone. It is for what writes nothing: the judging of a token's end, and the read of a card. A report or an end that failed may have been kept, and is refused by [`failed`].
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

/// The refusal of a turn that is not told its card, for the reason `why`: that its attempt is not live, before anything else; or what the board refused, in the board's words, where a failure of a store's is answered as [`bug`] says.
fn untold(why: Untold) -> Stop {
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
    let fix = if code == Code::Busy {
        AGAIN
    } else if code == Code::NewerCard {
        "Ask again once the server runs a program as new as the one that wrote what the refusal names."
    } else {
        REPORT
    };
    Stop::of(*refusal, fix)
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
