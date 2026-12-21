// SPDX-License-Identifier: Apache-2.0
//! Landing's ports: the forge, which landing reads through [`Forge`], each pull as found, or the failure (of the forge) that says why it was not found.
//!
//! Nothing here knows a forge: an `infrastructure` meets the port, and landing's application calls it.

mod failure;
mod forge;
mod found;

pub use failure::Failure;
pub use forge::Forge;
pub use found::{Found, State};
