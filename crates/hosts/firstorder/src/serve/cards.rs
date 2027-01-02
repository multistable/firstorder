// SPDX-License-Identifier: Apache-2.0
//! What the read of why a card waits, and that of how an organisation stands, run on in the program that serves them: the board's store and access's of the organisation that a request's token is of, and flow's of what no line (of the log) says of a card and of the organisation's pause, on one database bound to that organisation.

use flow_application::CardParts;
use flow_infrastructure::PostgresAttempts;
use pg::Bound;
use wire::access::OrganisationId;

/// What the readers of one organisation's cards ask, and whoever asks how it stands, as the program runs it.
pub(super) type Cards = CardParts<
    access_infrastructure::PostgresStore,
    board_infrastructure::PostgresStore,
    PostgresAttempts,
>;

/// Returns what makes what is asked of an organisation's cards, and of how it stands, on the database that `bind` binds to that organisation, as the two endpoints ask it for each request. It asks the database nothing.
pub(super) fn each(
    bind: impl Fn(&OrganisationId) -> Bound + Clone + Send + Sync + 'static,
) -> impl Fn(&OrganisationId) -> Cards + Clone + Send + Sync + 'static {
    move |organisation| {
        let bound = bind(organisation);
        CardParts {
            organisation: organisation.clone(),
            access: access_infrastructure::PostgresStore::new(bound.clone()),
            board: board_infrastructure::PostgresStore::new(bound.clone()),
            readers: PostgresAttempts::new(bound),
        }
    }
}
