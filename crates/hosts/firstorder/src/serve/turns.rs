// SPDX-License-Identifier: Apache-2.0
//! What the endpoints of a turn host run on in the program that serves them: the stores of the organisation that a request's token is of, access's and the board's, by which a turn reads its card and acts on it, and flow's of its turns' attempts and of its pause, on one database bound to that organisation; and the keys that sign a token that is given anew.

use flow_application::TurnParts;
use flow_infrastructure::{PostgresAttempts, PostgresPools};
use pg::Bound;
use wire::access::OrganisationId;

use super::signing::Keys;
use crate::machine::drawn;

/// What the turn hosts of one organisation ask, as the program runs it.
pub(super) type Hosts = TurnParts<
    access_infrastructure::PostgresStore,
    board_infrastructure::PostgresStore,
    PostgresPools,
    PostgresAttempts,
    Keys,
>;

/// Returns what makes what an organisation's turn hosts ask, on the database that `bind` binds to that organisation, its attempt tokens signed by `keys`, as the endpoints ask it for each request.
pub(super) fn each(
    bind: impl Fn(&OrganisationId) -> Bound + Clone + Send + Sync + 'static,
    keys: Keys,
) -> impl Fn(&OrganisationId) -> Hosts + Clone + Send + Sync + 'static {
    move |organisation| {
        let bound = bind(organisation);
        TurnParts {
            organisation: organisation.clone(),
            access: access_infrastructure::PostgresStore::new(bound.clone()),
            agent: drawn().ok(),
            board: board_infrastructure::PostgresStore::new(bound.clone()),
            pools: PostgresPools::new(bound.clone()),
            hosts: PostgresAttempts::new(bound),
            signatures: keys.clone(),
        }
    }
}
