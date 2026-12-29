// SPDX-License-Identifier: Apache-2.0
//! The tools that the checks run and that no lock file holds: what `tools.toml` says of each, and where the checkout's own copy is; and the images whose containers `verify` starts, each by the digest of its index.

use std::ffi::OsString;
use std::io::Write as _;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Deserialize;

use crate::finding::Failure;
use crate::tool::{at_once, malformed, unreadable};

mod whole;

pub(crate) use whole::settle;

/// The file, from the repository's root.
pub(crate) const FILE: &str = "tools/xtask/tools.toml";

/// The folder that holds the tools, from the repository's root: each archive's program in a folder named by the archive's SHA-256, and in `bin` a link to each program. So another branch may pin another release.
pub(crate) const FOLDER: &str = "target/tools";

/// The command that puts every tool in its place.
pub(crate) const INSTALL: &str = "run `cargo xtask doctor --install`";

/// The command that prints the SHA-256 of a file, which is not the same on macOS and on Linux.
const SUM: [&str; 3] = if cfg!(target_os = "macos") {
    ["shasum", "-a", "256"]
} else {
    ["sha256sum", "--binary", "--"]
};

/// The whole file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tools {
    /// Its rows.
    #[serde(default)]
    tool: Vec<Tool>,
    /// Its images.
    #[serde(default)]
    image: Vec<Image>,
}

/// An image whose container `verify` starts. One row serves every machine: the digest is of its index, which names an image for each.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Image {
    /// Its name, by which the tool asks for it.
    pub(crate) name: String,
    /// The release.
    pub(crate) version: String,
    /// The repository, the tag and the digest, as `<repository>:<version>@sha256:<digest>`.
    pub(crate) reference: String,
}

impl Image {
    /// Returns what is wrong with the row, where its version is empty, or its reference is not of that version or names no digest.
    fn wrong(&self) -> Option<String> {
        let Self {
            name,
            version,
            reference,
        } = self;
        let (tagged, digest) = reference.rsplit_once("@sha256:").unwrap_or((reference, ""));
        let hex = digest.len() == 64
            && digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        if !hex {
            return Some(format!(
                "the image `{name}` is not named by the digest of its index: `{reference}` holds no `@sha256:` and 64 hex digits"
            ));
        }
        let tag = tagged.rsplit_once(':').map(|(_, tag)| tag);
        (version.is_empty() || tag != Some(version)).then(|| {
            format!("the tag of the image `{name}`, in `{reference}`, is not its version {version}")
        })
    }
}

/// A tool for one kind of machine.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Tool {
    /// Its name, which is its program's too.
    pub(crate) name: String,
    /// The release.
    pub(crate) version: String,
    /// The kind of machine, such as `linux-x86_64`.
    machine: String,
    /// Where its archive is.
    pub(crate) url: String,
    /// The SHA-256 of the archive's bytes.
    pub(crate) sha256: String,
    /// The program in the archive.
    pub(crate) program: String,
    /// The SHA-256 of that program's bytes.
    pub(crate) program_sha256: String,
    /// The digest of the folder that the program stands in, as [`whole`] works it out, where that folder is installed whole.
    tree: Option<String>,
    /// The one member whose checks run it, where no other's do.
    member: Option<String>,
}

impl Tool {
    /// Returns what the link in `bin` points at.
    pub(crate) fn target(&self) -> PathBuf {
        Path::new("..").join(&self.sha256).join(&self.program)
    }

    /// Returns what is wrong where the checkout does not hold the tool as it is pinned, byte for byte.
    pub(crate) fn absence(&self, root: &Path) -> Option<String> {
        let link = bin(root).join(&self.name);
        let held = link.read_link().is_ok_and(|at| at == self.target()) && link.is_file();
        let held = match self.unlike(&root.join(FOLDER).join(&self.sha256)) {
            _ if !held => false,
            Ok(unlike) => unlike.is_none(),
            Err(why) => return Some(why),
        };
        let Self { name, version, .. } = self;
        (!held).then(|| format!("`{FOLDER}` does not hold `{name}` {version}, which `{FILE}` pins"))
    }

    /// Returns the folder that is installed whole, named from the archive's top, and its digest, or nothing where the program alone is.
    pub(crate) fn whole(&self) -> Option<(&str, &str)> {
        let (folder, _) = self.program.rsplit_once('/')?;
        Some((folder, self.tree.as_deref()?))
    }

