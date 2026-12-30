// SPDX-License-Identifier: Apache-2.0
//! Whose what an outside service sends is: the organisation that an installation (of an app) belongs to, found before any organisation is known.

use access_ports::{Failure, Installation, Routes};
use wire::access::OrganisationId;

/// Returns the organisation that `installation` belongs to, by the route that `routes` keeps; none where it keeps none, and none where that organisation was removed, which nothing tells apart from the first. It judges nobody: its caller answers for the installation's name having come from the service itself.
///
/// # Errors
///
/// The port's failure, as [`Routes::route`] says.
pub async fn route_of<R: Routes>(
    routes: &R,
    installation: &Installation,
) -> Result<Option<OrganisationId>, Failure> {
    routes.route(installation).await
}
