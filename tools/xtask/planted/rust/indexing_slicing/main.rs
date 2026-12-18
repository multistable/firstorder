// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

fn main() {
    let words: Vec<String> = std::env::args().collect();
    // The fault: it panics where there is no such word.
    drop(words[1].clone());
}
