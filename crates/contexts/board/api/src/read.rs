// SPDX-License-Identifier: Apache-2.0
//! What a request of the board's shows besides what every endpoint reads alike: the command's key, and what its query holds, the revision that a command expects or the page of the feed, of a collection, of the list of cards or of the list of asks that is asked for, each read before the board is touched, and none printed.
//!
//! Each query is read by the one reader of a query, [`firstorder_http::query`]: what stands here is which names each holds, and what each is told that holds another.

use std::num::NonZeroU32;
use std::str::FromStr;

use axum::http::HeaderMap;
use board_application::{AsksAsked, CardsAsked};
use firstorder_http::{Named, Stop};
use percent_encoding::percent_decode_str;
use wire::board::{CardId, CommandKey, Seq};
use wire::endpoints::{
    AFTER, EXPECT, KEY, OF_BOARD, OF_CARD, OF_HOLDER, OF_OWNER, OF_ROLE, OF_TAG, OF_TYPE,
    PAGE_LIMIT, after, holder, page_limit, revision,
};
use wire::object::Id;
use wire::{Code, Page};

use crate::answer::BAD_KEY;

/// Returns the command's key that `headers` hold, in `Idempotency-Key`.
///
/// # Errors
///
/// `bad_key` where they hold none, or one that is not a key.
pub(crate) fn key(headers: &HeaderMap) -> Result<CommandKey, Stop> {
    let refused = |message: &str| Stop::new(Code::BadKey, message, BAD_KEY);
    let Some(value) = headers.get(KEY) else {
        return Err(refused("The request holds no key for its command."));
    };
    value
        .to_str()
        .ok()
        .and_then(|text| text.parse::<CommandKey>().ok())
        .ok_or_else(|| refused("The request's `Idempotency-Key` is not a key: a key is 1 to 255 characters of visible ASCII."))
}

