// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's `crates/utils/ui-files/src/lib.rs` at d1a5293, by The kinegraph Authors; adapted.
//! The built files of the program's pages, embedded when the program is built. It holds them and draws nothing: the app of `ui/app/` draws them, in a browser.
//!
//! The app is built once, outside Cargo, into `ui/bundle/files/`, so that building the Rust workspace needs no Node. A debug build that finds no bundle embeds one page in its place, which says so and gives the commands that build one. A release build that finds none fails with the same commands, so that no program is released without its pages.

/// A file of the bundle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct File {
    /// Its path, from the bundle's folder and with no slash before it, such as `index.html`.
    pub path: &'static str,
    /// Its media type, as the header `Content-Type` gives it.
    pub media_type: &'static str,
    /// What it holds.
    pub bytes: &'static [u8],
}

/// Every file of the bundle, in the order of their paths, as the build script wrote them. One is `index.html`, which starts the app at each of its addresses.
///
/// # Examples
///
/// ```
/// let index = firstorder_pages::FILES.iter().find(|file| file.path == "index.html");
/// assert_eq!(index.map(|file| file.media_type), Some("text/html; charset=utf-8"));
/// ```
pub static FILES: &[File] = include!(concat!(env!("OUT_DIR"), "/files.rs"));
