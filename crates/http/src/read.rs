// SPDX-License-Identifier: Apache-2.0
//! What every endpoint reads of a request alike, but for who calls, which `credential` reads: its method, that it makes an object, its query, and its body.

use std::future::poll_fn;
use std::pin::Pin;
use std::str::FromStr;
use std::time::Duration;

use axum::body::{Body, Bytes, HttpBody as _};
use axum::http::{HeaderMap, header};
use axum::routing::MethodFilter;
use percent_encoding::percent_decode_str;
use tokio::task::yield_now;
use tokio::time::timeout;
use wire::endpoints::{ABSENT, AFTER, IF_NONE_MATCH, Method, PAGE_LIMIT, page_limit};
use wire::{Code, Page};

use crate::answer::Stop;

/// Returns what a router matches a request's method by, for a `method` that the table of the endpoints declares.
#[must_use]
pub const fn filter(method: Method) -> MethodFilter {
    match method {
        Method::Get => MethodFilter::GET,
        Method::Post => MethodFilter::POST,
        Method::Put => MethodFilter::PUT,
        Method::Delete => MethodFilter::DELETE,
    }
}

/// Holds `headers`, those of a request that makes an object, to saying so: `If-None-Match` once, as `*`, and no `If-Match`, by which a write says which state of an object it replaces.
///
/// # Errors
///
/// `bad_request` where they say it in any other way, or not at all, with a fix that says how.
pub fn makes(headers: &HeaderMap) -> Result<(), Stop> {
    let mut said = headers.get_all(IF_NONE_MATCH).iter();
    let once = said.next().is_some_and(|value| value == ABSENT) && said.next().is_none();
    if once && !headers.contains_key(header::IF_MATCH) {
        return Ok(());
    }
    Err(Stop::new(
        Code::BadRequest,
        "The request does not say that it makes an object and replaces none, as `If-None-Match: *` does, once and with no `If-Match`.",
        "Send the request with the header `If-None-Match: *` and with no `If-Match`: this endpoint makes an object of an id that none has, and replaces none.",
    ))
}

/// A name that a query may hold, once at the most: what its value is, and how it is read into its place.
pub struct Named<'a> {
    /// The name.
    name: &'static str,
    /// What its value is, as the refusal of another says it.
    what: &'static str,
    /// Reads its value into its place, and returns whether it is one. None once the query gave it.
    read: Option<Reads<'a>>,
}

/// What reads the text of a value into its place, and returns whether it read one.
type Reads<'a> = Box<dyn FnOnce(&str) -> bool + 'a>;

impl<'a> Named<'a> {
    /// Returns the name `name`, whose value is a `what`, as "line's number", which `read` reads into `place`: none where the text that it is given is no such thing.
    pub fn new<T>(
        name: &'static str,
        what: &'static str,
        read: impl FnOnce(&str) -> Option<T> + 'a,
        place: &'a mut Option<T>,
    ) -> Self {
        let read = Box::new(move |value: &str| {
            *place = read(value);
            place.is_some()
        });
        Self {
            name,
            what,
            read: Some(read),
        }
    }
}

