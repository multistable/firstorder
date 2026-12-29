// SPDX-License-Identifier: Apache-2.0
//! Where a machine keeps the builds, read from the environment that the test describes.

use std::path::{Path, PathBuf};

use firstorder_postgres_server::cache_folder;

/// The cache folder is the program's own under the one that the operating system gives a person's caches.
///
/// Scenario: a table of the operating system, `XDG_CACHE_HOME` and `HOME`, each variable set, unset, empty or no path from the root.
///
/// Expected behavior:
/// - on macOS it is under `Library/Caches` of the home folder, whatever `XDG_CACHE_HOME` says;
/// - on Linux it is under `XDG_CACHE_HOME`, and under `.cache` of the home folder where that is unset or no path from the root;
/// - there is none where the home folder is needed and is unset, or no path from the root.
#[test]
fn the_cache_folder_is_the_programs_own_under_the_persons_caches() {
    let on_macos = Some("/home/ana/Library/Caches/firstorder/postgres");
    let at_home = Some("/home/ana/.cache/firstorder/postgres");
    let given = Some("/caches/firstorder/postgres");
    let home = Some("/home/ana");
    for (system, cache_home, home, expected) in [
        ("macos", None, home, on_macos),
        ("macos", Some("/caches"), home, on_macos),
        ("macos", Some("/caches"), None, None),
        ("macos", None, Some("ana"), None),
        ("linux", Some("/caches"), home, given),
        ("linux", Some("/caches"), None, given),
        ("linux", None, home, at_home),
        ("linux", Some(""), home, at_home),
        ("linux", Some("caches"), home, at_home),
        ("linux", None, None, None),
        ("linux", None, Some(""), None),
    ] {
        let folder = cache_folder(
            "firstorder",
            system,
            cache_home.map(Path::new),
            home.map(Path::new),
        );
        let case = (system, cache_home, home);
        assert_eq!(folder, expected.map(PathBuf::from), "{case:?}");
    }
}
