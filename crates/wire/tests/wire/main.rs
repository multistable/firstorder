// SPDX-License-Identifier: Apache-2.0
//! The published language against the files that state the same things.

#[cfg(test)]
mod access;
#[cfg(test)]
mod commands;
#[cfg(test)]
mod contracts;
#[cfg(test)]
mod endpoints;
#[cfg(test)]
mod entries;
#[cfg(test)]
mod envelopes;
#[cfg(test)]
mod files;
#[cfg(test)]
mod flow {
    mod arrival;
    mod order;
    mod organisation;
    mod pool;
    mod report;
    mod sessions;
    mod why;
}
#[cfg(test)]
mod holders;
#[cfg(test)]
mod ids;
#[cfg(test)]
mod landing;
#[cfg(test)]
mod list {
    mod page;
}
#[cfg(test)]
mod map;
#[cfg(test)]
mod objects {
    mod board;
    mod fields;
    mod pool;
    mod repository;
    mod settings;
    mod tag;
    mod write;
}
#[cfg(test)]
mod open;
#[cfg(test)]
mod plans;
#[cfg(test)]
mod policy;
#[cfg(test)]
mod policy_check;
#[cfg(test)]
mod refusals;
#[cfg(test)]
mod samples;
