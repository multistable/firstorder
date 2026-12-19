// SPDX-License-Identifier: Apache-2.0
//! The samples of the published shapes: values that a test of any part may take, and that the schemas are held to.

/// A shape that gives values of itself to test with.
pub trait Sample: Sized {
    /// Returns one value of the shape for each of its cases: one for a struct, and one for each case of a sum.
    fn samples() -> Vec<Self>;
}
