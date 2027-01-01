// SPDX-License-Identifier: Apache-2.0
//! Landing's use cases, as a context above reaches them: the pulls that a card's links name, read from the forge in one asking, outside any unit, and the state of each that the card's log is owed; the pulls of a card's branch; what came on a card's own pull since it was last told; and which pull a delivery that the forge sent is of.
//!
//! [`Landing`] is one value, which the host builds with its forge, so that a caller holds no port of landing's. [`Landing::read`] asks the forge, and answers an [`Asking`], which the caller keeps until its unit and asks, link by link, [`Asking::owed`], with the state that the log's last line of the link's pull holds; [`Asking::reached`] says whether the asking reached a link, and [`Asking::failed`] the failure (of the forge) that ended it, where the forge itself failed. [`Landing::of_branch`] asks for the pulls of a branch, and [`Landing::came`] for what stands on one pull, and answers, as [`Came`], each [`News`] that was not [`Told`] before, with whether it wakes the card's agent; nothing calls either yet. [`Landing::hear`] reads what the forge sent, and asks it nothing: it answers, as [`Heard`], the pull that something was done to. Landing opens no unit, takes no store and writes no line: the caller writes what is owed. Under the feature `testing`, `testing` holds the one stand-in for the forge, which the tests of landing and of the parts above it build landing over.

mod asking;
mod hearing;
mod landing;
#[cfg(feature = "testing")]
pub mod testing;

pub use asking::Asking;
pub use hearing::Heard;
pub use landing::Landing;
pub use landing_domain::{Came, News, Told, WordKind, WordNumber};
pub use landing_ports::Failed;
