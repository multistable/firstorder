// SPDX-License-Identifier: Apache-2.0
// Origin: kinegraph's `crates/utils/ui-files/build.rs` at d1a5293, by The kinegraph Authors; adapted.
//! What the build script judges of a bundle, and what it writes of it, from texts alone: the script reads the disk, and the crate's tests hold these with no bundle built.

use std::fmt::Write as _;

/// The command that installs what builds the bundle, run from the repository's root.
const INSTALL: &str = "pnpm --dir ui install --frozen-lockfile";

/// The command that builds the bundle, run after [`INSTALL`] from the same place.
const BUILD: &str = "pnpm --dir ui --recursive run build";

/// Says that a release build found no bundle, with the commands that build one.
pub(crate) fn missing() -> String {
    format!(
        "a release build embeds the app's pages, and `ui/bundle/files/` holds none: from the repository's root, run `{INSTALL}`, then `{BUILD}`"
    )
}

/// Refuses a bundle whose `index` names a file that is not among its `files`, each its path and its place on the disk, or names none: a browser would show an empty page.
pub(crate) fn whole(index: &str, files: &[(String, String)]) -> Result<(), String> {
    let named: Vec<&str> = ["src=\"/", "href=\"/"]
        .iter()
        .flat_map(|attribute| index.split(attribute).skip(1))
        .filter_map(|rest| rest.split('"').next())
        .collect();
    if named.is_empty() {
        return Err(format!(
            "the bundle's `index.html` names no file: build the bundle again, with `{BUILD}`"
        ));
    }
    match (named.iter()).find(|named| !files.iter().any(|(path, _)| path == *named)) {
        None => Ok(()),
        Some(missing) => Err(format!(
            "the bundle's `index.html` names `{missing}`, and the bundle holds no such file: build it again, with `{BUILD}`"
        )),
    }
}

/// Returns the page of a build with no bundle.
pub(crate) fn no_bundle() -> String {
    format!(
        "<!doctype html>
<html lang=\"en\">
<meta charset=\"utf-8\">
<title>firstorder</title>
<h1>firstorder</h1>
<p>This build of the program holds no pages. To give it them, run these from the repository's root, then build the program again:</p>
<pre>{INSTALL}
{BUILD}</pre>
</html>
"
    )
}

/// Returns the table of `files`, each its path and its place on the disk, as the Rust expression that the crate includes.
///
/// # Errors
///
/// Where a file is of no known type ([`media_type`]).
pub(crate) fn table(files: &[(String, String)]) -> Result<String, String> {
    let mut rows = String::new();
    for (path, place) in files {
        let media_type = media_type(path)?;
        writeln!(
            rows,
            "File {{ path: {path:?}, media_type: {media_type:?}, bytes: include_bytes!({place:?}) }},"
        )
        .map_err(|error| error.to_string())?;
    }
    Ok(format!("&[\n{rows}]\n"))
}

/// Returns the media type of the file at `path`, by its ending.
///
/// # Errors
///
/// Where the ending is not listed here: a browser refuses a script or a style of the wrong type, and shows an empty page.
fn media_type(path: &str) -> Result<&'static str, String> {
    match path.rsplit_once('.') {
        Some((_, "css")) => Ok("text/css; charset=utf-8"),
        Some((_, "html")) => Ok("text/html; charset=utf-8"),
        Some((_, "js")) => Ok("text/javascript; charset=utf-8"),
        Some((_, "md")) => Ok("text/markdown; charset=utf-8"),
        Some((_, "ttf")) => Ok("font/ttf"),
        Some(_) | None => Err(format!(
            "the bundle holds `{path}`, and `build/bundle.rs` of `firstorder-pages` knows no media type for it: add its ending there"
        )),
    }
}
