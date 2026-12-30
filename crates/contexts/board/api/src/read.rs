// SPDX-License-Identifier: Apache-2.0
//! What a request shows besides its path: the token, the command's key, what its query holds, the revision that a command expects or the page of the feed, of a collection or of the list of cards that is asked for, and the body, each read before the board is touched, and none printed.

use std::collections::BTreeSet;
use std::num::{NonZeroU16, NonZeroU32};
use std::str::FromStr;

use axum::body::{Body, Bytes, to_bytes};
use axum::http::{HeaderMap, header};
use board_application::CardsAsked;
use percent_encoding::percent_decode_str;
use wire::board::{CardId, CommandKey, Seq};
use wire::endpoints::{
    AFTER, EXPECT, KEY, LIMIT, OF_BOARD, OF_CARD, OF_HOLDER, OF_OWNER, OF_ROLE, OF_TAG, OF_TYPE,
    PAGE_LIMIT, holder, page_limit,
};
use wire::object::Id;
use wire::{Code, Page, Refusal};

use crate::answer::{BAD_KEY, Stop};

/// Returns the text of the token that `headers` show, as `Authorization: Bearer <token>`; none where they show none, or one not written so.
pub(crate) fn token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

/// Returns the command's key that `headers` hold, in `Idempotency-Key`.
///
/// # Errors
///
/// `bad_key` where they hold none, or one that is not a key.
pub(crate) fn key(headers: &HeaderMap) -> Result<CommandKey, Stop> {
    let refused = |message: &str| Stop {
        refusal: Box::new(Refusal::new(Code::BadKey, message)),
        fix: Some(BAD_KEY.to_owned()),
    };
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
        bad_request(
            &format!(
                "The command's query {what}: it holds `{EXPECT}` alone, at most once, with the revision of the card that the command expects."
            ),
            &format!(
                "Send the command with no query, or with `?{EXPECT}=<revision>`, a whole number from 1, as the card view shows the card's `revision`."
            ),
        )
    };
    let mut expect = None;
    for (name, value) in pairs(query) {
        if name != EXPECT {
            return Err(refused("holds a name that the endpoint does not read"));
        }
        if expect.is_some() {
            return Err(refused(&format!("gives `{EXPECT}` more than once")));
        }
        let revision = value
            .and_then(wire::endpoints::revision)
            .ok_or_else(|| refused(&format!("gives `{EXPECT}` a value that is no revision")))?;
        expect = Some(revision);
    }
    Ok(expect)
}

/// Returns what `query`, the feed's, asks for: the line after which the page begins, as `after=<seq>`, and the one card whose lines it holds, as `card=<id>`; none of each that it leaves out.
///
/// # Errors
///
/// `bad_request` where the query holds any other name, holds one of the two more than once, or gives `after` a value that is no whole number from 1, written in decimal digits alone, or `card` one that is no card's id.
pub(crate) fn page(query: Option<&str>) -> Result<(Option<Seq>, Option<CardId>), Stop> {
    let refused = |what: &str| {
        bad_request(
            &format!(
                "The feed's query {what}: it holds `{AFTER}`, with the number of a line, and `{OF_CARD}`, with a card's id, each at most once, and nothing else."
            ),
            &format!(
                "Ask for the first page with no query; for the next, with `?{AFTER}=<seq>`, the `after` of the last page's end; and for one card's lines, with `{OF_CARD}=<id>`, the card's id and not its key."
            ),
        )
    };
    let after = Named {
        name: AFTER,
        what: "line's number",
        read: wire::endpoints::after,
    };
    let card = Named {
        name: OF_CARD,
        what: "card's id",
        read: |id| id.parse().ok(),
    };
    both(query, &after, &card, refused)
}

