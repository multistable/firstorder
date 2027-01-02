// SPDX-License-Identifier: Apache-2.0
//! Landing's use cases, as a context above reaches them: the pulls that a card's links name, read from the forge in one asking, outside any unit, and the state of each that the card's log is owed; the pulls of a card's branch; what came on a card's own pull since it was last told; which pull a delivery that the forge sent is of; the forge tokens of the program's app; whose an installation of that app is; and what is told of what guards a repository.
//!
//! [`Landing`] is one value, which the host builds with its forge, so that a caller holds no port of landing's. [`Landing::read`] asks the forge, and answers an [`Asking`], which the caller keeps until its unit and asks, link by link, [`Asking::owed`], with the state that the log's last line of the link's pull holds; [`Asking::reached`] says whether the asking reached a link, and [`Asking::failed`] the failure (of the forge) that ended it, where the forge itself failed. [`Landing::of_branch`] asks for the pulls of a branch, and [`Landing::came`] for what stands on one pull, and answers, as [`Came`], each [`News`] that was not [`Told`] before, with whether it wakes the card's agent; nothing calls either yet. [`Landing::hear`] reads what the forge sent, and asks it nothing: it answers, as [`Heard`], the pull that something was done to. It opens no unit, takes no store and writes no line: the caller writes what is owed. Under the feature `testing`, `testing` holds the one stand-in for the forge, which the tests of landing and of the parts above it build landing over.
//!
//! [`Receiving`] is what takes a delivery in, for the endpoint that the forge sends it to, and [`ReceivingParts`] is the one that the host fills: it tells the forge's delivery from anyone else's, asks access whose it is, and keeps in that organisation's inbox, which is the board's, one that names a pull. It answers what became of the delivery, [`Received`], or which store failed, [`Failure`]. It holds the secret that the forge signs with and no [`Landing`], and so no credential at the forge.
//!
//! [`AppTokens`] is another value, which the host builds with the tokens of its forge. [`AppTokens::mint`] has the forge make a token (of an installation) with the rights of the session that it is for, and [`AppTokens::revoke`] has it end one. It keeps none: whoever asked for a token holds it. [`AppTokens::covers`] asks whether an installation covers a repository, which it is given by name or by number, as [`AskedRepository::of`] says, and answers that repository as the forge says it now, or why it does not say so, [`Uncovered`]; the token by which the forge says it is told to nobody, and nothing calls it yet. Under the feature `testing`, `testing` holds the stand-in that answers it.
//!
//! [`AppExchange`] is a third, which the host builds with the exchange (of a code) at its forge. [`AppExchange::owned`] gives the forge the code that a person's browser brought back, and answers what the forge says of an installation whose account that person owns, [`Owned`], or why it does not say so, [`Unowned`], with whether the code is spent. Under the feature `testing`, `testing` holds its stand-in too.
//!
//! [`guards`] asks the forge, through a port of its own, what guards each of several repositories, and answers the lines that tell it. The host alone calls it, for whoever sets the program up.

mod asking;
mod exchange;
mod guards;
mod hearing;
mod landing;
mod receiving;
#[cfg(feature = "testing")]
pub mod testing;
mod tokens;

pub use access_application::App;
pub use asking::Asking;
pub use exchange::AppExchange;
pub use guards::guards;
pub use hearing::Heard;
pub use landing::Landing;
pub use landing_domain::{
    AccountId, AccountSort, AskedRepository, Came, CardWrites, CoveredRepository, Covers,
    ForgeToken, InstallationAccount, InstallationId, News, NotRepositories, RepositoryId,
    TokenRepositories, Told, WordKind, WordNumber,
};
pub use landing_ports::{
    Failed, ForgeCode, Owned, Uncovered, Unminted, Unowned, Unrevoked, Unverified,
};
pub use receiving::{Failure, Received, Receiving, ReceivingParts};
pub use tokens::AppTokens;
