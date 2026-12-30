// SPDX-License-Identifier: Apache-2.0
//! The commands, as a caller meets them.

#[cfg(test)]
mod cards;
#[cfg(test)]
mod cases;
#[cfg(test)]
mod census;
/// How a command opens its database, which `src/database.rs` reads of its line.
#[cfg(test)]
mod database {
    mod login;
}
/// The command that reads the feed, whose leaf's file stands in `src/feed/`.
#[cfg(test)]
mod feed {
    mod page;
}
#[cfg(test)]
mod help;
#[cfg(test)]
mod org;
#[cfg(test)]
mod org_create;
#[cfg(test)]
mod permission;
#[cfg(test)]
mod policy;
#[cfg(test)]
mod read;
#[cfg(test)]
mod refused;
#[cfg(test)]
mod replay;
#[cfg(test)]
mod serve;
#[cfg(test)]
mod up;
#[cfg(test)]
mod words;
