// SPDX-License-Identifier: Apache-2.0
//! The span of a call outward: the faults of LOG-007, and the spans that keep the rule, a call's to a database and one over HTTP.

/// Opens the span of a call outward, a field named by a name that the list does not hold.
pub fn called_by_an_old_name() {
    // The fault of LOG-007: `http.method` is no name of the list.
    let _span = tracing::info_span!("GET", "http.method" = "GET");
}

/// Opens the span of a call outward, a field's dotted name written as identifiers.
pub fn called_by_identifiers() {
    // The fault of LOG-007: a dotted name written as identifiers, which the list cannot read whole.
    let _span = tracing::info_span!("GET", http.request.method = "GET");
}

/// Counts the bytes of `path` in a span whose field's dotted name is written as identifiers.
// The fault of LOG-007: a dotted name in `fields(…)`, written as identifiers.
#[tracing::instrument(skip_all, fields(http.method = "GET"))]
#[must_use]
pub fn instrumented_by_identifiers(path: &str) -> usize {
    path.len()
}

/// Records the status of a call outward on its span, by a name that the list does not hold.
pub fn recorded_by_an_old_name(span: &tracing::Span) {
    // The fault of LOG-007: `http.status_code` is no name of the list.
    span.record("http.status_code", 200);
}

/// Returns the span of a call outward in a list that a macro makes, a field named by a name that the list does not hold.
#[must_use]
pub fn called_in_a_list() -> Vec<tracing::Span> {
    // The fault of LOG-007: a span's macro among another macro's tokens, by a name that the list does not hold.
    vec![tracing::info_span!("GET", "http.method" = "GET")]
}

/// Opens the span of a call outward through a macro of its own, a field named by a name that the list does not hold.
pub fn called_through_a_macro() {
    macro_rules! called {
        () => {
            // The fault of LOG-007: a span's macro in the body of `macro_rules!`, by a name that the list does not hold.
            tracing::info_span!("GET", "http.method" = "GET")
        };
    }
    let _span = called!();
}

/// Opens the span of a call outward, a field named by a raw string that the list does not hold.
pub fn called_by_a_raw_string() {
    // The fault of LOG-007: a raw string, by a name that the list does not hold.
    let _span = tracing::info_span!("GET", r"http.method" = "GET");
}

/// Opens the span of a call to a database, a field for the text of its statement, whose name the list does not hold.
pub fn queried_with_its_text(statement: &str) {
    // The fault of LOG-007: `db.query.text` is no name of the list, so that no span holds a statement by that name.
    let _span = tracing::debug_span!("postgresql", "db.query.text" = statement);
}

/// Records the text of a statement on the span of a call to a database, by a name that the list does not hold.
pub fn recorded_with_its_text(span: &tracing::Span, statement: &str) {
    // The fault of LOG-007: `db.statement` is no name of the list.
    span.record("db.statement", statement);
}

/// Opens the span of a call to a database at `debug`, named by its system, and records the code of its failure, each field named by a string that the list holds.
pub fn queried(code: &str) {
    let span = tracing::debug_span!(
        "postgresql",
        "db.system.name" = "postgresql",
        "db.namespace" = "served",
        "db.response.status_code" = tracing::field::Empty,
        "error.type" = tracing::field::Empty
    );
    span.record("db.response.status_code", code);
    span.record("error.type", code);
}

/// Opens the span of a call outward at `debug`, named by its method and its path's template, and records its status, each field named by a string that the list holds.
pub fn called(status: u16) {
    let span = tracing::debug_span!(
        "GET /status",
        "http.request.method" = "GET",
        "url.template" = "/status",
        "server.port" = 443_u16,
        "http.response.status_code" = tracing::field::Empty
    );
    span.record("http.response.status_code", status);
}
