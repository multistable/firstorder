// SPDX-License-Identifier: Apache-2.0
//! The board's endpoints over HTTP, mounted where `wire::endpoints` declares them: a card created, a command sent to a card, a card read, by its id or its key, a page of the open cards listed, or of the asks that wait on them, a page of the feed read, an organisation's settings read, its boards read, a page of them or one, its tags and its repositories read alike, and the policy in force read whole.
//!
//! Each endpoint is one organisation's, the one that its path names as `{org}`, and answers on stores made for that organisation and for that request alone, so that nothing of one organisation is kept for the next request.
//!
//! Each request is read in the one order that `firstorder_http` states for every endpoint that a credential opens, and answered as it says, while whoever mounts the endpoints answers a path or a method that none of them holds. The credential is a laptop's token, an automation's, or the sign-in of a person's browser, and no other, held to the organisation that the path names before any store is made or asked, and then read, before the board is touched. Once the request is read whole, the policy in force is, from the store for that request alone, and who the caller is under it; and last comes the board's use case. Each answers the envelope, but the feed, whose page is lines; a refusal has the fix of its code at that endpoint, never an answer in another's words. A request's work runs to its end, so that a caller that goes before its answer leaves nothing half done: the same request sent again under its key is answered as the first was kept.
//!
//! Nothing here writes a line to either stream: the one line of a request that the program failed is `firstorder_http`'s, and no header's value and no body is printed, at any level.

mod answer;
mod feed;
mod listed;
mod mounted;
mod objects;
mod pausing;
mod policy;
mod read;

use axum::Router;
use axum::extract::Request;
use axum::response::Response;
use board_application::{Addressed, Sent, Store, access, card_addressed, commit, view};
use firstorder_http::{Asked, PublicAddress, answered, body};
use wire::access::OrganisationId;
use wire::board::Command;
use wire::endpoints::{CARD_AT, COMMAND_AT, CREATE_AT, LIMIT, commands};
use wire::{Code, Refusal};

pub use crate::answer::fix;
use crate::answer::{A_PERSON, Stop};
use crate::mounted::{Parts, entered, mounted};
use crate::read::{expected, key};

/// The stores of one organisation, which one request asks: the board's store and access's store, both bound to it, and of one sort of unit, so that access's reads the grants in the unit of a command.
pub struct Stores<S, A> {
    /// The board's store.
    pub board: S,
    /// Access's store.
    pub access: A,
}

/// Returns the board's endpoints, those that `wire::endpoints` names of the cards, of the asks, of the feed, of the settings, of the boards, of the tags, of the repositories and of the policy, and no answer to any other path or method, which is for whoever mounts them to give. `stores` makes an organisation's stores: each request calls it once at most, for the organisation that its path and its credential both name, and drops what it made as it ends, so making them must ask the database nothing. `public` is the address at which people's browsers reach the program, or none where nobody signs in to it from one, and then a browser's sign-in opens none of them.
pub fn endpoints<S, A, M>(stores: M, public: Option<PublicAddress>) -> Router
where
    S: Store + Send + Sync + 'static,
    A: access::SignIns<Unit = S::Unit> + Send + Sync + 'static,
    M: Fn(&OrganisationId) -> Stores<S, A> + Clone + Send + Sync + 'static,
{
    let parts = Parts { stores, public };
    let (creating, sending, reading) = (parts.clone(), parts.clone(), parts.clone());
    Router::new()
        .merge(mounted(
            CREATE_AT,
            |_| "create",
            move |asked, org, request| created(creating, asked, org, request),
        ))
        .merge(mounted(
            COMMAND_AT,
            |named: &OfCommand| &named.2,
            move |asked, named, request| sent(sending, asked, named, request),
        ))
        .merge(mounted(
            CARD_AT,
            |_| "card",
            move |asked, named, request| shown(reading, asked, named, request),
        ))
        .merge(listed::endpoints(parts.clone()))
        .merge(feed::endpoints(parts.clone()))
        .merge(objects::endpoints(parts.clone()))
        .merge(policy::endpoints(parts))
}

/// What the fix of an answer that is a person's own act says after [`A_PERSON`]: which asks an agent's session answers, which whoever sends another command has no use for.
const ASKS_ANSWERED: &str = "Of the asks on a card, an agent's session answers a `question` alone, where its person may: an acceptance, a sign-off and a trial's verdict are each a person's own act.";

/// The texts by which a path names an organisation, a card of its, and the command that is sent to the card.
type OfCommand = (String, String, String);

