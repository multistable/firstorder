// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

mod inner {
    //! What nothing outside can name.

    /// Answers.
    // The fault: it says that others can reach it.
    pub fn answer() {}
}

fn main() {
    inner::answer();
}
