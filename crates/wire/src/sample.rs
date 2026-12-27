// SPDX-License-Identifier: Apache-2.0
//! The samples of the published shapes: values that a test of any part may take, and that the schemas are held to.

/// A shape that gives values of itself to test with.
pub trait Sample: Sized {
    /// Returns one value of the shape for each of its cases: one for a struct, and one for each case of a sum.
    fn samples() -> Vec<Self>;

    /// Returns the first of [`samples`](Self::samples), which holds one at least, for a test that any one value serves.
    #[must_use]
    fn sample() -> Self {
        Self::samples().remove(0)
    }
}
