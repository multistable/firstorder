// SPDX-License-Identifier: Apache-2.0
//! What the endpoint of a turn host runs on in the program that serves it: the board's store of the organisation that a request's token is of, and flow's of its turns' attempts, on one database bound to that organisation.

use flow_application::TurnParts;
use flow_infrastructure::PostgresAttempts;
use pg::Bound;
use wire::access::OrganisationId;

/// What the turn hosts of one organisation ask, as the program runs it.
pub(super) type Hosts = TurnParts<board_infrastructure::PostgresStore, PostgresAttempts>;

/// Returns what makes what an organisation's turn hosts ask, on the database that `bind` binds to that organisation, as the endpoint asks it for each request.
pub(super) fn each(
    bind: impl Fn(&OrganisationId) -> Bound + Clone + Send + Sync + 'static,
) -> impl Fn(&OrganisationId) -> Hosts + Clone + Send + Sync + 'static {
    move |organisation| {
        let bound = bind(organisation);
        TurnParts {
            board: board_infrastructure::PostgresStore::new(bound.clone()),
            hosts: PostgresAttempts::new(bound),
        }
    }
}
