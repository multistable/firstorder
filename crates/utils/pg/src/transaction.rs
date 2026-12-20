// SPDX-License-Identifier: Apache-2.0
//! One transaction, whose writes are kept together or lost together.

use sqlx::{PgConnection, Postgres};

use crate::Failure;

/// One transaction: all of its writes are kept by [`Transaction::finish`], or lost when it is dropped.
pub struct Transaction {
    /// The driver's transaction, which rolls back when it is dropped.
    inner: sqlx::Transaction<'static, Postgres>,
}

impl Transaction {
    /// Returns the transaction that the driver began.
    pub(crate) const fn new(inner: sqlx::Transaction<'static, Postgres>) -> Self {
        Self { inner }
    }

    /// Returns the connection that its statements run on: the driver's own, one of the two types of the driver that this crate hands on, so that a store runs its queries in the transaction.
    pub fn connection(&mut self) -> &mut PgConnection {
        &mut self.inner
    }

    /// Keeps all that it wrote, and answers once the server has.
    ///
    /// # Errors
    ///
    /// [`Failure::Lost`] where the connection went before the server answered, which leaves it unknown whether the transaction was kept; and any other failure that the server reported, after which nothing of it was kept.
    pub async fn finish(self) -> Result<(), Failure> {
        self.inner
            .commit()
            .await
            .map_err(|error| Failure::of(&error))
    }
}
