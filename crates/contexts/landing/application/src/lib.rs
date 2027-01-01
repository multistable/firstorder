// SPDX-License-Identifier: Apache-2.0
//! Landing's use cases, as a context above reaches them: the pulls that a card's links name, read from the forge in one asking, outside any unit, and the state of each that the card's log is owed; which pull a delivery that the forge sent is of; and the forge tokens of the program's app.
//!
//! [`Landing`] is one value, which the host builds with its forge, so that a caller holds no port of landing's. [`Landing::read`] asks the forge, and answers an [`Asking`], which the caller keeps until its unit and asks, link by link, [`Asking::owed`], with the state that the log's last line of the link's pull holds; [`Asking::reached`] says whether the asking reached a link, and [`Asking::failed`] the failure (of the forge) that ended it, where the forge itself failed. [`Landing::hear`] reads what the forge sent, and asks it nothing: it answers, as [`Heard`], the pull that something was done to. Landing opens no unit, takes no store and writes no line: the caller writes what is owed. Under the feature `testing`, `testing` holds the one stand-in for the forge, which the tests of landing and of the parts above it build landing over.
//!
//! [`AppTokens`] is another value, which the host builds with the tokens of its forge. [`AppTokens::mint`] has the forge make a token (of an installation) with the rights of the session that it is for, and [`AppTokens::revoke`] has it end one. It keeps none: whoever asked for a token holds it.

mod asking;
mod hearing;
mod landing;
#[cfg(feature = "testing")]
pub mod testing;
mod tokens;

pub use asking::Asking;
pub use hearing::Heard;
pub use landing::Landing;
pub use landing_domain::{
    CardWrites, ForgeToken, InstallationId, NotRepositories, RepositoryId, TokenRepositories,
};
pub use landing_ports::{Failed, Unminted, Unrevoked};
pub use tokens::AppTokens;
