// SPDX-License-Identifier: Apache-2.0
//! What a call is named by: its method and the template of its path, on a span of its caller's.

use http::Method;
use tracing::Span;

/// A call as its caller names it: its method, and its span, which [`called!`](crate::called) opens. The call ends the span.
#[must_use]
pub struct Called {
    /// The method that it is asked by.
    pub(crate) method: Method,
    /// Its span, on which the server is recorded, and the answer's status and the failure's type once known.
    pub(crate) span: Span,
}

impl Called {
    /// Returns the call by `method` whose span is `span`, which [`called!`](crate::called) alone calls, since a span with other fields would record nothing of the answer.
    #[doc(hidden)]
    pub const fn on(method: Method, span: Span) -> Self {
        Self { method, span }
    }
}

/// Names a call by its method and the template of its path, as the system's own documentation writes it, with no value of what is asked: `called!(GET, "/repos/{owner}/{repo}")`.
///
/// It opens the call's span, at `debug`, since a call outward is detail that an operator asks for. The span is named, and its fields named, as OpenTelemetry's semantic conventions name those of a client of HTTP: `GET /repos/{owner}/{repo}`, with the template as `url.template` in place of the address that is asked. It is a macro because a span's name is a constant of the place where the span is opened, and that place is the caller's: its crate is the span's target.
#[macro_export]
macro_rules! called {
    ($method:ident, $path:literal) => {
        $crate::Called::on(
            $crate::http::Method::$method,
            $crate::tracing::debug_span!(
                concat!(stringify!($method), " ", $path),
                "http.request.method" = stringify!($method),
                "server.address" = $crate::tracing::field::Empty,
                "server.port" = $crate::tracing::field::Empty,
                "url.template" = $path,
                "http.response.status_code" = $crate::tracing::field::Empty,
                "error.type" = $crate::tracing::field::Empty,
            ),
        )
    };
}
