// SPDX-License-Identifier: Apache-2.0
//! What the program asks of AWS: a region and a login, as each is read; a database's login token, held to the tokens that the SDK publishes; the key service, answered in its place by the SDK's replay client, a signature turned and a public key read on published values, and each failure; the chains that stand in for a workload's, and the span of an ask of one; and what no form of a value or a failure, and no line of the log, writes.

#[cfg(test)]
mod chain;
#[cfg(test)]
mod failures;
#[cfg(test)]
mod given;
#[cfg(test)]
mod keys;
#[cfg(test)]
mod login;
#[cfg(test)]
mod public_key;
#[cfg(test)]
mod region;
#[cfg(test)]
mod secrets;
#[cfg(test)]
mod signature;
#[cfg(test)]
mod spans;
#[cfg(test)]
mod token;
