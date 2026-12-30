// SPDX-License-Identifier: Apache-2.0
//! Tells the program which build it is. The workflow that builds a merge hands over the merge's version and its commit; any other build is handed neither, and the program then says so. The script asks git nothing: a build in a container has none, and what a person builds may be of no commit.

/// The variable that hands over the merge's version, and by which the program is then compiled with it.
const VERSION: &str = "FIRSTORDER_BUILD_VERSION";

/// The variable that hands over the merge's commit, and by which the program is then compiled with it.
const COMMIT: &str = "FIRSTORDER_BUILD_COMMIT";

/// Hands on what the build was told, or stops the build with the sentence that says what is wrong with it.
#[cfg(not(test))]
fn main() {
    let given = |name| {
        println!("cargo::rerun-if-env-changed={name}");
        std::env::var_os(name).map(|given| given.to_string_lossy().into_owned())
    };
    let (version, commit) = (given(VERSION), given(COMMIT));
    let workspace = env!("CARGO_PKG_VERSION");
    match told(workspace, version.as_deref(), commit.as_deref()) {
        Ok(None) => {}
        Ok(Some((version, commit))) => {
            println!("cargo::rustc-env={VERSION}={version}");
            println!("cargo::rustc-env={COMMIT}={commit}");
        }
        Err(fault) => println!("cargo::error={fault}"),
    }
}

/// Returns the merge's version and commit where the build was told both, and none where it was told neither.
///
/// # Errors
///
/// Where it was told one alone; where the version is not `workspace`, the workspace's, with a dot and a count after it; and where the commit is not forty lowercase hexadecimal digits. An empty value is neither.
pub(crate) fn told<'a>(
    workspace: &str,
    version: Option<&'a str>,
    commit: Option<&'a str>,
) -> Result<Option<(&'a str, &'a str)>, String> {
    let (version, commit) = match (version, commit) {
        (None, None) => return Ok(None),
        (Some(version), Some(commit)) => (version, commit),
        (Some(_), None) => return Err(alone(VERSION, COMMIT)),
        (None, Some(_)) => return Err(alone(COMMIT, VERSION)),
    };
    let counted = version
        .strip_prefix(workspace)
        .and_then(|rest| rest.strip_prefix('.'))
        .is_some_and(|count| {
            count
                .parse()
                .is_ok_and(|read: u64| read.to_string() == count)
        });
    if !counted {
        return Err(format!(
            "`{VERSION}` is {version:?}, and a merge's version is the workspace's, a dot and a count, as `{workspace}.17`: hand over what `packaging/package.py merge-version` prints, or neither variable."
        ));
    }
    let digit = |byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    if commit.len() != 40 || !commit.bytes().all(digit) {
        return Err(format!(
            "`{COMMIT}` is {commit:?}, and a commit is named by forty lowercase hexadecimal digits: hand over the merge's commit, or neither variable."
        ));
    }
    Ok(Some((version, commit)))
}

/// Says that `given` was handed over and `missing` was not.
fn alone(given: &str, missing: &str) -> String {
    format!(
        "`{given}` is set and `{missing}` is not, and a build is told both or neither: set both, or unset the first."
    )
}