/// Returns what `query`, that of a read that lists a collection, asks for: the id after which the page begins, as `after=<id>`, and the most objects that it holds, as `limit=<number>`; none of each that it leaves out.
///
/// # Errors
///
/// `bad_request` where the query holds any other name, holds one of the two more than once, or gives `after` a value that is no object's id, or `limit` one that is no whole number from 1 to [`Page::MOST`], written in decimal digits alone.
pub(crate) fn listed(query: Option<&str>) -> Result<(Option<Id>, Option<usize>), Stop> {
    let most = Page::<()>::MOST;
    let refused = |what: &str| {
        bad_request(
            &format!(
                "The list's query {what}: it holds `{AFTER}`, with an object's id, and `{PAGE_LIMIT}`, with a whole number from 1 to {most}, each at most once, and nothing else."
            ),
            &format!(
                "Ask for the first page with no query; for the next, with `?{AFTER}=<id>`, the `after` of the last; and for a page of fewer than {most}, with `{PAGE_LIMIT}=<number>`."
            ),
        )
    };
    let after = Named {
        name: AFTER,
        what: "object's id",
        read: |id| id.parse().ok(),
    };
    let limit = Named {
        name: PAGE_LIMIT,
        what: "number of objects that a page holds",
        read: page_limit,
    };
    both(query, &after, &limit, refused)
}

/// Returns what `query`, that of the list of cards, asks for: what narrows it, as `board=<id>`, `role=<role>`, `owner=<actor's id>`, `holder=<holder>`, `tag=<id>` and `type=<name>`; the card after which the page begins, as `after=<seq>`, the number of the line that created it; and the most cards that the page holds, as `limit=<number>`; none of each that it leaves out.
///
/// # Errors
///
/// `bad_request` where the query holds any other name, holds one of them more than once, or gives one a value that is not of its name's.
pub(crate) fn cards(query: Option<&str>) -> Result<CardsAsked, Stop> {
    let most = Page::<()>::MOST;
    let refused = |what: &str| {
        bad_request(
            &format!(
                "The query of the list of cards {what}: it holds `{OF_BOARD}`, `{OF_ROLE}`, `{OF_OWNER}`, `{OF_HOLDER}`, `{OF_TAG}` and `{OF_TYPE}`, which narrow it, `{AFTER}`, with a line's number, and `{PAGE_LIMIT}`, with a whole number from 1 to {most}, each at most once, and nothing else."
            ),
            &format!(
                "Ask for the first page with no query, or with what narrows the list: `{OF_BOARD}=<id>`, `{OF_ROLE}=<role>`, `{OF_OWNER}=<actor's id>`, `{OF_HOLDER}=<holder>`, which is `program`, `no_one` or an actor's id, `{OF_TAG}=<id>` and `{OF_TYPE}=<name>`; for the next page, with the same and `{AFTER}=<seq>`, the `after` of the last; and for a page of fewer than {most}, with `{PAGE_LIMIT}=<number>`. Write a space in a value as `%20` or `+`, and any other character that an address sets apart as `%` and its two hex digits."
            ),
        )
    };
    let mut asked = CardsAsked::default();
    let CardsAsked {
        filter,
        after,
        limit,
    } = &mut asked;
    let mut given = BTreeSet::new();
    for (name, value) in pairs(query) {
        if !given.insert(name) {
            return Err(refused(&format!("gives `{name}` more than once")));
        }
        let value = value.unwrap_or_default();
        let (read, what) = match name {
            OF_BOARD => (put(&mut filter.board, named(value)), "board's id"),
            OF_ROLE => (put(&mut filter.role, value.parse().ok()), "role"),
            OF_OWNER => (put(&mut filter.owner, value.parse().ok()), "actor's id"),
            OF_HOLDER => (put(&mut filter.holder, holder(value)), "holder"),
            OF_TAG => (put(&mut filter.tag, value.parse().ok()), "tag's id"),
            OF_TYPE => (put(&mut filter.r#type, named(value)), "type's name"),
            AFTER => (put(after, wire::endpoints::after(value)), "line's number"),
            PAGE_LIMIT => (put(limit, few(value)), "number of cards that a page holds"),
            _ => return Err(refused("holds a name that the endpoint does not read")),
        };
        if !read {
            return Err(refused(&format!(
                "gives `{name}` a value that is no {what}"
            )));
        }
    }
    Ok(asked)
}

/// Puts `value` in `place`, and returns whether there is one.
fn put<T>(place: &mut Option<T>, value: Option<T>) -> bool {
    let read = value.is_some();
    *place = value;
    read
}

/// Returns the most cards that `value`, one of [`PAGE_LIMIT`], says that a page holds, as [`page_limit`] reads it.
fn few(value: &str) -> Option<NonZeroU16> {
    let few = u16::try_from(page_limit(value)?).ok()?;
    NonZeroU16::new(few)
}

/// Returns the name that `value`, one of a query, writes, a name being any text but the empty one: a board's id, or a type's. The one reader of a value that is a text: a `+` is a space, as a browser's own encoder writes one, `%` and two hex digits are the byte that they write, so that `%2B` is a plus, and any other character is itself. None where what is so written is no UTF-8, or no such name. A number, a slug, a UUID and a word of a closed set are read as they stand, since each holds only what a query writes as itself.
fn named<T: FromStr>(value: &str) -> Option<T> {
    let spaced = value.replace('+', " ");
    let text = percent_decode_str(&spaced).decode_utf8().ok()?;
    text.parse().ok()
}

/// A name that a query may hold, once at the most, and what its value is.
struct Named<T> {
    /// The name.
    name: &'static str,
    /// What its value is, as the refusal of another says it.
    what: &'static str,
    /// Reads its value; none where the text is no such thing.
    read: fn(&str) -> Option<T>,
}

/// Returns the values that `query` gives `one` and `other`, none of each that it leaves out.
///
/// # Errors
///
/// What `refused` returns of what the query does wrong: it holds any other name, holds one of the two more than once, or gives one a value that is no such thing.
fn both<A, B>(
    query: Option<&str>,
    one: &Named<A>,
    other: &Named<B>,
    refused: impl Fn(&str) -> Stop,
) -> Result<(Option<A>, Option<B>), Stop> {
    let no = |name: &str, what: &str| refused(&format!("gives `{name}` a value that is no {what}"));
    let (mut first, mut second) = (None, None);
    for (name, value) in pairs(query) {
        let again = if name == one.name {
            let value = value.and_then(one.read);
            first
                .replace(value.ok_or_else(|| no(name, one.what))?)
                .is_some()
        } else if name == other.name {
            let value = value.and_then(other.read);
            second
                .replace(value.ok_or_else(|| no(name, other.what))?)
                .is_some()
        } else {
            return Err(refused("holds a name that the endpoint does not read"));
        };
        if again {
            return Err(refused(&format!("gives `{name}` more than once")));
        }
    }
    Ok((first, second))
}

/// Returns each name that `query` holds, in its order, with its value, or none where it is given none.
fn pairs(query: Option<&str>) -> impl Iterator<Item = (&str, Option<&str>)> {
    query
        .unwrap_or_default()
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            pair.split_once('=')
                .map_or((pair, None), |(name, value)| (name, Some(value)))
        })
}

