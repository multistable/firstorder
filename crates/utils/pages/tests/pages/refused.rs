// SPDX-License-Identifier: Apache-2.0
//! The bundles that the build script refuses, each a fault planted in a list of files, and the one that it takes: a program that embedded such a bundle would show an empty page.

use crate::bundle;

/// An index as Vite writes one: a script, a sheet, and nothing else that it names.
const INDEX: &str = r#"<!doctype html><html><head><script type="module" src="/assets/index-a.js"></script><link rel="stylesheet" href="/assets/index-b.css"></head></html>"#;

/// Returns the files at `paths`, each with a place on the disk that nobody reads.
fn files(paths: &[&str]) -> Vec<(String, String)> {
    paths
        .iter()
        .map(|path| ((*path).to_owned(), format!("/built/{path}")))
        .collect()
}

/// A bundle whose index names only files that it holds is taken, and one whose index names a file that it lacks, or names none, is refused, with the command that builds it again.
///
/// Scenario: an index that names a script and a sheet is judged beside both, then beside each alone; then an index that names nothing.
///
/// Expected behavior:
/// - beside both it is taken;
/// - beside one alone it is refused, by the name of the other;
/// - the index that names nothing is refused.
#[test]
fn a_bundle_whose_index_names_a_missing_file_is_refused() {
    let (script, sheet) = ("assets/index-a.js", "assets/index-b.css");
    let missing = |name: &str| {
        Err(format!(
            "the bundle's `index.html` names `{name}`, and the bundle holds no such file: build it again, with `pnpm --dir ui --recursive run build`"
        ))
    };

    assert_eq!(bundle::whole(INDEX, &files(&[script, sheet])), Ok(()));
    assert_eq!(bundle::whole(INDEX, &files(&[script])), missing(sheet));
    assert_eq!(bundle::whole(INDEX, &files(&[sheet])), missing(script));
    assert_eq!(
        bundle::whole("<!doctype html>", &files(&[script])),
        Err(
            "the bundle's `index.html` names no file: build the bundle again, with `pnpm --dir ui --recursive run build`"
                .to_owned()
        )
    );
}

/// A file is embedded with the media type of its ending, and one whose ending is not known is refused by its name, since a browser refuses a script or a style of the wrong type.
///
/// Scenario: the table of a file of each known ending is written; then that of a file with another ending, and of one with none.
///
/// Expected behavior:
/// - each known file has a row of its path, its type and its place, in the order given;
/// - each other is refused, with where to add its ending.
#[test]
fn a_file_whose_ending_is_not_known_is_refused() {
    let written = bundle::table(&files(&["a.css", "a.html", "a.js", "a.md", "a.ttf"]));
    let refused = ["assets/a.woff2", "LICENSE"].map(|path| bundle::table(&files(&[path])));

    let table = r#"&[
File { path: "a.css", media_type: "text/css; charset=utf-8", bytes: include_bytes!("/built/a.css") },
File { path: "a.html", media_type: "text/html; charset=utf-8", bytes: include_bytes!("/built/a.html") },
File { path: "a.js", media_type: "text/javascript; charset=utf-8", bytes: include_bytes!("/built/a.js") },
File { path: "a.md", media_type: "text/markdown; charset=utf-8", bytes: include_bytes!("/built/a.md") },
File { path: "a.ttf", media_type: "font/ttf", bytes: include_bytes!("/built/a.ttf") },
]
"#;
    assert_eq!(written, Ok(table.to_owned()));
    assert_eq!(
        refused,
        ["assets/a.woff2", "LICENSE"].map(|path| Err(format!(
            "the bundle holds `{path}`, and `build/bundle.rs` of `firstorder-pages` knows no media type for it: add its ending there"
        )))
    );
}

/// A release build that finds no bundle is refused with the two commands that build one, in their order.
///
/// Scenario: what the script says where a release build finds no bundle.
///
/// Expected behavior:
/// - it says so, and gives the command that installs what builds the bundle, then the one that builds it.
#[test]
fn a_release_build_with_no_bundle_is_told_the_commands_that_build_one() {
    assert_eq!(
        bundle::missing(),
        "a release build embeds the app's pages, and `ui/bundle/files/` holds none: from the repository's root, run `pnpm --dir ui install --frozen-lockfile`, then `pnpm --dir ui --recursive run build`"
    );
}
