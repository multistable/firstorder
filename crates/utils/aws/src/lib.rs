// SPDX-License-Identifier: Apache-2.0
//! What the program asks of AWS, through its SDK, which decides nothing and knows no part of the program: a database's login token, signed for a login with the credentials and at the time that its caller gives.

mod credentials;
mod login;
mod region;
mod token;

pub use credentials::Credentials;
pub use login::{Login, NoHost};
pub use region::{NoRegion, Region};
pub use token::{Token, Unsigned};
