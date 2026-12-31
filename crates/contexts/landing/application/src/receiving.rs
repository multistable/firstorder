// SPDX-License-Identifier: Apache-2.0
//! A delivery (of the forge) taken in: told from anyone else's by its signature, given its organisation by the installation (of the forge's app) that it names, heard, and kept in that organisation's inbox where it names a pull. Whoever takes one in hands the bytes on as they arrived, and is told what became of them.

use std::future::Future;

use access_application::{App, Installation, Routes, route_of};
use board_application::{Arrival, Inbox, begin, finish, keep_arrivals};
use http::HeaderMap;
use landing_domain::InstallationId;
use landing_ports::{Deliveries, Unverified};
use wire::access::OrganisationId;
use wire::landing::DeliveryArrival;

use crate::Heard;

/// The taking in of the deliveries (of the forge) of one app of the program's, as one value that holds what it runs on: an endpoint calls it, and knows no store and no secret.
pub trait Receiving: Send + Sync {
    /// Returns the app whose deliveries it takes in.
    fn app(&self) -> App;

    /// Takes in the delivery whose headers are `headers` and whose body is `body`, byte for byte as it arrived, and says what became of it. Its steps are in one order, and the first that it does not pass answers it: its signature; its id and the name of its event; its envelope (of a delivery); the organisation of the installation (of the forge's app) that it names; and whether it names a pull. One that passes them all is kept, in a unit of its own; where the inbox holds one of the same id, that one stands as it was kept, and the answer is the same.
    ///
    /// The forge is asked nothing, and nothing is read of a delivery whose signature is not the forge's.
    ///
    /// # Errors
    ///
    /// [`Failure::Access`] where the organisation could not be looked up, and [`Failure::Board`] where the delivery could not be kept. The same delivery may be sent again after either, whether it was kept or not.
    fn receive(
        &self,
        headers: &HeaderMap,
        body: &[u8],
    ) -> impl Future<Output = Result<Received, Failure>> + Send;
}

/// What became of a delivery that was sent to the program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Received {
    /// It names a pull, and the inbox of this organisation holds it.
    Kept(OrganisationId),
    /// Nothing of it is kept: it names no pull. It is this organisation's, or none's, where it names no installation (of the forge's app).
    NoPull(Option<OrganisationId>),
    /// Nothing of it is kept: its body does not read.
    Unreadable {
        /// The organisation whose it is; none where the body does not say whose.
        organisation: Option<OrganisationId>,
        /// The path of the field at fault, which holds nothing of the body; none where the body is no JSON object.
        field: Option<&'static str>,
    },
    /// Nothing of it is kept: the installation that it names is no active organisation's.
    NoRoute(InstallationId),
    /// Nothing of it is kept: it is not the forge's, or carries no heading.
    Unverified(Unverified),
    /// Nothing of it is kept: its id is longer than the inbox keeps.
    LongId,
}

/// Why a delivery was not taken in, where nothing of it is at fault: a store failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Access's store failed as the delivery's organisation was looked up, so that nothing was kept.
    Access(access_application::Failure),
    /// The board's store failed as the delivery was kept, which it may have been, where the store was lost as the unit was finished.
    Board(board_application::Failure),
}

impl Failure {
    /// Returns whether the same delivery, sent again, may be taken in: a store was busy, or was lost, and says nothing of the delivery.
    #[must_use]
    pub const fn may_pass(&self) -> bool {
        match self {
            Self::Access(failure) => match failure {
                access_application::Failure::Busy | access_application::Failure::Lost => true,
                access_application::Failure::Misused(_)
                | access_application::Failure::Corrupt(_) => false,
            },
            Self::Board(failure) => match failure {
                board_application::Failure::Busy(_) | board_application::Failure::Lost => true,
                board_application::Failure::Raced
                | board_application::Failure::Misused(_)
                | board_application::Failure::Unread(_)
                | board_application::Failure::Corrupt(_) => false,
            },
        }
    }

    /// Returns the failure's code, a word that names the store and its case: what a line about the failure says of it.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Access(failure) => match failure {
                access_application::Failure::Busy => "access_busy",
                access_application::Failure::Lost => "access_lost",
                access_application::Failure::Misused(_) => "access_misused",
                access_application::Failure::Corrupt(_) => "access_corrupt",
            },
            Self::Board(failure) => failure.code(),
        }
    }
}

/// What the taking in of an app's deliveries runs on. The program fills it.
pub struct ReceivingParts<D, R, I> {
    /// The app whose deliveries they are.
    pub app: App,
    /// The deliveries as that app's forge sends them, by whoever holds the secret that it signs them with.
    pub deliveries: D,
    /// The routes, which say whose an installation (of an app) is.
    pub routes: R,
    /// What gives the board's store of one organisation, with its inbox. It is asked once for each delivery that is kept, so giving one must ask the database nothing.
    pub inbox: I,
}

impl<D, R, B, I> Receiving for ReceivingParts<D, R, I>
where
    D: Deliveries,
    R: Routes,
    B: Inbox,
    I: Fn(&OrganisationId) -> B + Send + Sync,
{
    fn app(&self) -> App {
        self.app
    }

    async fn receive(&self, headers: &HeaderMap, body: &[u8]) -> Result<Received, Failure> {
        let heading = match self.deliveries.proven(headers, body) {
            Ok(heading) => heading,
            Err(why) => return Ok(Received::Unverified(why)),
        };
        let envelope = match self.deliveries.envelope(heading, body) {
            Ok(envelope) => envelope,
            Err(unread) => {
                return Ok(Received::Unreadable {
                    organisation: None,
                    field: unread.field(),
                });
            }
        };
        let Some(number) = envelope.installation else {
            return Ok(Received::NoPull(None));
        };
        let installation = Installation::numbered(self.app, number.get());
        let routed = route_of(&self.routes, &installation)
            .await
            .map_err(Failure::Access)?;
        let Some(organisation) = routed else {
            return Ok(Received::NoRoute(number));
        };
        let Ok(body) = str::from_utf8(body) else {
            return Ok(Received::Unreadable {
                organisation: Some(organisation),
                field: None,
            });
        };
        let event = envelope.heading.event;
        match Heard::of(self.deliveries.told(&event, body)) {
            Heard::Pull(_) => {}
            Heard::NoPull => return Ok(Received::NoPull(Some(organisation))),
            Heard::Unreadable { field } => {
                return Ok(Received::Unreadable {
                    organisation: Some(organisation),
                    field,
                });
            }
        }
        let delivery = DeliveryArrival {
            event,
            body: body.to_owned(),
        };
        let id = envelope.heading.id.as_str();
        let Some(arrival) = Arrival::of_delivery(id, delivery, None) else {
            return Ok(Received::LongId);
        };
        self.keep(&organisation, arrival)
            .await
            .map_err(Failure::Board)?;
        Ok(Received::Kept(organisation))
    }
}

impl<D, R, B, I> ReceivingParts<D, R, I>
where
    D: Send + Sync,
    R: Send + Sync,
    B: Inbox,
    I: Fn(&OrganisationId) -> B + Send + Sync,
{
    /// Keeps `arrival` in the inbox of `organisation`, in a unit of its own.
    async fn keep(
        &self,
        organisation: &OrganisationId,
        arrival: Arrival,
    ) -> Result<(), board_application::Failure> {
        let board = (self.inbox)(organisation);
        let unit = begin(&board).await?;
        let unit = keep_arrivals(&board, unit, &[arrival]).await?;
        finish(&board, unit).await
    }
}