/// Creates, in the organisation that `org` names, the card that the arguments of `create` name, which are the body of `request`, and returns the answer to what was `asked`.
async fn created<S: Store, A: access::SignIns<Unit = S::Unit>>(
    parts: Parts<impl Fn(&OrganisationId) -> Stores<S, A>>,
    asked: Asked,
    org: String,
    request: Request,
) -> Result<Response, Stop> {
    let (head, args) = request.into_parts();
    let entered = entered(&parts, &asked, &org, &head.headers).await?;
    let key = key(&head.headers)?;
    let args = body(&head.headers, args, LIMIT).await?;
    let create = wire::endpoints::create(&args).map_err(|why| not_the_arguments(&asked, &why))?;
    let by = entered.judged().await?;
    let sent = Sent {
        card: &Addressed::Id(create.id),
        command: &Command::Create(create),
        key: &key,
        expect: None,
    };
    let committed = commit(&by.board, &by.access, &by.judging, &by.sender(), &sent).await?;
    Ok(answered(&asked, committed)?)
}

/// Sends the command that was `asked` to the card that the path names, by its id or its key, of the organisation that the path names, with the arguments that are the body of `request`, expecting the revision of the card that its query names, where it names one; and returns the answer.
async fn sent<S: Store, A: access::SignIns<Unit = S::Unit>>(
    parts: Parts<impl Fn(&OrganisationId) -> Stores<S, A>>,
    asked: Asked,
    (org, card, _): OfCommand,
    request: Request,
) -> Result<Response, Stop> {
    let (head, args) = request.into_parts();
    let entered = entered(&parts, &asked, &org, &head.headers).await?;
    let name = asked.command();
    if !commands().contains(&name) {
        return Err(unknown(name).into());
    }
    let key = key(&head.headers)?;
    let expect = expected(head.uri.query())?;
    let args = body(&head.headers, args, LIMIT).await?;
    let command =
        wire::endpoints::read(name, &args).map_err(|why| not_the_arguments(&asked, &why))?;
    let by = entered.judged().await?;
    let (board, access, sender) = (&by.board, &by.access, by.sender());
    let sent = Sent {
        card: &card_addressed(board, access, &by.judging, &sender, &card).await?,
        command: &command,
        key: &key,
        expect,
    };
    let committed = commit(board, access, &by.judging, &sender, &sent)
        .await
        .map_err(|refusal| stopped(&command, refusal))?;
    Ok(answered(&asked, committed)?)
}

/// Returns `refusal`, which `command` met, with its fix: that of an answer to an ask that only a person's own session may give, which [`ASKS_ANSWERED`] ends, and else the one that [`pausing::stopped`] gives.
fn stopped(command: &Command, refusal: Box<Refusal>) -> Stop {
    if let Command::Answer(_) = command
        && refusal.code() == Code::PersonOnly
    {
        let fix = format!("{A_PERSON} {ASKS_ANSWERED}");
        return firstorder_http::Stop::of(*refusal, &fix).into();
    }
    pausing::stopped(command, refusal)
}

/// Reads the card that the path names, by its id or its key, of the organisation that the path names, as its view, for a caller who may read it, and returns the answer to what was `asked`.
async fn shown<S: Store, A: access::SignIns<Unit = S::Unit>>(
    parts: Parts<impl Fn(&OrganisationId) -> Stores<S, A>>,
    asked: Asked,
    (org, card): (String, String),
    request: Request,
) -> Result<Response, Stop> {
    let (head, _) = request.into_parts();
    let entered = entered(&parts, &asked, &org, &head.headers).await?;
    let by = entered.judged().await?;
    let view = view(&by.board, &by.access, &by.judging, &by.sender(), &card).await?;
    Ok(answered(&asked, view)?)
}

/// The refusal of a command that this program does not know, with the commands that it knows.
fn unknown(name: &str) -> firstorder_http::Stop {
    firstorder_http::Stop::new(
        Code::BadRequest,
        &format!("This program knows no command `{name}` that `{COMMAND_AT}` sends."),
        &format!(
            "Send one of the commands `{}` to `{COMMAND_AT}`, or `create` to `{CREATE_AT}`.",
            commands().join("`, `")
        ),
    )
}

/// The refusal of a body that is not the arguments of the command that was `asked`, for the reason `why`.
fn not_the_arguments(asked: &Asked, why: &str) -> firstorder_http::Stop {
    let name = asked.command();
    firstorder_http::Stop::new(
        Code::BadRequest,
        &format!("The body is not the arguments of `{name}`: {why}."),
        &format!(
            "Send the arguments of `{name}` as JSON, as the contract `contracts/commands.json` states them."
        ),
    )
}
