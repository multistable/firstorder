// SPDX-License-Identifier: Apache-2.0
//! The endpoint that says why a card waits, for whoever may read the card, at a page or through a laptop's token or an automation's, as the card's view is read.
//!
//! A request is read in the one order that `firstorder_http` states for every endpoint that a credential opens: the credential by its text, then whose it is, and then that the request holds no query. Which card the path names is read last, beside what the store holds, so that a card that its reader may not read is answered as one that is not there. It keeps nothing, so a request whose caller has gone is given up.

use axum::Router;
use axum::extract::Request;
use axum::http::{Method, Uri};
use axum::response::Response;
use firstorder_http::{
    Asked, ELSEWHERE, PublicAddress, REPORT, Shown, Stop, answered, bug, ended, endpoint, query,
    shown, shows_nothing, signed_in_as_nobody,
};
use flow_application::{CardCalls, NoBearer, NoSignIn, reader_token_at, sign_in_at};
use wire::access::OrganisationId;
use wire::endpoints::WHY_AT;
use wire::{Code, Refusal};

use crate::Named;

/// What to do about a request whose token signs nobody in, and, with what a person at a page does after it, about one that shows nothing.
const NOT_SIGNED_IN: &str = "Call with a live token of a type that this endpoint takes, a laptop's or an automation's: on this machine's own server, for the organisation `local`, the laptop's that `up` writes to the credentials file of whoever runs it, with the server's address; for an organisation that was made with a first token, that one, its first admin's, in the file that it was written to as the organisation was made; any other is a person's to give: ask whoever runs the server for a token.";

/// What to do about each refusal of a read of why a card waits, by its code. Those of a token are the words of every endpoint that a laptop's token opens, which the program's own tests hold to be one.
const FIXES: [(Code, &str); 7] = [
    (Code::NotSignedIn, NOT_SIGNED_IN),
    (
        Code::TokenEnded,
        "Call with a token of ours that has not ended: on this machine's own server, for the organisation `local`, the one that `up`, run again, writes in place of its own that ended; the first token that an organisation was made with is its first admin's, and no command writes another in its place yet; any other is a person's to give: ask whoever runs the server for a token.",
    ),
    (Code::NoOrganisation, ELSEWHERE),
    (
        Code::NoCard,
        "Name a card that the board holds, by its id or its key.",
    ),
    (
        Code::BadRef,
        "Name the card by its id or by its key, as its card view gives both.",
    ),
    (Code::NewerCard, "Ask a newer program why the card waits."),
    (
        Code::Busy,
        "Send the same request again once the store answers.",
    ),
];

/// Returns the endpoint that says why a card waits alone, with no answer of its own to any other path. `calls` gives what is asked of one organisation's cards: each request asks it once at most, for the organisation that its path and its credential both name, and drops what it gave as it ends, so giving it must ask the database nothing. `public` is the address at which people's browsers reach the program, or none where nobody signs in to it from one, and then a browser's sign-in reads nothing.
pub fn card_endpoints<C, M>(calls: M, public: Option<PublicAddress>) -> Router
where
    C: CardCalls + 'static,
    M: Fn(&OrganisationId) -> C + Clone + Send + Sync + 'static,
{
    endpoint(
        WHY_AT,
        |_| "why",
        unread,
        move |asked, named, request| {
            let told = told(asked.clone(), named, request, calls, public);
            ended(asked, told)
        },
    )
}

/// Answers a request of `method` to `uri`, whose path the endpoint holds, and whose `{org}` or `{card}` is no text once its percent-encoding is read: `bad_request`, before anything else is read.
fn unread(method: &Method, uri: &Uri) -> Response {
    firstorder_http::unread(
        method,
        uri,
        "an `{org}` or a `{card}`",
        &format!(
            "Name the organisation by its id, and the card by its id or its key, as `{WHY_AT}` takes them."
        ),
    )
}

/// Says why the card waits that a path names, by the second of its two texts, on what `calls` gives for the organisation, which the first names, and returns the answer to what was `asked`. `public` is as [`card_endpoints`] says.
async fn told<C: CardCalls>(
    asked: Asked,
    (organisation, card): Named,
    request: Request,
    calls: impl Fn(&OrganisationId) -> C,
    public: Option<PublicAddress>,
) -> Result<Response, Stop> {
    let (head, _) = request.into_parts();
    let (calls, reader) = match shown(&head.headers, public.as_ref())? {
        Shown::SignIn(browser) => {
            let cookie = browser.held()?;
            let (organisation, secret) = sign_in_at(&organisation, cookie).map_err(nobody)?;
            let calls = calls(&organisation);
            let reader = calls.reader_at_a_page(&secret).await.map_err(fixed)?;
            (calls, reader.map_err(nobody)?)
        }
        Shown::Token(text) => {
            let token = reader_token_at(&organisation, Some(text)).map_err(fixed)?;
            let calls = calls(token.organisation());
            let reader = calls.reader_of(&token).await.map_err(fixed)?;
            (calls, reader)
        }
        Shown::Nothing => {
            let refusal = NoBearer::Unknown.refusal();
            return Err(shows_nothing(refusal, NOT_SIGNED_IN, public.as_ref()));
        }
    };
    query(head.uri.query(), [], |wrong| {
        let message = format!("The query {wrong}: this read takes none.");
        Stop::new(
            Code::BadRequest,
            &message,
            "Send the request with no query.",
        )
    })?;
    let why = calls.why(reader, &card).await.map_err(fixed)?;
    answered(&asked, why)
}

/// The refusal of a browser that is signed in as nobody there, for the reason `why`, in access's words.
fn nobody(why: NoSignIn) -> Stop {
    signed_in_as_nobody(why.refusal())
}

/// Returns `refusal` with what to do about it. A failure of a store's, which is a `bug` that names the failure's code as its reason, is answered as every endpoint answers one; a `bug` that names none says what it met in its own sentence, and is reported, as is a code that this endpoint has no fix for.
fn fixed(refusal: Box<Refusal>) -> Stop {
    let code = refusal.code();
    if code == Code::Bug
        && let Some(failure) = refusal.reason()
    {
        return bug(failure);
    }
    let fix = FIXES.iter().find(|(of, _)| code == *of);
    Stop::of(*refusal, fix.map_or(REPORT, |(_, fix)| fix))
}
