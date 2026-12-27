// SPDX-License-Identifier: Apache-2.0
//! The build of Postgres for a machine, and its archive, fetched, checked and unpacked, as a caller asks for them. No program of an archive is run, and nothing past the loopback address is asked.

#[cfg(test)]
mod builds;
#[cfg(test)]
mod cache;
#[cfg(test)]
mod entries;
#[cfg(test)]
mod fetch;
#[cfg(test)]
mod given;
#[cfg(test)]
mod platform;
#[cfg(test)]
mod proxy;
