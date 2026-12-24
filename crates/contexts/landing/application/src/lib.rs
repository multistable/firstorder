// SPDX-License-Identifier: Apache-2.0
//! Landing's use cases, as a context above reaches them: the pulls that a card's links name, read from the forge in one asking, outside any unit, and the state of each that the card's log is owed.
//!
//! [`Landing`] is one value, which the host builds with its forge, so that a caller holds no port of landing's. [`Landing::read`] asks the forge, and answers a [`Read`], which the caller keeps until its unit and asks, link by link, [`Read::owed`], with the state that the log's last line of the link's pull holds; [`Read::reached`] says whether the asking reached a link, and [`Read::failed`] the failure (of the forge) that ended it, where the forge itself failed. Landing opens no unit, takes no store and writes no line: the caller writes what is owed. Under the feature `testing`, `testing` holds the one stand-in for the forge, which the tests of landing and of the parts above it build landing over.

mod landing;
mod read;
#[cfg(feature = "testing")]
pub mod testing;

pub use landing::Landing;
pub use landing_ports::Failed;
pub use read::Read;
