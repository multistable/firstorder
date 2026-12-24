// SPDX-License-Identifier: Apache-2.0
//! What the program asks of AWS: a region and a login, as each is read; a database's login token, held to the tokens that the SDK publishes; and what no form of a value or a failure writes.

#[cfg(test)]
mod login;
#[cfg(test)]
mod region;
#[cfg(test)]
mod secrets;
#[cfg(test)]
mod token;
