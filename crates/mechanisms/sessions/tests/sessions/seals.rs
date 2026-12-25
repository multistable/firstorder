// SPDX-License-Identifier: Apache-2.0
//! A session's sealing, applied to a map that stands for a store, as its caller applies it: the transcript and the index written in order, the manifest last and only where absent, and the sealing asked again after any write.

mod extents;
mod given;
mod manifests;
mod writes;
