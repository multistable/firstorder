// SPDX-License-Identifier: Apache-2.0
//! What the program asks of AWS, through its SDK, which decides nothing and knows no part of the program: a database's login token, signed for a login with the credentials and at the time that its caller gives; a key's signature of a digest by the key service, as the service gives it and in the fixed form that a JSON web token signed with ES256 carries, and the key's public key; and the chain that finds a workload's credentials.

mod chain;
mod credentials;
mod failure;
mod https;
mod keys;
mod login;
mod public_key;
mod region;
mod signature;
mod token;

pub use chain::{Chain, NoCredentials};
pub use credentials::Credentials;
pub use failure::Failure;
pub use https::Https;
pub use keys::{Digest, Key, Keys, NoKey};
pub use login::{Login, NoHost};
pub use public_key::{NoPublicKey, PublicKey};
pub use region::{NoRegion, Region};
pub use signature::{NoSignature, Signature};
pub use token::{Token, Unsigned};
