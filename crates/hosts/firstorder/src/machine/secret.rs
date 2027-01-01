// SPDX-License-Identifier: Apache-2.0
//! The file of a secret that somebody else made and gave to the program's app at the forge, read: by one function, [`AppSecret::read`], so that each such file that a line names is judged, and refused, alike. Which file is read, by what it is, by who owns it and by its rights, [`Others::read`] says.
//!
//! A refusal says nothing of what the file holds.

use std::path::Path;

use cli::Refused;
use client::quoted;

use super::private::{Others, Unfit, Unread, refused, unread};

/// One secret of the forge's app, as a refusal of its file says it.
#[derive(Clone, Copy)]
pub(crate) struct AppSecret {
    /// The flag that names the file.
    pub(crate) flag: &'static str,
    /// What the secret is called: `secret`.
    pub(crate) name: &'static str,
    /// Which one it is, whole, as the fix of a file that holds none says it.
    pub(crate) whole: &'static str,
    /// What a file that holds none may be, as its refusal says it.
    pub(crate) none: &'static str,
}

impl AppSecret {
    /// Reads the secret from its file, `path`, as `taken` takes its text: what the file holds, but for the end of its last line, which an editor or a shell writes and nobody sees.
    ///
    /// # Errors
    ///
    /// `usage` where the file is not read, as [`Others::read`] says of one that holds a secret, or where what it holds is none that `taken` takes.
    pub(crate) fn read<S>(
        self,
        path: &Path,
        taken: impl FnOnce(&str) -> Option<S>,
    ) -> Result<S, Box<Refused>> {
        let held = Others::Nothing.read(path).map_err(|why| match why {
            Unread::Closed(error) => unread(self.flag, &format!("the {}", self.name), &error),
            Unread::Unfit(why) => self.barred(path, why),
        })?;
        let text = String::from_utf8(held).ok();
        text.and_then(|text| taken(line(&text)))
            .ok_or_else(|| self.secretless(path))
    }

    /// Refuses the file `path`, which was opened and is not read for `why`. Followed as it is written, no fix leads to the same refusal again.
    pub(crate) fn barred(self, path: &Path, why: Unfit) -> Box<Refused> {
        let Self { flag, name, .. } = self;
        let shown = quoted(&path.display().to_string());
        let another = format!(
            "then, where others may have read it, give the app another {name}, and write that one to the file."
        );
        let fix = match why {
            Unfit::NoFile => format!("Give `{flag}` the path of the {name}'s own file."),
            Unfit::Anothers => format!(
                "The user who runs this program has to own the file, or root, since whoever owns it has its secret. Give the app another {name}, and write that one to a new file as the user who runs this program; or, where the file is mounted, have it mounted as root's."
            ),
            Unfit::Shared => {
                format!("Let its owner alone read it, as `chmod 600 {shown}`; {another}")
            }
            Unfit::SharedByRoot => format!(
                "As root, let one group alone read it, as `chmod 440 {shown}`, with the user who runs this program in that group, or have it mounted so; {another}"
            ),
        };
        refused(flag, path, Others::Nothing.says(why), &fix)
    }

    /// Refuses the file `path`, which was read and holds no such secret.
    fn secretless(self, path: &Path) -> Box<Refused> {
        let Self {
            flag,
            name,
            whole,
            none,
        } = self;
        refused(
            flag,
            path,
            &format!("holds no {name}: {none}"),
            &format!(
                "Write to the file {whole}, and nothing else: it is taken as it stands there, but for one end of a line after it."
            ),
        )
    }
}

/// Returns `text` without the end of its last line, where it has one: one line feed, with the carriage return before it where there is one, and no more.
fn line(text: &str) -> &str {
    text.strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .unwrap_or(text)
}
