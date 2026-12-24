// SPDX-License-Identifier: Apache-2.0
//! Law 14's table of known paths, row by row: each row knows the paths that its shape says, and no other, and each touch of a path has its rows.

use firstorder_landing_domain::{KNOWN, Shape, Touch, Touched, touches};
use serde_json::json;
use wire::landing::{FilePath, PullFiles};

use crate::fixtures::read;

/// Returns the paths that `shape` knows, as its case's sentence states them: a name at the root and in a folder; a name between its beginning and its end; under the folder, one deep and two; under the named folder at the root and deeper; a name with more before its end; and a kind in capitals, in a folder and at the root.
fn known(shape: Shape) -> Vec<String> {
    match shape {
        Shape::Name(name) => vec![name.to_owned(), format!("a/b/{name}")],
        Shape::Around(first, last) => vec![format!("a/{first}x{last}")],
        Shape::Under(folder) => vec![format!("{folder}/x"), format!("{folder}/a/x")],
        Shape::Within(folder) => vec![format!("{folder}/x"), format!("a/{folder}/b/x")],
        Shape::Ends(end) => vec![format!("a/x{end}")],
        Shape::Kind(kind) => vec![format!("a/x.{}", kind.to_uppercase()), format!("x.{kind}")],
    }
}

/// Returns paths that `shape` does not know, as its case's sentence states: a name with more after it, or before it; a beginning and an end with nothing between, or with more before the beginning; the folder below the root, or a folder whose name goes on; the named folder as a file's name, or a folder whose name goes on; the end alone, or with more after it; and a kind alone, after a full stop alone, or with more after it.
fn unknown(shape: Shape) -> Vec<String> {
    match shape {
        Shape::Name(name) => vec![format!("{name}x"), format!("a/x{name}")],
        Shape::Around(first, last) => {
            vec![format!("a/{first}{last}"), format!("a/x{first}x{last}")]
        }
        Shape::Under(folder) => vec![format!("a/{folder}/x"), format!("{folder}x/y")],
        Shape::Within(folder) => vec![format!("a/{folder}"), format!("a/{folder}x/y")],
        Shape::Ends(end) => vec![format!("a/{end}"), format!("a/x{end}x")],
        Shape::Kind(kind) => vec![
            format!("a/{kind}"),
            format!("a/.{kind}"),
            format!("a/x.{kind}x"),
        ],
    }
}

/// Returns what a pull, listed whole, touches where it changes the file at `path` by `edit`, with its part of the patch shown.
fn touched(path: &str, edit: &str) -> Vec<Touched> {
    let files: PullFiles = read(json!({
        "listed": [{"path": path, "edit": edit, "patch": ""}],
        "whole": true,
    }));
    touches(Some(&files))
}

/// Each row of the table knows the paths that its shape says, and no other, and a pull that changes such a path touches the row's touch: a test's row where the pull removes the file, every other row where it modifies it.
///
/// Scenario: for each row of the table, the paths that its shape's sentence says it knows, and those that it says it does not, are made from the row's own text, and each is asked of the row; then a pull modifies each known path, or removes it for a test's row.
///
/// Expected behavior:
/// - the table holds rows;
/// - each row knows each path that its shape says;
/// - each row knows none of the paths that its shape says it does not;
/// - each pull touches the row's touch, said at the path.
#[test]
fn each_row_of_the_table_knows_the_paths_that_its_shape_says_and_no_other() {
    assert_ne!(KNOWN.len(), 0);
    for row in KNOWN {
        for path in known(row.shape) {
            let file: FilePath = path.parse().unwrap();
            assert!(row.shape.knows(&file), "{row:?} knows {path}");
            let edit = match row.touch {
                Touch::Tests => "removed",
                Touch::Dependencies
                | Touch::Build
                | Touch::Ci
                | Touch::Agent
                | Touch::Guides
                | Touch::Binary
                | Touch::Unshown => "modified",
            };
            let said = Touched::File {
                touch: row.touch,
                path: file,
            };
            assert!(touched(&path, edit).contains(&said), "{row:?} at {path}");
        }
        for path in unknown(row.shape) {
            assert!(
                !row.shape.knows(&path.parse().unwrap()),
                "{row:?} does not know {path}"
            );
        }
    }
}

/// Each touch that a path shows has its rows in the table, the touch of what the forge did not show has none, and no row is written twice.
///
/// Scenario: the rows of the table are counted by touch, and compared with each other.
///
/// Expected behavior:
/// - dependencies, the build, CI, what an agent loads, the guides, the tests and a binary file each have at least one row;
/// - what the forge did not show has none, since no path shows it;
/// - no two rows are the same.
#[test]
fn each_touch_of_a_path_has_its_rows() {
    let rows = |touch: Touch| KNOWN.iter().filter(|row| row.touch == touch).count();

    for touch in [
        Touch::Dependencies,
        Touch::Build,
        Touch::Ci,
        Touch::Agent,
        Touch::Guides,
        Touch::Tests,
        Touch::Binary,
    ] {
        assert!(rows(touch) > 0, "{touch:?}");
    }
    assert_eq!(rows(Touch::Unshown), 0);
    for (index, row) in KNOWN.iter().enumerate() {
        assert!(
            !KNOWN[index + 1..].contains(row),
            "{row:?} is written twice"
        );
    }
}