/// Returns `body`, which `headers` came with, read whole where it holds [`LIMIT`] bytes at most. A body that states a greater length is refused before any of it is read, and one that does not is refused at its first byte past the limit.
///
/// # Errors
///
/// `bad_request` where the body is past the limit, or did not arrive whole.
pub(crate) async fn body(headers: &HeaderMap, body: Body) -> Result<Bytes, Stop> {
    let past = || {
        bad_request(
            &format!("The body holds more than {LIMIT} bytes, the most that this endpoint reads."),
            &format!("Send a body of {LIMIT} bytes at most."),
        )
    };
    let stated = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|text| text.parse::<u64>().ok());
    if stated.is_some_and(|length| length > LIMIT as u64) {
        return Err(past());
    }
    to_bytes(body, LIMIT).await.map_err(|_| {
        bad_request(
            &format!("The body was not read whole: it holds more than {LIMIT} bytes, the most that this endpoint reads, or did not arrive whole."),
            &format!("Send a body of {LIMIT} bytes at most, whole."),
        )
    })
}

/// The refusal `bad_request`, which `message` words, with its `fix`, which says what to send.
pub(crate) fn bad_request(message: &str, fix: &str) -> Stop {
    Stop {
        refusal: Box::new(Refusal::new(Code::BadRequest, message)),
        fix: Some(fix.to_owned()),
    }
}
