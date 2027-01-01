// SPDX-License-Identifier: Apache-2.0
//! The routes (of an installation) on Postgres, read on a database bound to no organisation.

use access_ports::{Failure, Installation, Routes};
use pg::Database;
use wire::access::OrganisationId;

use crate::bound;
use crate::failures::{of, read};

/// The routes of the cell whose shape [`migrate`](crate::migrate) made. The program reads them as the callers' database role. The platform's keeps one as an installation is bound, by [`PostgresStore`](crate::PostgresStore), and reads one there alone.
pub struct PostgresRoutes {
    /// The database, bound to no organisation, whose connections its transactions take.
    database: Database,
}

impl PostgresRoutes {
    /// Returns the routes that `database`, which is bound to no organisation, keeps.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }

    /// Returns the organisation that the row of `installation` names, whether or not it was removed; none where there is no such row.
    ///
    /// # Errors
    ///
    /// As [`Routes::route`]'s.
    async fn named(&self, installation: &Installation) -> Result<Option<OrganisationId>, Failure> {
        let mut reading = self.database.begin().await.map_err(read)?;
        reading.read_only().await.map_err(read)?;
        let organisation = sqlx::query_scalar!(
            r#"SELECT organisation::text AS "organisation!" FROM routes
            WHERE app = $1 AND installation = $2"#,
            installation.app().word(),
            installation.id()
        )
        .fetch_optional(reading.connection())
        .await
        .map_err(|error| of(&error))?;
        reading.finish().await.map_err(read)?;
        let Some(organisation) = organisation else {
            return Ok(None);
        };
        let organisation = organisation
            .parse()
            .map_err(|refusal: wire::Refusal| Failure::Corrupt(refusal.to_string()))?;
        Ok(Some(organisation))
    }
}

impl Routes for PostgresRoutes {
    async fn route(&self, installation: &Installation) -> Result<Option<OrganisationId>, Failure> {
        let Some(organisation) = self.named(installation).await? else {
            return Ok(None);
        };
        // An organisation's row, which says whether it was removed, is reached in its own
        // transactions alone, and none is known until the route is read: so this is a second
        // one. It reads the route again beside that row, so that both are of one moment.
        let bound = bound(self.database.clone(), &organisation);
        let mut reading = bound.begin().await.map_err(read)?;
        reading.read_only().await.map_err(read)?;
        let stands = sqlx::query_scalar!(
            r#"SELECT true AS "stands!" FROM routes
            JOIN organisations ON organisations.id = routes.organisation
            WHERE app = $1 AND installation = $2 AND organisation = $3::text AND removed IS NULL"#,
            installation.app().word(),
            installation.id(),
            organisation.as_str()
        )
        .fetch_optional(reading.connection())
        .await
        .map_err(|error| of(&error))?;
        reading.finish().await.map_err(read)?;
        Ok(stands.map(|_| organisation))
    }
}
