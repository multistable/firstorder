// SPDX-License-Identifier: Apache-2.0
//! Landing's use cases against laws 12, 13, 22, 30, 32, 36 and 39 of `docs/spec/landing.md`, over the stand-in for the forge, and the stand-in held to the forge's suite: no test asks a real one. The taking in of a delivery is here by its failures alone, and is held over the program's own stores in the host's tests.

#[cfg(test)]
mod came;
#[cfg(test)]
mod exchange;
#[cfg(test)]
mod guards;
#[cfg(test)]
mod hearing;
#[cfg(test)]
mod landing;
#[cfg(test)]
mod receiving;
#[cfg(test)]
mod suite;
#[cfg(test)]
mod tokens;
