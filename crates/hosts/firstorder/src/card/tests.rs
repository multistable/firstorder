// SPDX-License-Identifier: Apache-2.0
//! Where the program looks for the credentials file, and how it finds the file there.

use std::ffi::OsString;
use std::fs::{self, OpenOptions, Permissions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt, symlink};
use std::path::PathBuf;

use client::{Filed, Reach};
use wire::{Credentials, CredentialsFile};

use super::{filed, place};
use crate::machine::Homes;

/// Returns a new folder of its own under the system's folder of temporary files, for the test named `test`.
fn folder(test: &str) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("firstorder-card-{test}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// Writes `text` to the new file `name` of `folder`, with the permissions of `mode`, whatever the process's mask takes from a new file, and returns its path.
fn written(folder: &std::path::Path, name: &str, text: &str, mode: u32) -> PathBuf {
    let path = folder.join(name);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(&path)
        .unwrap();
    file.write_all(text.as_bytes()).unwrap();
    fs::set_permissions(&path, Permissions::from_mode(mode)).unwrap();
    path
}

/// The program looks for the credentials file in the user's folder of settings: `XDG_CONFIG_HOME`'s, else `.config` in `HOME`, and nowhere where neither names a path from the root.
///
/// Scenario: the place is asked with both variables set, with `HOME` alone, with an empty `XDG_CONFIG_HOME` and `HOME`, with a relative `XDG_CONFIG_HOME` and `HOME`, with a relative `HOME` alone, with an empty one, and with neither.
///
/// Expected behavior:
/// - `XDG_CONFIG_HOME`'s folder wins over `HOME`'s;
/// - `HOME` alone gives its `.config`, as an empty or a relative `XDG_CONFIG_HOME` does;
/// - a relative `HOME`, an empty one and neither give no place.
#[test]
fn the_credentials_file_is_looked_for_in_the_users_folder_of_settings() {
    let place = |config: Option<&str>, home: Option<&str>| {
        place(&Homes::read(|name| {
            let set = [("XDG_CONFIG_HOME", config), ("HOME", home)];
            let (_, value) = set.into_iter().find(|(set, _)| *set == name)?;
            value.map(OsString::from)
        }))
    };
    let both = place(Some("/settings"), Some("/home/ada"));
    let home = place(None, Some("/home/ada"));
    let empty = place(Some(""), Some("/home/ada"));
    let relative = place(Some("settings"), Some("/home/ada"));

    assert_eq!(both, Some("/settings/firstorder/credentials.toml".into()));
    assert_eq!(
        home,
        Some("/home/ada/.config/firstorder/credentials.toml".into())
    );
    assert_eq!(empty, home);
    assert_eq!(relative, home);
    for home in [Some("home/ada"), Some(""), None] {
        assert_eq!(place(None, home), None, "{home:?}");
    }
}

/// A credentials file is read only where its owner alone may read and write it, and only where it holds an address and a token.
///
/// Scenario: a file written as `up` writes one, readable by its owner alone; the same, readable by everyone, readable by its group, and writable by its group; a file of its owner alone that holds no token; a path where no file is; and no path.
///
/// Expected behavior:
/// - the first is read, with its address and its token;
/// - the second, the third and the fourth are open to others, and are not read;
/// - the fifth is not read, with why, which holds nothing of the file;
/// - the path where no file is is missing, with its path, and no path is missing with none.
#[test]
fn a_credentials_file_is_read_only_where_its_owner_alone_may_read_it() {
    let folder = folder("filed");
    let text = "url = \"http://127.0.0.1:7171\"\ntoken = \"fo_laptop_xxxx\"\n";
    let private = written(&folder, "private.toml", text, 0o600);
    let open = [
        written(&folder, "open.toml", text, 0o644),
        written(&folder, "group-reads.toml", text, 0o640),
        written(&folder, "group-writes.toml", text, 0o620),
    ];
    let tokenless = written(
        &folder,
        "tokenless.toml",
        "url = \"http://127.0.0.1:7171\"\n",
        0o600,
    );
    let nowhere = folder.join("nowhere.toml");
    let shown = |path: &PathBuf| path.display().to_string();
    let credentials = CredentialsFile {
        first: Credentials {
            url: "http://127.0.0.1:7171".to_owned(),
            token: "fo_laptop_xxxx".to_owned(),
        },
        others: Vec::new(),
    };

    assert_eq!(
        filed(Some(&private)),
        Filed::Read {
            path: shown(&private),
            credentials
        }
    );
    for open in &open {
        assert_eq!(filed(Some(open)), Filed::Open(shown(open)));
    }
    assert_eq!(
        filed(Some(&tokenless)),
        Filed::Unread {
            path: Reach::Reached(shown(&tokenless)),
            why: "it holds no `url` and `token`, as `up` writes them.".to_owned()
        }
    );
    assert_eq!(filed(Some(&nowhere)), Filed::Missing(Some(shown(&nowhere))));
    assert_eq!(filed(None), Filed::Missing(None));
    fs::remove_dir_all(&folder).unwrap();
}

/// A credentials file is answered whole; and one of whose others is no credentials still gives its first, told apart, since a card command calls with the first alone and `up` keeps them all.
///
/// Scenario: a file that holds an address and a token, and another of each among its `others`; and the same file, whose other holds no token.
///
/// Expected behavior:
/// - the first is read whole, with both;
/// - the second is read in its first credentials alone.
#[test]
fn a_credentials_file_is_answered_whole_or_by_its_first_alone() {
    let folder = folder("others");
    let first = "url = \"http://127.0.0.1:7171\"\ntoken = \"fo_laptop_xxxx\"\n";
    let other = "\n[[others]]\nurl = \"http://127.0.0.1:7272\"\n";
    let whole = format!("{first}{other}token = \"fo_laptop_yyyy\"\n");
    let paths = [
        written(&folder, "whole.toml", &whole, 0o600),
        written(&folder, "broken.toml", &format!("{first}{other}"), 0o600),
    ];
    let credentials = |port: u16, token: &str| Credentials {
        url: format!("http://127.0.0.1:{port}"),
        token: token.to_owned(),
    };

    let found = [&paths[0], &paths[1]].map(|path| filed(Some(path)));
    fs::remove_dir_all(&folder).unwrap();

    let [whole, broken] = paths.map(|path| path.display().to_string());
    assert_eq!(
        found,
        [
            Filed::Read {
                path: whole,
                credentials: CredentialsFile {
                    first: credentials(7171, "fo_laptop_xxxx"),
                    others: vec![credentials(7272, "fo_laptop_yyyy")],
                },
            },
            Filed::FirstAlone {
                path: broken,
                first: credentials(7171, "fo_laptop_xxxx"),
            },
        ]
    );
}

/// A credentials file that cannot be read is told apart by whether anything can be reached at its path, since only what is reached can be moved away.
///
/// Scenario: a file in a folder that its user may not enter; a path in a plain file, which stands where the folder should; a link that leads to itself; and a folder where the file should be.
///
/// Expected behavior:
/// - the first two are not read, their path barred;
/// - the link and the folder are not read, their path reached.
#[test]
fn a_credentials_file_whose_folder_cannot_be_entered_is_barred() {
    let folder = folder("barred");
    let shut = folder.join("shut");
    fs::create_dir(&shut).unwrap();
    let within = written(&shut, "credentials.toml", "", 0o600);
    fs::set_permissions(&shut, Permissions::from_mode(0o000)).unwrap();
    let entered = fs::metadata(&within).is_ok();
    let plain = written(&folder, "plain", "", 0o600).join("credentials.toml");
    let link = folder.join("link.toml");
    symlink(&link, &link).unwrap();
    let place = folder.join("folder.toml");
    fs::create_dir(&place).unwrap();
    fs::set_permissions(&place, Permissions::from_mode(0o700)).unwrap();

    let found = [&within, &plain, &link, &place].map(|path| filed(Some(path)));
    fs::set_permissions(&shut, Permissions::from_mode(0o700)).unwrap();
    fs::remove_dir_all(&folder).unwrap();

    assert!(
        !entered,
        "this user enters every folder, as root does, so the case cannot be shown"
    );
    let paths = found.map(|found| match found {
        Filed::Unread { path, why: _ } => Some(path),
        Filed::Missing(_)
        | Filed::Open(_)
        | Filed::Read {
            path: _,
            credentials: _,
        }
        | Filed::FirstAlone { path: _, first: _ } => None,
    });
    let shown = |path: &PathBuf| path.display().to_string();
    assert_eq!(
        paths,
        [
            Some(Reach::Barred(shown(&within))),
            Some(Reach::Barred(shown(&plain))),
            Some(Reach::Reached(shown(&link))),
            Some(Reach::Reached(shown(&place))),
        ]
    );
}