    /// Returns what of `files`, the folder that holds what was taken out of its archive, is not as the row pins it, or nothing where all of it is; or why it cannot be read.
    pub(crate) fn unlike(&self, files: &Path) -> Result<Option<String>, String> {
        let Self {
            program,
            program_sha256,
            ..
        } = self;
        let other_program =
            || format!("the `{program}` of its archive is not the one that `program_sha256` pins");
        let Some((folder, tree)) = self.whole() else {
            let held = sum(&files.join(program))? == *program_sha256;
            return Ok((!held).then(other_program));
        };
        let held = whole::held(&files.join(folder))?;
        let name = program.rsplit('/').next().unwrap_or_default();
        if !held.iter().any(|file| file.is(name, program_sha256)) {
            return Ok(Some(other_program()));
        }
        let found = whole::digest(&held)?;
        let other = || {
            format!(
                "the `tree` of its archive's folder `{folder}` is {found}, and `{FILE}` pins {tree}"
            )
        };
        Ok((found != tree).then(other))
    }
}

/// Returns the SHA-256 of a file, or why it cannot be read.
pub(crate) fn sum(file: &Path) -> Result<String, String> {
    let what = format!("`{}`", file.display());
    sums(&what, &[file.to_owned()], b"").map(|sums| sums.concat())
}

/// Returns the SHA-256 of each of `files`, in their order, or why `what`, which they are, cannot be read. The file `-` is the text `given`.
fn sums(what: &str, files: &[PathBuf], given: &[u8]) -> Result<Vec<String>, String> {
    let [program, words @ ..] = SUM;
    let fails = |why: &str| format!("`{program}` cannot read {what}: {why}");
    let failed = |error: std::io::Error| fails(&error.to_string());
    let mut summing = Command::new(program);
    summing.args(words).args(files).stdin(Stdio::piped());
    let mut summing = summing
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    // It reads the whole text before it prints, and its input ends where this handle does.
    let gave = summing
        .stdin
        .take()
        .map_or(Ok(()), |mut input| input.write_all(given));
    let said = summing.wait_with_output().map_err(failed)?;
    gave.map_err(failed)?;
    let text = String::from_utf8_lossy(&said.stdout);
    let sum = |line: &str| line.split_whitespace().next().map(str::to_owned);
    let sums: Vec<String> = text.lines().filter_map(sum).collect();
    if said.status.success() && sums.len() == files.len() {
        Ok(sums)
    } else {
        Err(fails(String::from_utf8_lossy(&said.stderr).trim()))
    }
}

/// Returns the folder that holds a link to each program.
pub(crate) fn bin(root: &Path) -> PathBuf {
    root.join(FOLDER).join("bin")
}

/// Returns the failure of the file `FILE`, which is of its form, for what is wrong with a row of it.
fn wrong(what: &str) -> Failure {
    Failure::new("xtask", &format!("`{FILE}`: {what}"), "correct the file")
}

/// Returns the whole file, where each image's row is pinned by its version and its digest.
fn read(root: &Path) -> Result<Tools, Failure> {
    let text =
        std::fs::read_to_string(root.join(FILE)).map_err(|error| unreadable(FILE, &error))?;
    let read: Tools =
        toml::from_str(&text).map_err(|error| malformed(FILE, &error, "correct the file"))?;
    match read.image.iter().find_map(Image::wrong) {
        Some(what) => Err(wrong(&what)),
        None => Ok(read),
    }
}

/// Whether `address` holds `version` whole at one place at least. An empty version is held nowhere, and one that stands beside a digit, or beside a dot and a digit, on either side, is a part of another version there. It does not see a suffix after the version: a release's, such as `-rc.1`, one with no hyphen, as in `1.2.3rc1`, and a build's number after a hyphen, as in `1.2.3-1`, or after `_` or `+` pass too, and the archive's SHA-256 holds what is fetched.
fn holds(address: &str, version: &str) -> bool {
    let digit = |next: Option<char>| next.is_some_and(|next| next.is_ascii_digit());
    let whole = |(at, _): (usize, &str)| {
        let (before, rest) = address.split_at(at);
        let after = rest.strip_prefix(version).unwrap_or_default();
        let before = before.strip_suffix('.').unwrap_or(before);
        let after = after.strip_prefix('.').unwrap_or(after);
        !digit(before.chars().next_back()) && !digit(after.chars().next())
    };
    !version.is_empty() && address.match_indices(version).any(whole)
}

