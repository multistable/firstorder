// SPDX-License-Identifier: Apache-2.0
//! The one credential by which a request says who calls: a token, or the sign-in of a person's browser. No endpoint reads either anywhere else, so that a request which shows both is refused at each that a credential opens, before a store is asked of either, and so that none takes a request from a browser without a word of where it comes from.

use axum::http::{HeaderMap, header};
use wire::{Code, Refusal};

use crate::answer::Stop;
use crate::browser::{PublicAddress, from_our_page};

/// What a request shows to say who calls. It is never printed, since each case but the last holds a secret.
pub enum Shown<'a> {
    /// A token, by its text.
    Token(&'a str),
    /// The sign-in of a person's browser.
    SignIn(Browser<'a>),
    /// Neither.
    Nothing,
}

impl<'a> Shown<'a> {
    /// Returns the text of the token, for an endpoint that a sign-in never opens: a request that shows one there is as one that shows nothing.
    #[must_use]
    pub fn token(self) -> Option<&'a str> {
        match self {
            Self::Token(text) => Some(text),
            Self::SignIn(_) | Self::Nothing => None,
        }
    }
}

/// A browser that shows the cookie of a sign-in. What it holds is given by [`held`](Self::held) alone, which asks where the request comes from, so that no endpoint can leave out that judgement.
pub struct Browser<'a> {
    /// The cookie's value.
    held: &'a str,
    /// The headers of its request.
    headers: &'a HeaderMap,
    /// The address at which people's browsers reach the program.
    public: &'a PublicAddress,
}

impl<'a> Browser<'a> {
    /// Returns what the browser holds of its sign-in, where its request comes from a page of the program's own, as [`from_our_page`] judges it, since a browser sends the cookie with what a page elsewhere has it ask for too. A read is judged as a write is: no page elsewhere reads its answer, but what a browser does with one could tell such a page that somebody is signed in, and the read would keep them so.
    ///
    /// # Errors
    ///
    /// `bad_request` where the request does not say that it comes from such a page.
    pub fn held(&self) -> Result<&'a str, Stop> {
        from_our_page(self.headers, self.public)?;
        Ok(self.held)
    }
}

/// Returns the one credential that `headers` show: a token, written `Authorization: Bearer <token>`, on whichever line of that header it stands, or a browser's sign-in, by its cookie. A token that is not written so is as none, and one that is, whatever its bytes, is a token. `public` is the address at which people's browsers reach the program, whose own cookie of a sign-in is the one that is read; or none where nobody signs in to it from one, and then no cookie is read.
///
/// # Errors
///
/// `bad_request` where they show both, or two tokens, since each may be of another caller.
pub fn shown<'a>(
    headers: &'a HeaderMap,
    public: Option<&'a PublicAddress>,
) -> Result<Shown<'a>, Stop> {
    let browser = public.and_then(|public| {
        let held = public.sign_in().shown(headers)?;
        Some(Browser {
            held,
            headers,
            public,
        })
    });
    match (token(headers)?, browser) {
        (Some(_), Some(_)) => Err(Stop::new(
            Code::BadRequest,
            "The request shows a token and a browser's sign-in, and each says who calls, so neither is taken.",
            "Send one of the two: a page of the program's own sends the cookie alone, and any other program its token alone.",
        )),
        (Some(text), None) => Ok(Shown::Token(text)),
        (None, Some(browser)) => Ok(Shown::SignIn(browser)),
        (None, None) => Ok(Shown::Nothing),
    }
}

/// Returns the text of the token that `headers` show, as `Authorization: Bearer <token>`; none where they show none, or one not written so; and the empty text, which is no token of ours, where its bytes are no text. Every value of the header is read, as every cookie is, so that a token is seen wherever it stands.
///
/// # Errors
///
/// `bad_request` where two values open with `Bearer `.
fn token(headers: &HeaderMap) -> Result<Option<&str>, Stop> {
    let values = headers.get_all(header::AUTHORIZATION).iter();
    let mut tokens = values.filter_map(|value| value.as_bytes().strip_prefix(b"Bearer "));
    match (tokens.next(), tokens.next()) {
        (Some(token), None) => Ok(Some(str::from_utf8(token).unwrap_or_default())),
        (Some(_), Some(_)) => Err(Stop::new(
            Code::BadRequest,
            "The request shows two tokens, and each says who calls, so neither is taken.",
            "Send one token alone, that of whoever calls.",
        )),
        (None, _) => Ok(None),
    }
}

/// What a person at a page does whose browser shows nothing, as the end of a fix that begins with what whoever calls with a token does.
const OR_SIGN_IN: &str =
    "; or, at a page, sign in, at the program's own page of signing in, with the organisation.";

/// Returns `refusal`, of a request that shows nothing to an endpoint that a browser's sign-in opens, in access's words. Its fix is `fix`, which says what whoever calls with a token does, and which ends with a full stop; and, where people sign in to the program from a browser, at `public`, what a person at a page does too. Such a request may be either's: a browser shows nothing once it was signed out, once it kept the cookie for as long as it may, and before anybody signed in from it.
#[must_use]
pub fn shows_nothing(refusal: Refusal, fix: &str, public: Option<&PublicAddress>) -> Stop {
    match public {
        Some(_) => {
            let token = fix.strip_suffix('.').unwrap_or(fix);
            Stop::of(refusal, &format!("{token}{OR_SIGN_IN}"))
        }
        None => Stop::of(refusal, fix),
    }
}
