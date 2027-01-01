// SPDX-License-Identifier: Apache-2.0
//! The one reader of a command, whoever sends it: a person, a program of theirs, or a turn. Which commands an address sends, and whether one says the revision that it expects, is read of the table's rows, so that an address that sends commands has no list of its own.

use std::num::NonZeroU32;

use axum::body::{Body, Bytes};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use serde_json::Value;
use wire::Code;
use wire::board::{Command, CommandKey, Create};
use wire::endpoints::{CREATE_AT, EXPECT, Endpoint, KEY, LIMIT, Query, declared, revision};

use crate::answer::{Asked, Stop};
use crate::json::{Why, json, misshapen};
use crate::read::{Named, body, query};

/// What to do about a command whose key is missing, or is no key.
pub const BAD_KEY: &str = "Send the command with a key of its own, of 1 to 255 characters of visible ASCII, and the same key again only with the same command.";

/// A command as a request sends it.
#[derive(Clone, Debug, PartialEq)]
pub struct CommandSent {
    /// The command, with its arguments.
    pub command: Command,
    /// Its key.
    pub key: CommandKey,
    /// The revision at which its card is expected to be; none where the request names none, and of a command that makes its card.
    pub expect: Option<NonZeroU32>,
}

/// Reads the command that was `asked`, whose path names it, of the request whose head is `head` and whose body is `args`.
///
/// # Errors
///
/// The first of these that the request breaks: `bad_request` where its address sends no such command; `bad_key` where it holds no key, or one that is none; `bad_request` where its query holds anything but the revision expected, once; and `bad_request` where its body is past the limit, is no JSON, or is not the command's arguments.
pub async fn command(asked: &Asked, head: &Parts, args: Body) -> Result<CommandSent, Stop> {
    let row = known(asked)?;
    let key = key(&head.headers)?;
    let expect = if row.query.contains(&Query::Expect) {
        expected(head.uri.query())?
    } else {
        None
    };
    let args = arguments(asked, &head.headers, args).await?;
    let command = wire::endpoints::read(asked.command(), &args);
    let command = command.map_err(|why| misshapen(asked, &why, &send_its_arguments(asked)))?;
    Ok(CommandSent {
        command,
        key,
        expect,
    })
}

/// Reads the card that a request makes at the address that makes one and names no command, which was `asked`, of the request whose head is `head` and whose body is `args`; and returns it with the command's key.
///
/// # Errors
///
/// What [`command`] refuses of a key and of a body.
pub async fn creation(
    asked: &Asked,
    head: &Parts,
    args: Body,
) -> Result<(CommandKey, Create), Stop> {
    let key = key(&head.headers)?;
    let args = arguments(asked, &head.headers, args).await?;
    let create = wire::endpoints::create(&args);
    let create = create.map_err(|why| misshapen(asked, &why, &send_its_arguments(asked)))?;
    Ok((key, create))
}

/// Returns the row of the table for the command that was `asked`.
///
/// # Errors
///
/// `bad_request` where the address sends no command of that name, with a fix that names those that it sends, and where a card is made, where that is not one of them.
fn known(asked: &Asked) -> Result<&'static Endpoint, Stop> {
    let (name, at) = (asked.command(), asked.at());
    let rows = || declared().filter(|row| row.address == at);
    rows().find(|row| row.act == name).ok_or_else(|| {
        let sent: Vec<&str> = rows().map(|row| row.act).collect();
        let making = if sent.contains(&"create") {
            String::new()
        } else {
            format!(", or `create` to `{CREATE_AT}`")
        };
        Stop::new(
            Code::BadRequest,
            &format!("This program knows no command `{name}` that `{at}` sends."),
            &format!(
                "Send one of the commands `{}` to `{at}`{making}.",
                sent.join("`, `")
            ),
        )
    })
}

/// Returns the command's key that `headers` hold, in `Idempotency-Key`.
///
/// # Errors
///
/// `bad_key` where they hold none, or one that is not a key, which is not said back.
fn key(headers: &HeaderMap) -> Result<CommandKey, Stop> {
    let refused = |message: &str| Stop::new(Code::BadKey, message, BAD_KEY);
    let Some(value) = headers.get(KEY) else {
        return Err(refused("The request holds no key for its command."));
    };
    let key = value.to_str().ok().and_then(|text| text.parse().ok());
    key.ok_or_else(|| refused("The request's `Idempotency-Key` is not a key: a key is 1 to 255 characters of visible ASCII."))
}

/// Returns the revision of the card that `query`, a command's query, says that its caller expects, as `expect=<revision>`; none where there is no query, or an empty one.
///
/// # Errors
///
/// `bad_request` where the query holds a name but `expect`, holds `expect` more than once, or gives it a value that is no whole number from 1, written in decimal digits alone.
fn expected(asked: Option<&str>) -> Result<Option<NonZeroU32>, Stop> {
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
    query(asked, names, refused)?;
    Ok(expect)
}

/// Returns `args`, the body that `headers` came with, whole, once it is seen to be JSON.
///
/// # Errors
///
/// `bad_request` where it is past the limit of a command's body, did not arrive whole, or is no JSON.
async fn arguments(asked: &Asked, headers: &HeaderMap, args: Body) -> Result<Bytes, Stop> {
    let args = body(headers, args, LIMIT).await?;
    // The reader of a command says in one sentence of text either thing that may be wrong. Which of the two it is, is told here by the type of the fault, and never by that text.
    json::<Value>(asked, &args, Why::Told, &send_its_arguments(asked))?;
    Ok(args)
}

/// Returns what to do about a body that is not the arguments of the command that was `asked`.
fn send_its_arguments(asked: &Asked) -> String {
    let name = asked.command();
    format!(
        "Send the arguments of `{name}` as JSON, as the contract `contracts/commands.json` states them."
    )
}
