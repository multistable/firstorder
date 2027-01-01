// SPDX-License-Identifier: Apache-2.0
//! The routes (of an installation), as a port of the cell's and of no organisation's: which organisation an installation (of an app) belongs to, read before any organisation is known.

use std::future::Future;

use wire::access::OrganisationId;

use crate::Failure;

/// An app of the program's at an outside service, which is what the service knows the program as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum App {
    /// The app at GitHub.
    GitHub,
}

impl App {
    /// Every app.
    pub const ALL: [Self; 1] = [Self::GitHub];

    /// Returns the app's word, which a route's row writes.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::GitHub => "github",
        }
    }

    /// Returns the app that `word` writes; none where it is no app's.
    #[must_use]
    pub fn read(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|each| each.word() == word)
    }
}

/// An installation (of an app), as what the service sends names it: the app, and the service's own id for it, as text. One function makes it, so that no text that the service never wrote is taken for an id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installation {
    /// The app that it is an installation of.
    app: App,
    /// The service's own id for it, as the service writes it.
    id: String,
}

impl Installation {
    /// Returns the installation of `app` that its service numbers `number`: its id is the number's digits. A maker from a text comes with the first service whose ids are texts.
    #[must_use]
    pub fn numbered(app: App, number: u64) -> Self {
        Self {
            app,
            id: number.to_string(),
        }
    }

    /// Returns the app that it is an installation of.
    #[must_use]
    pub const fn app(&self) -> App {
        self.app
    }

    /// Returns the service's own id for it.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
}

/// The routes that the cell keeps, bound to no organisation: one for an app and a service's id at the most, so that no installation is two organisations'. It reads them, and keeps none: one is kept as its installation is bound, by [`Installations::bind_installation`](crate::Installations::bind_installation), in a unit of the organisation's.
pub trait Routes: Send + Sync {
    /// Returns the organisation that `installation` belongs to; none where no route of it is kept, and none where that organisation was removed, so that its caller cannot tell the two apart.
    ///
    /// # Errors
    ///
    /// [`Failure::Corrupt`] where the row does not read; [`Failure::Busy`] or [`Failure::Lost`] as anywhere.
    fn route(
        &self,
        installation: &Installation,
    ) -> impl Future<Output = Result<Option<OrganisationId>, Failure>> + Send;
}
