// SPDX-License-Identifier: Apache-2.0
//! The diffs of git, read as git reads them. Today, a diff's two patch ids.

mod patch_id;

pub use patch_id::{PatchId, PatchIds, patch_ids};
