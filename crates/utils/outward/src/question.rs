// SPDX-License-Identifier: Apache-2.0
//! A question to an outside system, with the bounds that its caller has to give.

use std::time::Duration;

use bytes::Bytes;
use http::header::LOCATION;
use http::{HeaderMap, Method, Request, StatusCode, Uri};
use http_body_util::Full;

use crate::address::led;
use crate::called::Called;

/// One question to an outside system. It has no default, so that a caller that leaves out a bound does not compile; and no `Debug`, since its headers and its body may hold a secret. How great a bound is is its caller's word: this crate sets no limit above it.
///
/// # Examples
///
/// A question with both its bounds:
///
/// ```
/// use std::time::Duration;
///
/// use firstorder_outward::{Question, Redirects, called};
///
/// let question = Question {
///     called: called!(GET, "/things/{thing}"),
///     address: "https://forge.example/things/7".parse()?,
///     headers: http::HeaderMap::new(),
///     body: bytes::Bytes::new(),
///     longest: Duration::from_secs(30),
///     greatest: 1024 * 1024,
///     redirects: Redirects::None,
/// };
/// # Ok::<(), http::uri::InvalidUri>(())
/// ```
///
/// The same with no `greatest` does not compile:
///
/// ```compile_fail,E0063
/// use std::time::Duration;
///
/// use firstorder_outward::{Question, Redirects, called};
///
/// let question = Question {
///     called: called!(GET, "/things/{thing}"),
///     address: "https://forge.example/things/7".parse()?,
///     headers: http::HeaderMap::new(),
///     body: bytes::Bytes::new(),
///     longest: Duration::from_secs(30),
///     redirects: Redirects::None,
/// };
/// # Ok::<(), http::uri::InvalidUri>(())
/// ```
///
/// Nor does it with no `longest`:
///
/// ```compile_fail,E0063
/// use firstorder_outward::{Question, Redirects, called};
///
/// let question = Question {
///     called: called!(GET, "/things/{thing}"),
///     address: "https://forge.example/things/7".parse()?,
///     headers: http::HeaderMap::new(),
///     body: bytes::Bytes::new(),
///     greatest: 1024 * 1024,
///     redirects: Redirects::None,
/// };
/// # Ok::<(), http::uri::InvalidUri>(())
/// ```
///
/// Nor with both left to a default, since there is none:
///
/// ```compile_fail,E0277
/// use firstorder_outward::{Question, Redirects, called};
///
/// let question = Question {
///     called: called!(GET, "/things/{thing}"),
///     address: "https://forge.example/things/7".parse()?,
///     headers: http::HeaderMap::new(),
///     body: bytes::Bytes::new(),
///     redirects: Redirects::None,
///     ..Default::default()
/// };
/// # Ok::<(), http::uri::InvalidUri>(())
/// ```
pub struct Question {
    /// Its method, which is any but `CONNECT`, and what its span says that it asks, as [`called!`](crate::called) writes them.
    pub called: Called,
    /// Where it goes: an address that [`may_be_asked`](crate::may_be_asked). No log line and no failure holds it.
    pub address: Uri,
    /// The headers that it is asked with. The server's name and the body's length are added to them.
    pub headers: HeaderMap,
    /// Its body, empty where it has none.
    pub body: Bytes,
    /// How long the whole may take, from the first look for the server to the last byte of the answer, a redirect among it.
    pub longest: Duration,
    /// How many bytes of an answer's body are read at the most. One more, and there is no answer.
    pub greatest: usize,
    /// Whether an answer that leads elsewhere is followed.
    pub redirects: Redirects,
}

/// Whether an answer that leads elsewhere, by one of the statuses 301, 302, 303, 307 and 308 with a `location`, is followed. One that is not followed is the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Redirects {
    /// It is not.
    None,
    /// It is, once, and only where it leads to the server that was asked, so that what the question carries, a token among it, never reaches another. A second one is the answer. A question by another method than `GET` is asked at no second address, since it may have done its work at the first.
    OnceOnTheSameServer,
}

impl Question {
    /// Returns the question as it is sent to `address`.
    pub(crate) fn sent_to(&self, address: Uri) -> Request<Full<Bytes>> {
        let mut request = Request::new(Full::new(self.body.clone()));
        *request.method_mut() = self.called.method.clone();
        *request.uri_mut() = address;
        *request.headers_mut() = self.headers.clone();
        request
    }

    /// Returns where an answer of `status` with `headers` leads the question, where it is followed.
    pub(crate) fn led_on(&self, status: StatusCode, headers: &HeaderMap) -> Option<Uri> {
        let followed = match self.redirects {
            Redirects::None => false,
            Redirects::OnceOnTheSameServer => self.called.method == Method::GET,
        };
        let leads = [
            StatusCode::MOVED_PERMANENTLY,
            StatusCode::FOUND,
            StatusCode::SEE_OTHER,
            StatusCode::TEMPORARY_REDIRECT,
            StatusCode::PERMANENT_REDIRECT,
        ]
        .contains(&status);
        if followed && leads {
            led(&self.address, headers.get(LOCATION)?.to_str().ok()?)
        } else {
            None
        }
    }
}