/// Returns the revision of the card that `query`, a command's query, says that its caller expects, as `expect=<revision>`; none where there is no query, or an empty one.
///
/// # Errors
///
/// `bad_request` where the query holds a name but `expect`, holds `expect` more than once, or gives it a value that is no whole number from 1, written in decimal digits alone.
pub(crate) fn expected(query: Option<&str>) -> Result<Option<NonZeroU32>, Stop> {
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

/// Returns what `query`, the feed's, asks for: the line after which the page begins, as `after=<seq>`, and the one card whose lines it holds, as `card=<id>`; none of each that it leaves out.
///
/// # Errors
///
/// `bad_request` where the query holds any other name, holds one of the two more than once, or gives `after` a value that is no whole number from 1, written in decimal digits alone, or `card` one that is no card's id.
pub(crate) fn page(query: Option<&str>) -> Result<(Option<Seq>, Option<CardId>), Stop> {
    let refused = |what: &str| {
        Stop::new(
            Code::BadRequest,
            &format!(
                "The feed's query {what}: it holds `{AFTER}`, with the number of a line, and `{OF_CARD}`, with a card's id, each at most once, and nothing else."
            ),
            &format!(
                "Ask for the first page with no query; for the next, with `?{AFTER}=<seq>`, the `after` of the last page's end; and for one card's lines, with `{OF_CARD}=<id>`, the card's id and not its key."
            ),
        )
    };
    let (mut line, mut card) = (None, None);
    let names = [
        Named::new(AFTER, "line's number", after, &mut line),
        Named::new(OF_CARD, "card's id", as_it_stands, &mut card),
    ];
    firstorder_http::query(query, names, refused)?;
    Ok((line, card))
}

/// Returns what `query`, that of a read that lists a collection, asks for: the id after which the page begins, as `after=<id>`, and the most objects that it holds, as `limit=<number>`; none of each that it leaves out.
///
/// # Errors
///
/// `bad_request` where the query holds any other name, holds one of the two more than once, or gives `after` a value that is no object's id, or `limit` one that is no whole number from 1 to [`Page::MOST`], written in decimal digits alone.
pub(crate) fn listed(query: Option<&str>) -> Result<(Option<Id>, Option<usize>), Stop> {
    let most = Page::<()>::MOST;
    let refused = |what: &str| {
        Stop::new(
            Code::BadRequest,
            &format!(
                "The list's query {what}: it holds `{AFTER}`, with an object's id, and `{PAGE_LIMIT}`, with a whole number from 1 to {most}, each at most once, and nothing else."
            ),
            &format!(
                "Ask for the first page with no query; for the next, with `?{AFTER}=<id>`, the `after` of the last; and for a page of fewer than {most}, with `{PAGE_LIMIT}=<number>`."
            ),
        )
    };
    let (mut last, mut limit) = (None, None);
    let names = [
        Named::new(AFTER, "object's id", as_it_stands, &mut last),
        Named::new(
            PAGE_LIMIT,
            "number of objects that a page holds",
            page_limit,
            &mut limit,
        ),
    ];
    firstorder_http::query(query, names, refused)?;
    Ok((last, limit))
}

/// Returns what `query`, that of the list of cards, asks for: what narrows it, as `board=<id>`, `role=<role>`, `owner=<actor's id>`, `holder=<holder>`, `tag=<id>` and `type=<name>`; the card after which the page begins, as `after=<seq>`, the number of the line that created it; and the most cards that the page holds, as `limit=<number>`; none of each that it leaves out.
///
/// # Errors
///
/// `bad_request` where the query holds any other name, holds one of them more than once, or gives one a value that is not of its name's.
pub(crate) fn cards(query: Option<&str>) -> Result<CardsAsked, Stop> {
    let most = Page::<()>::MOST;
    let refused = |what: &str| {
        Stop::new(
            Code::BadRequest,
            &format!(
                "The query of the list of cards {what}: it holds `{OF_BOARD}`, `{OF_ROLE}`, `{OF_OWNER}`, `{OF_HOLDER}`, `{OF_TAG}` and `{OF_TYPE}`, which narrow it, `{AFTER}`, with a line's number, and `{PAGE_LIMIT}`, with a whole number from 1 to {most}, each at most once, and nothing else."
            ),
            &format!(
                "Ask for the first page with no query, or with what narrows the list: `{OF_BOARD}=<id>`, `{OF_ROLE}=<role>`, `{OF_OWNER}=<actor's id>`, `{OF_HOLDER}=<holder>`, which is `program`, `no_one` or an actor's id, `{OF_TAG}=<id>` and `{OF_TYPE}=<name>`; for the next page, with the same and `{AFTER}=<seq>`, the `after` of the last; and for a page of fewer than {most}, with `{PAGE_LIMIT}=<number>`. Write a space in a value as `%20` or `+`, and any other character that an address sets apart as `%` and its two hex digits."
            ),
        )
    };
    let mut asked = CardsAsked::default();
    let of = &mut asked.filter;
    let names = [
        Named::new(OF_BOARD, "board's id", decoded, &mut of.board),
        Named::new(OF_ROLE, "role", as_it_stands, &mut of.role),
        Named::new(OF_OWNER, "actor's id", as_it_stands, &mut of.owner),
        Named::new(OF_HOLDER, "holder", holder, &mut of.holder),
        Named::new(OF_TAG, "tag's id", as_it_stands, &mut of.tag),
        Named::new(OF_TYPE, "type's name", decoded, &mut of.r#type),
        Named::new(AFTER, "line's number", after, &mut asked.after),
        Named::new(
            PAGE_LIMIT,
            "number of cards that a page holds",
            page_limit,
            &mut asked.limit,
        ),
    ];
    firstorder_http::query(query, names, refused)?;
    Ok(asked)
}

/// Returns what `query`, that of the list of asks, asks for: the one card whose asks it holds, as `card=<id>`; the ask after which the page begins, as `after=<seq>`, the number of the line that put it; and the most asks that the page holds, as `limit=<number>`; none of each that it leaves out.
///
/// # Errors
///
/// `bad_request` where the query holds any other name, a person's among them, since the list is the caller's own; holds one of them more than once; or gives one a value that is not of its name's.
pub(crate) fn asks(query: Option<&str>) -> Result<AsksAsked, Stop> {
    let most = Page::<()>::MOST;
    let refused = |what: &str| {
        Stop::new(
            Code::BadRequest,
            &format!(
                "The query of the list of asks {what}: it holds `{OF_CARD}`, with a card's id, `{AFTER}`, with a line's number, and `{PAGE_LIMIT}`, with a whole number from 1 to {most}, each at most once, and nothing else."
            ),
            &format!(
                "Ask for the first page of the asks that wait for you with no query, or for every one that waits on a card with `?{OF_CARD}=<id>`, the card's id and not its key; for the next page, with the same and `{AFTER}=<seq>`, the `after` of the last; and for a page of fewer than {most}, with `{PAGE_LIMIT}=<number>`."
            ),
        )
    };
    let mut asked = AsksAsked::default();
    let names = [
        Named::new(OF_CARD, "card's id", as_it_stands, &mut asked.card),
        Named::new(AFTER, "line's number", after, &mut asked.after),
        Named::new(
            PAGE_LIMIT,
            "number of asks that a page holds",
            page_limit,
            &mut asked.limit,
        ),
    ];
    firstorder_http::query(query, names, refused)?;
    Ok(asked)
}

/// Returns what `value`, one of a query, names as it stands there: a slug, a UUID or a word of a closed set, each of which holds only what a query writes as itself. None where it names no such thing.
fn as_it_stands<T: FromStr>(value: &str) -> Option<T> {
    value.parse().ok()
}

/// Returns the name that `value`, one of a query, writes, a name being any text but the empty one: a board's id, or a type's. The one reader of a value that is a text: a `+` is a space, as a browser's own encoder writes one, `%` and two hex digits are the byte that they write, so that `%2B` is a plus, and any other character is itself. None where what is so written is no UTF-8, or no such name.
fn decoded<T: FromStr>(value: &str) -> Option<T> {
    let spaced = value.replace('+', " ");
    let text = percent_decode_str(&spaced).decode_utf8().ok()?;
    text.parse().ok()
}
