// SPDX-License-Identifier: Apache-2.0
//! Where the program looks for the credentials file, and how it finds the file there.

use std::fs::{self, OpenOptions, Permissions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::PathBuf;

use client::Filed;
use wire::Credentials;

use super::{filed, place};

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

/// The program looks for the credentials file in the user's folder of settings: `XDG_CONFIG_HOME`'s, else `.config` in `HOME`, and nowhere where neither is set.
///
/// Scenario: the place is asked with both variables set, with `HOME` alone, with an empty `XDG_CONFIG_HOME` and `HOME`, with a relative `XDG_CONFIG_HOME` and `HOME`, and with neither.
///
/// Expected behavior:
/// - `XDG_CONFIG_HOME`'s folder wins over `HOME`'s;
/// - `HOME` alone gives its `.config`, as an empty or a relative `XDG_CONFIG_HOME` does;
/// - neither gives no place.
#[test]
fn the_credentials_file_is_looked_for_in_the_users_folder_of_settings() {
    let both = place(Some("/settings".into()), Some("/home/ada".into()));
    let home = place(None, Some("/home/ada".into()));
    let empty = place(Some("".into()), Some("/home/ada".into()));
    let relative = place(Some("settings".into()), Some("/home/ada".into()));

    assert_eq!(both, Some("/settings/firstorder/credentials.toml".into()));
    assert_eq!(
        home,
        Some("/home/ada/.config/firstorder/credentials.toml".into())
    );
    assert_eq!(empty, home);
    assert_eq!(relative, home);
    assert_eq!(place(None, None), None);
}

/// A credentials file is read only where its owner alone may read and write it, and only where it holds an address and a token.
///
/// Scenario: a file written as `serve --first-token` writes one, readable by its owner alone; the same, readable by everyone, readable by its group, and writable by its group; a file of its owner alone that holds no token; a path where no file is; and no path.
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
    let credentials = Credentials {
        url: "http://127.0.0.1:7171".to_owned(),
        token: "fo_laptop_xxxx".to_owned(),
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
            path: shown(&tokenless),
            why: "it holds no `url` and `token`, as `serve --first-token` writes them.".to_owned()
        }
    );
    assert_eq!(filed(Some(&nowhere)), Filed::Missing(Some(shown(&nowhere))));
    assert_eq!(filed(None), Filed::Missing(None));
    fs::remove_dir_all(&folder).unwrap();
}
