// SPDX-License-Identifier: Apache-2.0
//! A planted fault.

use std::rc::Rc;

fn main() {
    let words = Rc::new(std::env::args());
    // The fault: it reads as a copy of the words.
    drop(words.clone());
    drop(words);
}
