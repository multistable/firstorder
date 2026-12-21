// SPDX-License-Identifier: Apache-2.0
//! Builds the crate again when a migration is added, removed or changed. `sqlx::migrate!` embeds the folder `migrations`, and cargo tracks the files that it read, not the folder: a migration added alone would leave the crate built as it was.

fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
