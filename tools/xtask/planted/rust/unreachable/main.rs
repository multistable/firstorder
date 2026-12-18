// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn main() {
    if std::env::args().next().is_none() {
        // The fault: it panics where a type should say that this cannot be.
        unreachable!();
    }
}
