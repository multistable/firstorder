// SPDX-License-Identifier: Apache-2.0
//! Landing, as one value over the forge that the host built it with.

use std::pin::Pin;

use landing_domain::Said;
use landing_ports::{Forge, Unreadable};
use wire::board::LinkAdded;
use wire::landing::{DeliveryArrival, EventName, ForgeFailure, PullFound, PullRef};

use crate::Heard;
use crate::asking::{Asking, named};

/// What one asking of the forge answers, as [`Forge::read`] gives it.
type Answers = Vec<Result<PullFound, ForgeFailure>>;

/// The forge, as [`Landing`] holds it: [`Forge`], its answer boxed, so that the value names no forge's type.
trait HeldForge: Send + Sync {
    /// Returns what the forge holds now of each of `pulls`, in their order.
    fn ask<'a>(
        &'a self,
        pulls: &'a [PullRef],
    ) -> Pin<Box<dyn Future<Output = Answers> + Send + 'a>>;

    /// Returns what the delivery (of the forge) says whose event is `event` and whose body is `body`, as [`Forge::told`] does.
    ///
    /// # Errors
    ///
    /// As [`Forge::told`] fails.
    fn say(&self, event: &EventName, body: &str) -> Result<Said, Unreadable>;
}

impl<F: Forge> HeldForge for F {
    fn ask<'a>(
        &'a self,
        pulls: &'a [PullRef],
    ) -> Pin<Box<dyn Future<Output = Answers> + Send + 'a>> {
        Box::pin(self.read(pulls))
    }

    fn say(&self, event: &EventName, body: &str) -> Result<Said, Unreadable> {
        self.told(event, body)
    }
}

/// Landing, as a context above reaches it: its use cases over the forge that the host built it with.
pub struct Landing {
    /// The forge.
    forge: Box<dyn HeldForge>,
}

impl Landing {
    /// Returns landing over `forge`.
    #[must_use]
    pub fn new(forge: impl Forge + 'static) -> Self {
        Self {
            forge: Box::new(forge),
        }
    }

    /// Reads the pulls that `links` name, as law 13 says: those of the kind `pull` whose address is written as a pull is, each pull once, in one asking of the forge, in the order first named. A pull not found is kept as none; the first answer that the forge itself failed ends the asking, as [`Asking::failed`] says.
    pub async fn read<'a>(&self, links: impl IntoIterator<Item = &'a LinkAdded> + Clone) -> Asking {
        let pulls = asked(links.clone());
        let answers = self.ask(&pulls).await;
        Asking::answered(links, pulls.into_iter().zip(answers))
    }

    /// Asks the forge for `pulls`, in one asking, and answers what it holds now of each, in their order, as its port gives it: the pull as found, or the failure (of the forge) that says why it was not found. It is what [`Landing::read`] asks, for a caller that names pulls and not links.
    pub async fn ask(&self, pulls: &[PullRef]) -> Vec<Result<PullFound, ForgeFailure>> {
        self.forge.ask(pulls).await
    }

    /// Hears `delivery`, a delivery that the forge sent, and says which pull something was done to. It asks the forge nothing, and says nothing of what was done: what the pull is now, the forge alone says.
    #[must_use]
    pub fn hear(&self, delivery: &DeliveryArrival) -> Heard {
        match self.forge.say(&delivery.event, &delivery.body) {
            Ok(said) => said.pull().cloned().map_or(Heard::NoPull, Heard::Pull),
            Err(Unreadable::NoObject | Unreadable::Missing(_) | Unreadable::Misshapen(_)) => {
                Heard::Unreadable
            }
        }
    }
}

/// Returns the pulls that `links` name, as [`Landing::read`] asks them: each once, in the order first named.
fn asked<'a>(links: impl IntoIterator<Item = &'a LinkAdded>) -> Vec<PullRef> {
    let mut pulls: Vec<PullRef> = Vec::new();
    for (_, pull) in named(links) {
        if !pulls.contains(&pull) {
            pulls.push(pull);
        }
    }
    pulls
}
