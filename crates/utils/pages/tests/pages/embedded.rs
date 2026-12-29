// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's `crates/utils/ui-files/tests/ui-files/main.rs` at d1a5293, by The kinegraph Authors; adapted.
//! The files that this build embeds, of the bundle that stood when it was built or of its absence: the tests hold with and without one.

use firstorder_pages::FILES;

use crate::bundle;

/// Every file that the embedded index names is embedded beside it; and an index that names none is the page that says that there is no bundle, which stands alone.
///
/// Scenario: the files that this build embeds, with a bundle or with none; each path that its index gives as a `src` or as a `href`.
///
/// Expected behavior:
/// - there is one index, and it is HTML;
/// - where it names a file, each that it names is embedded;
/// - where it names none, it is the page of a build with no bundle, and the only file.
#[test]
fn the_index_names_embedded_files_or_says_that_there_is_no_bundle() {
    let indexes: Vec<_> = FILES
        .iter()
        .filter(|file| file.path == "index.html")
        .collect();
    let [index] = indexes.as_slice() else {
        panic!("one index is embedded: {}", indexes.len());
    };
    let text = std::str::from_utf8(index.bytes).unwrap();

    let named: Vec<&str> = ["src=\"/", "href=\"/"]
        .iter()
        .flat_map(|attribute| text.split(attribute).skip(1))
        .filter_map(|rest| rest.split('"').next())
        .collect();

    assert_eq!(index.media_type, "text/html; charset=utf-8");
    for path in &named {
        assert!(
            FILES.iter().any(|file| file.path == *path),
            "`{path}` is not embedded"
        );
    }
    if named.is_empty() {
        assert_eq!(text, bundle::no_bundle());
        assert_eq!(FILES.len(), 1);
    }
}

/// The page of a build with no bundle says that the build holds no pages and gives both commands that build one, and holds no style and no script of its own, which the program's content policy would refuse.
///
/// Scenario: the page that the script writes where there is no bundle.
///
/// Expected behavior:
/// - it says that the build holds no pages, and gives the command that installs what builds the bundle, then the one that builds it;
/// - it holds no `style` and no `script`.
#[test]
fn the_page_of_a_build_with_no_bundle_gives_the_commands_that_build_one() {
    let page = bundle::no_bundle();

    for said in [
        "This build of the program holds no pages.",
        "<pre>pnpm --dir ui install --frozen-lockfile\npnpm --dir ui --recursive run build</pre>",
    ] {
        assert!(page.contains(said), "the page does not say `{said}`");
    }
    for refused in ["style", "script"] {
        assert!(!page.contains(refused), "the page holds a `{refused}`");
    }
}
