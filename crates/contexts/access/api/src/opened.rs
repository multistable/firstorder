// SPDX-License-Identifier: Apache-2.0
//! Where the person who runs `up` is signed in from a browser of their own machine: a page of the app shows the code of the opening that `up` said, and the browser is signed in as that person, with no issuer between. What they are told where they are not says how they are let in, since the one who reads it is the one who ran `up`, or somebody who was never to read its code.

use std::sync::Arc;

use access_application::{Browsers, Failure, KeptSignIn, NotOpened, Once, OpeningCode};
use access_domain::sign_in::SignIn;
use axum::extract::Request;
use axum::http::header::SET_COOKIE;
use axum::response::Response;
use firstorder_http::{Asked, PublicAddress, Stop, answered, bug};
use serde::Serialize;
use wire::access::OrganisationId;

use crate::login::{Shown, shown};
use crate::told::{Case, Told, logged};
use crate::why::store;
use crate::{Draw, FIRST_PAGE};

/// How `up` signs in the person who runs it.
pub struct Opens {
    /// The address at which the browsers of its machine reach it.
    pub public: PublicAddress,
    /// The opening that it made as it began to serve, taken once; none where it made none, as where no terminal reads what it says.
    pub once: Option<Once>,
}

/// What each of the addresses answers on at `up`.
pub(crate) struct Parts<M> {
    /// How `up` signs in the person who runs it.
    pub(crate) opens: Opens,
    /// Gives the browsers of one organisation.
    pub(crate) browsers: M,
    /// Draws the secret of a sign-in.
    pub(crate) draw: Draw,
}

/// What a page is answered whose browser is signed in.
#[derive(Serialize)]
struct Opened {
    /// The path of the program's first page, which the page has the browser go to.
    address: &'static str,
}

/// Why whoever shows a code at `up` is not signed in.
#[derive(Debug)]
pub(crate) enum Unopened {
    /// This `up` made no opening.
    NoneMade,
    /// What was given reads as no organisation's id, or as no opening's code.
    Unread,
    /// The system gave no random bytes.
    NotDrawn,
    /// The opening is not taken by what was shown.
    NotTaken(NotOpened),
    /// The sign-in was not kept.
    Store(Failure),
}

impl Unopened {
    /// Returns its word, and what the person is told.
    pub(crate) fn case(&self) -> Case {
        let word = match self {
            Self::NoneMade => "opening_none",
            Self::Unread => "opening_no_code",
            Self::NotDrawn => return Case::new("nothing_drawn", Told::Bug),
            Self::NotTaken(NotOpened::Code) => "opening_code",
            Self::NotTaken(NotOpened::Used) => "opening_used",
            Self::NotTaken(NotOpened::Ended) => "opening_ended",
            Self::Store(failure) => return store(failure),
        };
        Case::new(word, Told::NotSignedIn)
    }

    /// Returns the refusal of a page's request to be signed in at `organisation`, where the request names one, and writes its log line, which says the case and nothing that was shown; but for a `bug`, whose line is that of any request that the program failed.
    pub(crate) fn stop(&self, organisation: Option<&OrganisationId>) -> Stop {
        let case = self.case();
        let (message, fix) = match self {
            Self::NoneMade => (
                "This `up` printed no address to open, since no terminal reads what it prints.",
                "Stop it, run `firstorder up` in your own terminal, and open the address that it prints.",
            ),
            Self::NotTaken(NotOpened::Used) => (
                "This address was used already. If that was not you, somebody is signed in as you.",
                "Stop `up`, run it again in your own terminal, open the address that it prints and sign in there: that signs them out.",
            ),
            Self::Unread | Self::NotTaken(NotOpened::Code | NotOpened::Ended) => (
                "This address opens nothing. It works once, for a minute.",
                "Stop `up`, run it again and open the address that it prints.",
            ),
            Self::Store(_) => match case.told {
                Told::Busy => (
                    "The store did not answer in time, or the connection to it went, so you may not be signed in.",
                    "Try again. Where that says that the address was used already, stop `up`, run it again and open the address that it prints.",
                ),
                Told::NotSignedIn | Told::Away | Told::AwayUntilMended | Told::Bug => {
                    return bug(case.word);
                }
            },
            Self::NotDrawn => return bug(case.word),
        };
        logged(case, organisation);
        Stop::new(case.told.code(), message, fix)
    }
}

/// Signs in the browser of `request`, whose page shows the code of the opening that `parts` holds, as the person who runs `up`, and answers what was `asked` with the path to go to and the cookie of the sign-in, which is kept by then.
///
/// # Errors
///
/// `bad_request` where the request does not come from a page of the program's own, or its body is not what a page sends; and what [`Unopened::stop`] says where nobody is signed in.
pub(crate) async fn opened<B, M>(
    parts: Arc<Parts<M>>,
    asked: Asked,
    request: Request,
) -> Result<Response, Stop>
where
    B: Browsers,
    M: Fn(&OrganisationId) -> B + Send + Sync,
{
    let public = &parts.opens.public;
    let Shown { organisation, code } = shown(public, &asked, request).await?;
    let organisation: Option<OrganisationId> = organisation.parse().ok();
    let taken = match (&organisation, OpeningCode::read(&code)) {
        (Some(organisation), Ok(code)) => {
            let kept = taken(&parts, organisation, &code).await;
            kept.map(|kept| kept.secret().beside(organisation))
        }
        (None, _) | (Some(_), Err(_)) => Err(Unopened::Unread),
    };
    let held = taken.map_err(|why| why.stop(organisation.as_ref()))?;
    let cookie = public.sign_in().given(&held, SignIn::LASTS)?;
    let mut answer = answered(
        &asked,
        Opened {
            address: FIRST_PAGE,
        },
    )?;
    answer.headers_mut().append(SET_COOKIE, cookie);
    Ok(answer)
}

/// Takes the opening that `parts` holds by `code`, shown for `organisation`, and returns the sign-in of its person, which is kept.
///
/// # Errors
///
/// The case of [`Unopened`] that holds. The secret of the sign-in is drawn before the opening is taken, so that a system that gives no random bytes costs nobody their code.
async fn taken<B, M>(
    parts: &Parts<M>,
    organisation: &OrganisationId,
    code: &OpeningCode,
) -> Result<KeptSignIn, Unopened>
where
    B: Browsers,
    M: Fn(&OrganisationId) -> B + Send + Sync,
{
    let once = parts.opens.once.as_ref().ok_or(Unopened::NoneMade)?;
    let random = (parts.draw)().ok_or(Unopened::NotDrawn)?;
    let browsers = (parts.browsers)(organisation);
    let opened = browsers.opened(once, code, &random).await;
    opened.map_err(Unopened::Store)?.map_err(Unopened::NotTaken)
}
