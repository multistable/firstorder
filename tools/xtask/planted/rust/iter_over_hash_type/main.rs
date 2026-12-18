// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::collections::HashSet;

fn main() {
    let words: HashSet<String> = std::env::args().collect();
    // The fault: the order is another one each run.
    for word in &words {
        drop(word.clone());
    }
}
