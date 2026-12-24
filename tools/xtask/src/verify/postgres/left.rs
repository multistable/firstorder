// SPDX-License-Identifier: Apache-2.0
//! The servers that runs of other checkouts left behind: which of them a run may remove, the labels that let it tell, and their removal.

use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use super::container::{labelled, removed};
use super::{CHECKOUT, HOST, named};
use crate::finding::Form;

/// Removes each container that a run of a checkout that is gone left behind: one labelled from this run's host, whose label names a folder that no longer exists, and whose name is that folder's ([`removable`]). Leaves every other, the run's own among them. Says in a note what it removed, and why it could not list or remove one, each call within `limit` seconds.
pub(super) fn swept(place: (&Path, &OsStr), limit: u64) {
    // A run that cannot say where it runs cannot tell another filesystem's folder from its own.
    let Some(host) = host() else {
        return;
    };
    let own = named(place.0);
    let left = match labelled(place, limit) {
        Ok(left) => left,
        Err(failure) => {
            let why = failure.print(Form::Text);
            return noted(&format!(
                "the throwaway Postgres servers of checkouts that are gone could not be listed, so none was removed: {why}"
            ));
        }
    };
    for (name, folder, from) in left {
        if !removable((&own, &host), (&name, &folder, &from)) {
            continue;
        }
        let shown = folder.display();
        noted(&match removed(place, &name, limit) {
            Ok(()) => format!(
                "removed the throwaway Postgres `{name}` of `{shown}`, a checkout that is gone"
            ),
            Err(failure) => format!(
                "the throwaway Postgres `{name}` of `{shown}`, a checkout that is gone, could not be removed: {}",
                failure.print(Form::Text)
            ),
        });
    }
}

/// Returns whether the container `name`, whose labels name `folder` and the host `from`, is the server of a checkout that is gone, as a run whose own container is `own` sees it from `host`.
fn removable((own, host): (&str, &str), (name, folder, from): (&str, &Path, &str)) -> bool {
    // A folder of another filesystem is not judged by this one's.
    if from != host {
        return false;
    }
    // The run's own server is never removed, whatever its label says: a label is text, so a checkout whose folder's path is not text would be named in it lossily, read here as a folder that is gone, while the container's name, which hashes the same lossy text, would still be this run's. `labels` writes none for such a checkout; this holds where a label came another way.
    if name == own {
        return false;
    }
    // A folder that cannot be read may still be there: only one that the system says is not there is gone.
    let gone = folder.is_absolute() && matches!(folder.try_exists(), Ok(false));
    gone && named(folder) == name
}

/// Returns the labels of a container that a run of the checkout `root` starts from `host`: [`CHECKOUT`] and [`HOST`]; or none where the folder's path is not text, which a label would name lossily, or where the host is not known.
pub(super) fn labels(root: &Path, host: Option<&str>) -> Vec<String> {
    let (Some(folder), Some(host)) = (root.to_str(), host) else {
        return Vec::new();
    };
    vec![format!("{CHECKOUT}={folder}"), format!("{HOST}={host}")]
}

/// Returns the host that the run sees its folders from, as [`HOST`] holds it: the machine's name, and the device and the inode of the root folder, `/`, apart by colons; or nothing where any of them cannot be read, or the name is not text.
pub(super) fn host() -> Option<String> {
    let machine = nix::unistd::gethostname().ok()?.into_string().ok()?;
    let root = fs::metadata("/").ok()?;
    Some(format!("{machine}:{}:{}", root.dev(), root.ino()))
}

/// Says `what` as a note on standard error, at once.
#[expect(
    clippy::print_stderr,
    reason = "the start runs beside the checks, and says what it removed as it removes it"
)]
fn noted(what: &str) {
    eprintln!("note: {what}");
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;
    use std::path::{Path, PathBuf};

    use super::super::named;
    use super::{labels, removable};

    /// A checkout whose folder's path is not text, and whose label names its folder lossily.
    fn untext() -> (&'static Path, PathBuf) {
        let root = Path::new(OsStr::from_bytes(b"/firstorder-nowhere/\xff"));
        (root, PathBuf::from(root.display().to_string()))
    }

    /// A run never removes its own server, even where its label reads as a folder that is gone.
    ///
    /// Scenario: the checkout's folder's path is not text; its container is listed with a label that names that folder lossily, which is not there, from this run's host.
    ///
    /// Expected behavior:
    /// - the lossy folder hashes to the run's own name;
    /// - the run does not remove the container.
    #[test]
    fn a_run_never_removes_its_own_server_where_its_label_reads_as_gone() {
        let (root, lossy) = untext();
        let own = named(root);

        assert_eq!(named(&lossy), own);
        assert!(!removable((&own, "here"), (&own, &lossy, "here")));
    }

    /// A container of a checkout that is gone is removed only from the host that labelled it.
    ///
    /// Scenario: a container whose label names a folder that is not there, and whose name is that folder's, is judged from its own host and from another.
    ///
    /// Expected behavior:
    /// - from its own host it is removed;
    /// - from another, or where it names no host, it is left.
    #[test]
    fn a_gone_checkout_s_server_is_removed_only_from_its_own_host() {
        let folder = Path::new("/firstorder-nowhere/gone");
        let name = named(folder);
        let own = named(Path::new("/firstorder-nowhere/here"));

        assert!(removable((&own, "here"), (&name, folder, "here")));
        assert!(!removable((&own, "here"), (&name, folder, "elsewhere")));
        assert!(!removable((&own, "here"), (&name, folder, "")));
    }

    /// A checkout whose folder's path is not text, or whose host is not known, labels its container with nothing.
    ///
    /// Scenario: the labels of a checkout whose path is text, from a known host; of one whose path is not; and of one whose host is not known.
    ///
    /// Expected behavior:
    /// - the first carries its folder and its host;
    /// - the others carry none.
    #[test]
    fn a_checkout_whose_path_is_not_text_labels_nothing() {
        let (root, _) = untext();

        assert_eq!(
            labels(Path::new("/firstorder-nowhere/here"), Some("here")),
            [
                "firstorder.checkout=/firstorder-nowhere/here",
                "firstorder.host=here"
            ]
        );
        assert_eq!(labels(root, Some("here")), Vec::<String>::new());
        assert_eq!(
            labels(Path::new("/firstorder-nowhere/here"), None),
            Vec::<String>::new()
        );
    }
}