/// Returns the images that a run may start a container of.
pub(crate) fn images(root: &Path) -> Result<Vec<Image>, Failure> {
    read(root).map(|read| read.image)
}

/// Returns the tools for this machine.
pub(crate) fn tools(root: &Path) -> Result<Vec<Tool>, Failure> {
    let Tools { tool: all, .. } = read(root)?;
    if let Some(Tool { url, version, .. }) =
        all.iter().find(|tool| !holds(&tool.url, &tool.version))
    {
        return Err(wrong(&format!("`{url}` is not of the version {version}")));
    }
    // The program is put at its path in the tools' folder, so the path stays inside it; and it is
    // handed to `tar` or `unzip` as a name, so no part of it reads as an option or a pattern.
    let plain = |part: &str| !part.starts_with('-') && !part.contains(['*', '?', '[', '\\']);
    let within = |program: &str| {
        let mut parts = Path::new(program).components();
        !program.is_empty()
            && parts.all(|part| match part {
                Component::Normal(part) => part.to_str().is_some_and(plain),
                Component::Prefix(_)
                | Component::RootDir
                | Component::CurDir
                | Component::ParentDir => false,
            })
    };
    if let Some(Tool { name, program, .. }) = all.iter().find(|tool| !within(&tool.program)) {
        return Err(wrong(&format!(
            "the program `{program}` of `{name}` is not a path of plain names within its archive's folder: name it from the archive's top, with no `.` or `..` part, no part that begins with `-`, and none of `*`, `?`, `[` and `\\`"
        )));
    }
    let top = |tool: &&Tool| tool.tree.is_some() && tool.whole().is_none();
    if let Some(Tool { name, program, .. }) = all.iter().find(top) {
        return Err(wrong(&format!(
            "`{name}` gives a `tree`, and its program `{program}` stands in no folder of its archive"
        )));
    }
    // The rows of one tool share one version, so that every machine runs the same release, and a reader of the file may take any row's.
    let split = all.iter().find_map(|tool| {
        let other = all
            .iter()
            .find(|other| other.name == tool.name && other.version != tool.version)?;
        Some((&tool.name, &tool.version, &other.version))
    });
    if let Some((name, one, other)) = split {
        return Err(wrong(&format!(
            "`{name}` has rows of the versions {one} and {other}, and a tool pins one version"
        )));
    }
    let machine = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    let (here, others): (Vec<Tool>, Vec<Tool>) =
        all.into_iter().partition(|tool| tool.machine == machine);
    let lacks = |other: &&Tool| !here.iter().any(|tool| tool.name == other.name);
    let mut machines: Vec<&str> = others.iter().map(|other| other.machine.as_str()).collect();
    machines.sort_unstable();
    machines.dedup();
    if here.is_empty() && !machines.is_empty() {
        let what = format!(
            "the checks run on `{}` alone, and this machine is `{machine}`",
            machines.join("` and `")
        );
        let fix = "run them on such a machine, or open a pull request, whose checks run on one";
        return Err(Failure::new("xtask", &what, fix));
    }
    match others.iter().find(lacks) {
        Some(Tool { name, .. }) => Err(wrong(&format!("`{name}` has no row for {machine}"))),
        None => Ok(here),
    }
}

/// Returns the `PATH` that the checks of `members` run with, where the pinned tools stand before any other, or the failure of the first that is not there. A tool that the checks of another member alone run is not asked for, so that a machine which cannot have it runs every other member's.
pub(crate) fn path(root: &Path, members: &[&str]) -> Result<OsString, Failure> {
    let mut tools = tools(root)?;
    tools.retain(|tool| {
        let whose = tool.member.as_deref();
        whose.is_none_or(|member| members.contains(&member))
    });
    let judge = |tool: &Tool| {
        let absent = |absence: String| Err(Failure::new(&tool.name, &absence, INSTALL));
        tool.absence(root).map_or(Ok(()), absent)
    };
    at_once(&tools, judge)
        .into_iter()
        .collect::<Result<(), _>>()?;
    let others = std::env::var_os("PATH").unwrap_or_default();
    let all = std::iter::once(bin(root)).chain(std::env::split_paths(&others));
    std::env::join_paths(all).map_err(|error| {
        let fix = "move the checkout to a folder that `PATH` can name";
        Failure::new("xtask", &error.to_string(), fix)
    })
}
