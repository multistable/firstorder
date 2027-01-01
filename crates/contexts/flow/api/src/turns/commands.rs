// SPDX-License-Identifier: Apache-2.0
//! The endpoint by which a turn sends the board's commands, each by its name, under the token of its attempt. It holds no list of what a turn may send: it takes every command that the board has, and the one check that judges a person's answers a turn's.
//!
//! A request is read as every request of a turn host is, and then as a command to a card is: its command's name, its key, the revision that it expects, and its body. The card and the turn that its path names are its token's own, so that a command for another card is told that alone. Its work runs to its end though the turn host goes, as a person's does: sent again under its key, it is answered as it was kept.

use std::num::NonZeroU32;

use axum::Router;
use axum::extract::Request;
use axum::http::HeaderMap;
use axum::response::Response;
use firstorder_http::{Asked, Named, PublicAddress, Stop, answered, body, endpoint, whole};
use flow_application::{Acting, TurnCalls};
use wire::Code;
use wire::access::{OrganisationId, Signatures};
use wire::board::{Command, CommandKey};
use wire::endpoints::{EXPECT, KEY, LIMIT, TURN_COMMAND_AT, revision};

use super::fixes::{BAD_KEY, turns_fix};
use super::{entered, undone, unread, untold};

/// The texts by which a path names an organisation, a card of its, a turn of that card, and the command that the turn sends.
type OfCommand = (String, String, String, String);

/// Returns the endpoint alone, on what `signatures`, `hosts` and `public` are to [`turn_endpoints`](super::turn_endpoints).
pub(super) fn commands<C, M, S>(signatures: S, hosts: M, public: Option<PublicAddress>) -> Router
where
    C: TurnCalls + 'static,
    M: Fn(&OrganisationId) -> C + Clone + Send + Sync + 'static,
    S: Signatures + Clone + 'static,
{
    endpoint(
        TURN_COMMAND_AT,
        |named: &OfCommand| &named.3,
        unread,
        move |asked, named, request| {
            whole(
                asked.clone(),
                sent(asked, named, request, signatures, hosts, public),
            )
        },
    )
}

/// Sends the command that was `asked`, with the arguments that are the body of `request`, for an attempt of the turn that the path names, on what `hosts` gives for the organisation of its token, which `signatures` knows, and returns the answer. `public` is as [`turn_endpoints`](super::turn_endpoints) says.
async fn sent<C: TurnCalls>(
    asked: Asked,
    (org, card, turn, _): OfCommand,
    request: Request,
    signatures: impl Signatures,
    hosts: impl Fn(&OrganisationId) -> C,
    public: Option<PublicAddress>,
) -> Result<Response, Stop> {
    let (head, args) = request.into_parts();
    let named = (org, card, turn);
    let entered = entered(&named, &head.headers, &signatures, hosts, public.as_ref());
    let (hosts, bearer) = entered.await?;
    let name = asked.command();
    if !Command::NAMES.contains(&name) {
        return Err(unknown(name));
    }
    let key = key(&head.headers)?;
    // A create names no revision, since the card that it makes has none yet.
    let expect = if name == "create" {
        None
    } else {
        expected(head.uri.query())?
    };
    let args = body(&head.headers, args, LIMIT).await?;
    let command = wire::endpoints::read(name, &args).map_err(|why| {
        Stop::new(
            Code::BadRequest,
            &format!("The body is not the arguments of `{name}`: {why}."),
            &format!(
                "Send the arguments of `{name}` as JSON, as the contract `contracts/commands.json` states them."
            ),
        )
    })?;
    let acting = Acting {
        command,
        key,
        expect,
    };
    let committed = hosts.act(&bearer, &acting).await;
    let committed = committed.map_err(|failure| undone(&failure))?;
    answered(&asked, committed.map_err(|why| untold(why, turns_fix))?)
}

/// The refusal of a command that this program does not know, with those that it knows. Which of them the turn may send is the check's to say.
fn unknown(name: &str) -> Stop {
    Stop::new(
        Code::BadRequest,
        &format!("This program knows no command `{name}`."),
        &format!(
            "Send one of the commands `{}`.",
            Command::NAMES.join("`, `")
        ),
    )
}

/// Returns the command's key that `headers` hold.
///
/// # Errors
///
/// `bad_key` where they hold none, or one that is not a key.
fn key(headers: &HeaderMap) -> Result<CommandKey, Stop> {
    let key = headers.get(KEY).and_then(|value| value.to_str().ok());
    key.and_then(|text| text.parse().ok()).ok_or_else(|| {
        Stop::new(
            Code::BadKey,
            "The request holds no key for its command, or one that is no key: a key is 1 to 255 characters of visible ASCII.",
            BAD_KEY,
        )
    })
}

/// Returns the revision of the turn's card that `query` says the turn read it at; none where it says none.
///
/// # Errors
///
/// `bad_request` where the query holds any other name, holds that one twice, or gives it a value that is no revision.
fn expected(query: Option<&str>) -> Result<Option<NonZeroU32>, Stop> {
    let refused = |what: &str| {
        Stop::new(
            Code::BadRequest,
            &format!(
                "The command's query {what}: it holds `{EXPECT}` alone, at most once, with the revision of the card that the command expects."
            ),
            &format!(
                "Send the command with no query, or with `?{EXPECT}=<revision>`, a whole number from 1, as the card view shows the card's `revision`."
            ),
        )
    };
    let mut expect = None;
    let names = [Named::new(EXPECT, "revision", revision, &mut expect)];
    firstorder_http::query(query, names, refused)?;
    Ok(expect)
}