/// Reads `query`, a request's, by `names`, those that its endpoint reads: each value into its name's place, so that one which the query leaves out leaves its place as it was. A value is its text as the query writes it, with nothing of it decoded, and a name with no `=` has the empty text. The one reader of a query, so that every endpoint takes each name that it reads once at the most, and no other.
///
/// # Errors
///
/// What `refused` returns of the first thing that the query does wrong, in its own order, given as what follows "The query" in a sentence: it holds a name that is none of `names`; it gives one more than once, whatever its value is then; or it gives one a value that is no such thing.
pub fn query<const N: usize>(
    query: Option<&str>,
    names: [Named<'_>; N],
    refused: impl Fn(&str) -> Stop,
) -> Result<(), Stop> {
    given(query, names, Others::Refused, refused)
}

/// Reads `query`, one that another program than a client of ours wrote, as an issuer writes the query of the address that it sends a browser back to, as [`query`] does, but passes over each name that is none of `names`, since such a program may add names of its own.
///
/// # Errors
///
/// What `refused` returns, as [`query`] says it, of a name of `names` that is given more than once, or whose value is no such thing.
pub fn query_among<const N: usize, E>(
    query: Option<&str>,
    names: [Named<'_>; N],
    refused: impl Fn(&str) -> E,
) -> Result<(), E> {
    given(query, names, Others::PassedOver, refused)
}

/// Returns what `asked`, the query of a read that lists a collection, asks for: the id after which the page begins, as `after=<id>`, which is a slug or a UUID and so holds only what a query writes as itself, and the most objects that it holds, as `limit=<number>`; none of each that it leaves out.
///
/// # Errors
///
/// `bad_request` where the query holds any other name, holds one of the two more than once, or gives `after` a value that is no id of `T`'s, or `limit` one that is no whole number from 1 to [`Page::MOST`], written in decimal digits alone.
pub fn listed<T: FromStr>(asked: Option<&str>) -> Result<(Option<T>, Option<usize>), Stop> {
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
    let most_of = "number of objects that a page holds";
    let names = [
        Named::new(AFTER, "object's id", |id| id.parse().ok(), &mut last),
        Named::new(PAGE_LIMIT, most_of, page_limit, &mut limit),
    ];
    query(asked, names, refused)?;
    Ok((last, limit))
}

/// What becomes of a name that whoever reads a query does not read.
#[derive(Clone, Copy)]
enum Others {
    /// It refuses the query.
    Refused,
    /// It is passed over, with its value.
    PassedOver,
}

/// Reads `query` by `names`, as [`query`] says, and does with any other name what `others` says.
fn given<const N: usize, E>(
    query: Option<&str>,
    mut names: [Named<'_>; N],
    others: Others,
    refused: impl Fn(&str) -> E,
) -> Result<(), E> {
    let pairs = query.unwrap_or_default().split('&');
    for pair in pairs.filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let Some(known) = names.iter_mut().find(|known| known.name == name) else {
            match others {
                Others::Refused => {
                    return Err(refused("holds a name that the endpoint does not read"));
                }
                Others::PassedOver => continue,
            }
        };
        let Some(read) = known.read.take() else {
            return Err(refused(&format!("gives `{name}` more than once")));
        };
        if !read(value) {
            let what = known.what;
            return Err(refused(&format!(
                "gives `{name}` a value that is no {what}"
            )));
        }
    }
    Ok(())
}

/// Returns the text that `value`, one of a query, writes, by the form in which a browser's own encoder writes one: a `+` is a space, `%` and two hex digits are the byte that they write, so that `%2B` is a plus, and any other character is itself. None where what is so written is no UTF-8.
#[must_use]
pub fn decoded(value: &str) -> Option<String> {
    let spaced = value.replace('+', " ");
    let text = percent_decode_str(&spaced).decode_utf8().ok()?;
    Some(text.into_owned())
}

/// The longest that an endpoint waits for the whole of a body, in seconds, from when it asks for it, whatever comes of it meanwhile. What opened a request was read before its body, and may end while the body is waited for: so this is how long after the end of a token a body that the token opened the way for may still come.
pub const BODY_SECONDS: u64 = 10;

/// Returns `body`, which `headers` came with, as its bytes came, read whole where it holds `limit` bytes at most, which the endpoint that asks says, and comes whole within [`BODY_SECONDS`]. A body that states a greater length is refused before any of it is read, or asked for, and one that does not is refused at its first byte past the limit. What the bytes say is the endpoint's to read.
///
/// What a caller has the program hold is the bytes that it sent, however small the pieces that it sent them in: each frame of the body is copied into one buffer, and let go before the next is asked for, since a frame keeps the whole read buffer that it was cut from. The buffer grows as the bytes come and never past `limit`, so that a caller who states a length and sends nothing has nothing held for it. As it grows, which waits for nothing, the smaller one that it takes the place of stands beside it.
///
/// # Errors
///
/// `bad_request` where the body is past the limit, or ended before it was whole, with a fix that says the limit; `busy` where it did not come whole in that time, since the same request, sent again, may: nothing of it was done.
pub async fn body(headers: &HeaderMap, body: Body, limit: usize) -> Result<Bytes, Stop> {
    let time = Duration::from_secs(BODY_SECONDS);
    if let Ok(read) = timeout(time, read_whole(headers, body, limit)).await {
        return read;
    }
    // An endpoint that holds the whole of a request to the same time, as the forge's does,
    // began to count before this, so its own end has come too: it answers by that one, where
    // this gives way to it once.
    yield_now().await;
    Err(Stop::new(
        Code::Busy,
        &format!(
            "The body did not arrive whole within {BODY_SECONDS} seconds, the longest that this endpoint waits for one, so nothing that the request asks was done."
        ),
        "Send the same request again, with the whole of its body at once, or a shorter one where the line is too slow for it.",
    ))
}

/// Returns `body` as [`body()`] does, however long it takes to come.
///
/// # Errors
///
/// `bad_request`, as [`body()`] says.
async fn read_whole(headers: &HeaderMap, mut body: Body, limit: usize) -> Result<Bytes, Stop> {
    let stated = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|text| text.parse::<u64>().ok());
    if stated.is_some_and(|length| length > limit as u64) {
        return Err(Stop::new(
            Code::BadRequest,
            &format!("The body holds more than {limit} bytes, the most that this endpoint reads."),
            &format!("Send a body of {limit} bytes at most."),
        ));
    }
    let not_whole = || {
        Stop::new(
            Code::BadRequest,
            &format!(
                "The body was not read whole: it holds more than {limit} bytes, the most that this endpoint reads, or did not arrive whole."
            ),
            &format!("Send a body of {limit} bytes at most, whole."),
        )
    };
    let mut read = Vec::new();
    while let Some(frame) = poll_fn(|context| Pin::new(&mut body).poll_frame(context)).await {
        // A frame that holds no bytes is of the trailers, which no endpoint reads.
        if let Ok(part) = frame.map_err(|_| not_whole())?.into_data() {
            if part.len() > limit - read.len() {
                return Err(not_whole());
            }
            make_room(&mut read, part.len(), limit);
            read.extend_from_slice(&part);
        }
    }
    Ok(read.into())
}

/// Makes room in `read` for `more` bytes where it has none: for twice what it had room for, or for what they need where that is more, and never for more than `limit` bytes in all, which `read` and they together do not pass.
fn make_room(read: &mut Vec<u8>, more: usize, limit: usize) {
    let needed = read.len() + more;
    if needed > read.capacity() {
        let room = needed.max(2 * read.capacity()).min(limit);
        read.reserve_exact(room - read.len());
    }
}
