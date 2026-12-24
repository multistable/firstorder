// SPDX-License-Identifier: Apache-2.0
//! Law 14's known paths, one by one: each knows the paths that its pattern says, and no other, and each touch of a path has its known paths.

use firstorder_landing_domain::{KNOWN_PATHS, PathPattern, Touch, Touched, touches};
use serde_json::json;
use wire::landing::{FilePath, PullFiles};

use crate::fixtures::read;

/// Returns the paths that `pattern` knows, as its case's sentence states them: a name at the root and in a folder; a name between its beginning and its end; under the folder, one deep and two; under the named folder at the root and deeper; a name with more before its end; and an extension in capitals, in a folder and at the root.
fn known(pattern: PathPattern) -> Vec<String> {
    match pattern {
        PathPattern::Name(name) => vec![name.to_owned(), format!("a/b/{name}")],
        PathPattern::Around(first, last) => vec![format!("a/{first}x{last}")],
        PathPattern::Under(folder) => vec![format!("{folder}/x"), format!("{folder}/a/x")],
        PathPattern::Within(folder) => vec![format!("{folder}/x"), format!("a/{folder}/b/x")],
        PathPattern::Ends(end) => vec![format!("a/x{end}")],
        PathPattern::Extension(extension) => {
            vec![
                format!("a/x.{}", extension.to_uppercase()),
                format!("x.{extension}"),
            ]
        }
    }
}

/// Returns paths that `pattern` does not know, as its case's sentence states: a name with more after it, or before it; a beginning and an end with nothing between, or with more before the beginning; the folder below the root, or a folder whose name goes on; the named folder as a file's name, or a folder whose name goes on; the end alone, or with more after it; and an extension alone, after a full stop alone, or with more after it.
fn unknown(pattern: PathPattern) -> Vec<String> {
    match pattern {
        PathPattern::Name(name) => vec![format!("{name}x"), format!("a/x{name}")],
        PathPattern::Around(first, last) => {
            vec![format!("a/{first}{last}"), format!("a/x{first}x{last}")]
        }
        PathPattern::Under(folder) => vec![format!("a/{folder}/x"), format!("{folder}x/y")],
        PathPattern::Within(folder) => vec![format!("a/{folder}"), format!("a/{folder}x/y")],
        PathPattern::Ends(end) => vec![format!("a/{end}"), format!("a/x{end}x")],
        PathPattern::Extension(extension) => vec![
            format!("a/{extension}"),
            format!("a/.{extension}"),
            format!("a/x.{extension}x"),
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

/// Each known path knows the paths that its pattern says, and no other, and a pull that changes such a path touches the known path's touch: a test's known path where the pull removes the file, every other where it modifies it.
///
/// Scenario: for each known path, the paths that its pattern's sentence says it knows, and those that it says it does not, are made from the known path's own text, and each is asked of it; then a pull modifies each known path, or removes it for a test's.
///
/// Expected behavior:
/// - there are known paths;
/// - each knows each path that its pattern says;
/// - each knows none of the paths that its pattern says it does not;
/// - each pull touches the known path's touch, said at the path.
#[test]
fn each_known_path_knows_the_paths_that_its_pattern_says_and_no_other() {
    assert_ne!(KNOWN_PATHS.len(), 0);
    for known_path in KNOWN_PATHS {
        for path in known(known_path.pattern) {
            let file: FilePath = path.parse().unwrap();
            assert!(
                known_path.pattern.knows(&file),
                "{known_path:?} knows {path}"
            );
            let edit = match known_path.touch {
                Touch::Tests => "removed",
                Touch::Dependencies
                | Touch::Build
                | Touch::Ci
                | Touch::Agent
                | Touch::Guides
                | Touch::Binary
                | Touch::Hidden
                | Touch::Unshown => "modified",
            };
            let said = Touched::File {
                touch: known_path.touch,
                path: file,
            };
            assert!(
                touched(&path, edit).contains(&said),
                "{known_path:?} at {path}"
            );
        }
        for path in unknown(known_path.pattern) {
            assert!(
                !known_path.pattern.knows(&path.parse().unwrap()),
                "{known_path:?} does not know {path}"
            );
        }
    }
}

/// Each touch that a path shows has its known paths, the touches of hidden text and of what the forge did not show have none, and no known path is written twice.
///
/// Scenario: the known paths are counted by touch, and compared with each other.
///
/// Expected behavior:
/// - dependencies, the build, CI, what an agent loads, the guides, the tests and a binary file each have at least one known path;
/// - hidden text and what the forge did not show have none, since no path's pattern shows them;
/// - no two known paths are the same.
#[test]
fn each_touch_of_a_path_has_its_known_paths() {
    let known_paths = |touch: Touch| {
        KNOWN_PATHS
            .iter()
            .filter(|known_path| known_path.touch == touch)
            .count()
    };

    for touch in [
        Touch::Dependencies,
        Touch::Build,
        Touch::Ci,
        Touch::Agent,
        Touch::Guides,
        Touch::Tests,
        Touch::Binary,
    ] {
        assert!(known_paths(touch) > 0, "{touch:?}");
    }
    assert_eq!(known_paths(Touch::Hidden), 0);
    assert_eq!(known_paths(Touch::Unshown), 0);
    for (index, known_path) in KNOWN_PATHS.iter().enumerate() {
        assert!(
            !KNOWN_PATHS[index + 1..].contains(known_path),
            "{known_path:?} is written twice"
        );
    }
}
