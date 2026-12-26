// SPDX-License-Identifier: Apache-2.0
//! Access's use cases, each on the store that it is handed: an organisation's making, in a unit that the store begins and finishes; the first token, in the unit of the board's store that its caller began; and a token's bearer, outside any unit, once [`token_at`] has held the token to the organisation that the request's address names, with [`no_organisation`], the one refusal of an address that names none of the caller's.
//!
//! A caller reaches through here what the use cases take and answer: what an organisation is made from, a token and its type, a person's address and each actor's role, the store's port and its failure.

mod bearer;
mod first;
mod organisation;

pub use access_domain::{Email, Token, TokenType, owners, role, roles};
pub use access_ports::{Failure, NewOrganisation, Store};
pub use bearer::{Bearer, NoBearer, bearer, no_organisation, token_at};
pub use first::{First, first_token};
pub use organisation::{Made, make_organisation};
