// SPDX-License-Identifier: Apache-2.0
//! What the crate embeds, and what its build script refuses: the script's own judgement of a bundle, reached by its path, since a script publishes nothing.

#[path = "../../build/bundle.rs"]
mod bundle;
#[cfg(test)]
mod embedded;
#[cfg(test)]
mod refused;
