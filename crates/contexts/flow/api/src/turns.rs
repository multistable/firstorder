// SPDX-License-Identifier: Apache-2.0
//! The endpoint of a turn host: the read of the work order of the attempt that it runs, by that attempt's own token.
//!
//! A request is read in the one order that `firstorder_http` states for every endpoint that a token guards. It takes an attempt's token and no other, of which the program keeps nothing: the token's text says whose it is, and its signature that the program said so, before any store is asked; and the card and the turn that the path names must be those of its attempt, in the text that the claim writes. Then the store's time says whether the token has ended, which is all that a store says of the token; and only then is the attempt asked for, in the unit that answers. So whoever asks of a turn that is not their token's is told that alone, whatever there is of that turn. A body is never read, since the endpoint takes none.

use axum::Router;
use axum::extract::Request;
use axum::http::{HeaderMap, Method, Uri};
use axum::response::Response;
use firstorder_http::{Asked, ELSEWHERE, Stop, answered, bug, ended, endpoint, shown};
use flow_application::{
    Failure, NoAttempt, NoBearer, NotLive, SignedAttempt, TurnCalls, attempt_of,
};
use wire::access::{OrganisationId, Signatures};
use wire::endpoints::ORDER_AT;
use wire::{Code, Refusal};

/// The texts by which a path names an organisation, a card of its, and a turn of that card.
type OfTurn = (String, String, String);

/// Returns the endpoint of a turn host alone, with no answer of its own to any other path. `signatures` knows the attempt tokens that the program signed. `hosts` gives what one organisation's turn hosts ask: each request asks it once at most, for the organisation that its token is of, and drops what it gave as it ends, so giving them must ask the database nothing.
pub fn turn_endpoints<C, M, S>(signatures: S, hosts: M) -> Router
where
    C: TurnCalls + 'static,
    M: Fn(&OrganisationId) -> C + Clone + Send + Sync + 'static,
    S: Signatures + Clone + 'static,
{
    endpoint(
        ORDER_AT,
        |_| "order",
        unread,
        move |asked, named, request| {
            ended(
                asked.clone(),
                ordered(asked, named, request, signatures, hosts),
            )
        },
    )
}

/// Returns the answer to what was `asked`: the work order of an attempt of the turn that the path of `request` names, by `named`, on what `hosts` gives for the organisation of its token, which `signatures` knows.
async fn ordered<C: TurnCalls>(
    asked: Asked,
    named: OfTurn,
    request: Request,
    signatures: impl Signatures,
    hosts: impl Fn(&OrganisationId) -> C,
) -> Result<Response, Stop> {
    let signed = signed(&named, request.headers(), &signatures)?;
    let hosts = hosts(signed.organisation());
    let lasting = hosts.lasting(signed).await;
    let bearer = lasting
        .map_err(|failure| undone(&failure))?
        .map_err(unproven)?;
    let order = hosts.order(&bearer).await;
    let order = order
        .map_err(|failure| undone(&failure))?
        .map_err(not_live)?;
    answered(&asked, order)
}

/// Returns what the attempt token that `headers` show says, once the organisation that a path names, by the first of `named`, is its own, `signatures` knows it, and the card and the turn that the path names, by the two others, are its attempt's. It asks no store.
///
/// # Errors
///
/// What [`unproven`] refuses, where they show no such token; and `no_turn` where the path names another turn, or writes its card or its turn in any other text than the claim does.
fn signed(
    (organisation, card, turn): &OfTurn,
    headers: &HeaderMap,
    signatures: &impl Signatures,
) -> Result<SignedAttempt, Stop> {
    let signed = attempt_of(organisation, shown(headers), signatures).map_err(unproven)?;
    let own = signed.attempt_ref();
    // Each has one text here, the one that the claim writes, and is compared as that and never read: a card's id is read in more forms than one, and a turn is its number with no sign and no zero before it.
    if *card != own.card.to_string() || *turn != own.turn.to_string() {
        return Err(no_turn());
    }
    Ok(signed)
}

/// Answers a request of `method` to `uri`, whose path the endpoint of a turn host holds, and whose `{org}`, `{card}` or `{turn}` is no text once its percent-encoding is read: `bad_request`, before anything else is read.
fn unread(method: &Method, uri: &Uri) -> Response {
    firstorder_http::unread(
        method,
        uri,
        "an `{org}`, a `{card}` or a `{turn}`",
        &format!(
            "Name the organisation and the card each by its id, and the turn by its number, as `{ORDER_AT}` takes them."
        ),
    )
}

/// The refusal of a turn host's request whose store failed as `failure`, as the end of its token was judged or as its attempt was asked for: `busy` for a failure that may pass, in words that are true of both, and `bug` for any other, by its code alone. It is for a request that writes nothing. One that writes needs the words of flow's `failed` for what goes wrong once its unit is finished, since what it asked may have been kept then.
fn undone(failure: &Failure) -> Stop {
    if failure.may_pass() {
        return Stop::new(
            Code::Busy,
            "The store did not answer in time, or the connection to it went, before it said that the token lasts and its attempt is live, so nothing that the request asks was done.",
            "Make the same request again once the store answers.",
        );
    }
    bug(failure.code())
}

/// The refusal of a request that shows no live attempt token, for the reason `none`, in access's words, with a fix for whoever runs the turn host.
fn unproven(none: NoAttempt) -> Stop {
    let none = NoBearer::from(none);
    let fix = match none {
        NoBearer::Unknown => {
            "Send the request with the token that the attempt's claim handed, whose text begins with `fo_attempt_`."
        }
        NoBearer::Elsewhere => ELSEWHERE,
        NoBearer::Ended => "End what runs the attempt: no request gives it another token yet.",
    };
    Stop::of(none.refusal(), fix)
}

/// The refusal of a request whose address is of another turn than its token's. It says no more, so that nothing is told of the turn that the address names.
fn no_turn() -> Stop {
    Stop::new(
        Code::NoTurn,
        "The address is of another turn than the one whose attempt the request's token is of.",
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
