// SPDX-License-Identifier: Apache-2.0
//! Whose an installation of the program's app is, as one value over the port that the host built it with.

use std::pin::Pin;

use landing_domain::InstallationId;
use landing_ports::{Exchange, ForgeCode, Owned, Unowned};

/// The exchange (of a code), as [`AppExchange`] holds it: [`Exchange`], its answer boxed, so that the value names no forge's type.
trait HeldExchange: Send + Sync {
    /// Exchanges `code`, as [`Exchange::exchange`] does.
    fn exchanged<'a>(
        &'a self,
        code: &'a ForgeCode,
        installation: InstallationId,
    ) -> Pin<Box<dyn Future<Output = Result<Owned, Unowned>> + Send + 'a>>;
}

impl<T: Exchange> HeldExchange for T {
    fn exchanged<'a>(
        &'a self,
        code: &'a ForgeCode,
        installation: InstallationId,
    ) -> Pin<Box<dyn Future<Output = Result<Owned, Unowned>> + Send + 'a>> {
        Box::pin(self.exchange(code, installation))
    }
}

/// The exchange (of a code) for the program's app, as a context above asks for it: one question, and one answer that says whose an installation is, or why that is not said.
pub struct AppExchange {
    /// The port that asks the forge.
    exchange: Box<dyn HeldExchange>,
}

impl AppExchange {
    /// Returns the exchange over `exchange`.
    #[must_use]
    pub fn new(exchange: impl Exchange + 'static) -> Self {
        Self {
            exchange: Box::new(exchange),
        }
    }

    /// Exchanges `code`, and returns what the forge says of `installation`, whose account the person owns who brought the code back. It asks the forge several questions, so its caller holds no unit meanwhile; and a code is worth something once, so one that answered is not asked with again.
    ///
    /// # Errors
    ///
    /// The case of [`Unowned`] that holds.
    pub async fn owned(
        &self,
        code: &ForgeCode,
        installation: InstallationId,
    ) -> Result<Owned, Unowned> {
        self.exchange.exchanged(code, installation).await
    }
}
