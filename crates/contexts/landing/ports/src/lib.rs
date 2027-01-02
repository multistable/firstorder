// SPDX-License-Identifier: Apache-2.0
//! Landing's ports: the forge, which landing reads through [`Forge`], each pull as found, or the failure (of the forge) that says why it was not found, in the published language's shapes, the pulls of a branch, what stands on a pull and whether a person may write to a repository, and what a delivery that the forge sent says, or by [`Unreadable`] why its body did not read; the forge's deliveries as they arrive, which [`Deliveries`] tells from anyone else's and reads, or says by [`Unverified`] why one is not taken for the forge's; and [`Failed`], the failure that ends an asking, which [`Failed::of`] alone sorts from a missing pull; and the forge as the program's app asks it, through [`ForgeTokens`], for a forge token (of an installation), or by [`Unminted`] why there is none, to end one, or by [`Unrevoked`] why it did not, and whether an installation covers a repository, or by [`Uncovered`] why it does not say so; and, through [`Exchange`], whose an installation is, or by [`Unowned`] why it is not said to be the person's who asks; and, through [`Guards`], what guards a repository.
//!
//! Nothing here knows a forge: an `infrastructure` meets each port, and landing's application calls it. Under the feature `suite`, `suite` holds the clauses that every forge, a stand-in among them, is held to.

mod app;
mod deliveries;
mod failed;
mod forge;
mod guards;
mod tokens;
mod unreadable;

pub use app::{Exchange, ForgeCode, Owned, Unowned};
pub use deliveries::{Deliveries, Unverified};
pub use failed::Failed;
pub use forge::Forge;
pub use guards::Guards;
pub use tokens::{ForgeTokens, Uncovered, Unminted, Unrevoked};
pub use unreadable::Unreadable;

#[cfg(feature = "suite")]
pub mod suite;
