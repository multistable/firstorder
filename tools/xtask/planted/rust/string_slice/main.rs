// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn main() {
    let words: String = std::env::args().collect();
    // The fault: it panics where that is the middle of a character.
    drop(words[1..].to_owned());
}
