// SPDX-License-Identifier: Apache-2.0
//! The known paths, by ecosystem: which paths show which touch, as law 14 of landing's page states. It is the one place where a path is known for what it is.

use wire::landing::FilePath;

use super::Touch;
use super::Touch::{Agent, Binary, Build, Ci, Dependencies, Guides, Tests};
use PathPattern::{Around, Ends, Extension, Name, Under, Within};

/// The pattern of a known path: how a [`KnownPath`] knows a path. A path's parts are parted by `/`, its last part is the file's name, and every other part is a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathPattern {
    /// A file of this name, in any folder, the root among them: `Cargo.lock` knows `Cargo.lock` and `vendor/Cargo.lock`.
    Name(&'static str),
    /// A file whose name begins with the first text and ends with the second, with at least one character between, in any folder: `requirements` and `.txt` know `requirements-dev.txt`.
    Around(&'static str, &'static str),
    /// A file under this folder, which stands at the repository's root, at any depth below it: `.github/workflows` knows `.github/workflows/ci.yml`, and not `app/.github/workflows/ci.yml`.
    Under(&'static str),
    /// A file under a folder of this name, wherever that folder stands: `__tests__` knows `src/__tests__/a.js`.
    Within(&'static str),
    /// A file whose name ends with this text, with at least one character before it, in any folder: `_test.go` knows `src/main_test.go`.
    Ends(&'static str),
    /// A file of this extension, compared whatever its case: `png` knows `assets/Logo.PNG`.
    Extension(&'static str),
}

impl PathPattern {
    /// Returns whether this pattern knows `path`. Every text but an extension is compared as it is written, character by character.
    #[must_use]
    pub fn knows(&self, path: &FilePath) -> bool {
        let path = path.as_str();
        let (folders, name) = path.rsplit_once('/').unwrap_or(("", path));
        match *self {
            Self::Name(whole) => name == whole,
            Self::Around(first, last) => {
                name.len() > first.len() + last.len()
                    && name.starts_with(first)
                    && name.ends_with(last)
            }
            Self::Under(folder) => path
                .strip_prefix(folder)
                .is_some_and(|rest| rest.starts_with('/')),
            Self::Within(folder) => {
                !folders.is_empty() && folders.split('/').any(|part| part == folder)
            }
            Self::Ends(end) => name.len() > end.len() && name.ends_with(end),
            Self::Extension(letters) => {
                extension(name).is_some_and(|its| its.eq_ignore_ascii_case(letters))
            }
        }
    }
}

/// Returns the extension of the file whose name is `name`: the letters after the last full stop of it, with at least one character before that stop; none where it has none.
pub(crate) fn extension(name: &str) -> Option<&str> {
    name.rsplit_once('.')
        .and_then(|(stem, letters)| (!stem.is_empty()).then_some(letters))
}

/// A known path: a touch, and the pattern of the paths that show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnownPath {
    /// What a path of this pattern touches; for [`Touch::Tests`], that it holds a test.
    pub touch: Touch,
    /// How such a path is known.
    pub pattern: PathPattern,
}

/// Returns the known path whose paths of `pattern` show `touch`.
const fn known(touch: Touch, pattern: PathPattern) -> KnownPath {
    KnownPath { touch, pattern }
}

/// The known paths, by ecosystem: each a touch and the pattern of the paths that show it. A path that none knows shows nothing by itself.
///
/// How a path is matched, so that a path that is missed is one more line here:
/// - a name, a beginning, an end and a folder are compared as they are written, character by character, so that a tool that reads a name in more than one case, as make reads `makefile` and `Makefile`, needs a line for each case;
/// - an extension alone is compared whatever its case;
/// - a name, a beginning and an end, an end, an extension, and a folder of a name match at any depth, the root among them; only a folder from the root, [`Under`], matches at the root alone, for what a tool reads only there;
/// - a path may match more than one known path, and shows each of their touches, as a Gradle build script shows both its dependencies and the build.
pub const KNOWN_PATHS: &[KnownPath] = &[
    // Dependencies. Rust.
    known(Dependencies, Name("Cargo.toml")),
    known(Dependencies, Name("Cargo.lock")),
    // JavaScript and TypeScript.
    known(Dependencies, Name("package.json")),
    known(Dependencies, Name("package-lock.json")),
    known(Dependencies, Name("npm-shrinkwrap.json")),
    known(Dependencies, Name("yarn.lock")),
    known(Dependencies, Name("pnpm-lock.yaml")),
    known(Dependencies, Name("pnpm-workspace.yaml")),
    known(Dependencies, Name("bun.lock")),
    known(Dependencies, Name("bun.lockb")),
    known(Dependencies, Name(".npmrc")),
    known(Dependencies, Name(".yarnrc")),
    known(Dependencies, Name(".yarnrc.yml")),
    // Python.
    known(Dependencies, Name("pyproject.toml")),
    known(Dependencies, Name("uv.lock")),
    known(Dependencies, Name("poetry.lock")),
    known(Dependencies, Name("Pipfile")),
    known(Dependencies, Name("Pipfile.lock")),
    known(Dependencies, Around("requirements", ".txt")),
    known(Dependencies, Name("requirements.txt")),
    known(Dependencies, Around("constraints", ".txt")),
    known(Dependencies, Name("constraints.txt")),
    // Go.
    known(Dependencies, Name("go.mod")),
    known(Dependencies, Name("go.sum")),
    known(Dependencies, Name("go.work")),
    known(Dependencies, Name("go.work.sum")),
    // Ruby.
    known(Dependencies, Name("Gemfile")),
    known(Dependencies, Name("Gemfile.lock")),
    known(Dependencies, Extension("gemspec")),
    // The JVM.
    known(Dependencies, Name("pom.xml")),
    known(Dependencies, Name("build.gradle")),
    known(Dependencies, Name("build.gradle.kts")),
    known(Dependencies, Name("settings.gradle")),
    known(Dependencies, Name("settings.gradle.kts")),
    known(Dependencies, Name("gradle.lockfile")),
    known(Dependencies, Name("libs.versions.toml")),
    // .NET.
    known(Dependencies, Extension("csproj")),
    known(Dependencies, Extension("fsproj")),
    known(Dependencies, Name("packages.lock.json")),
    known(Dependencies, Name("Directory.Packages.props")),
    known(Dependencies, Name("NuGet.config")),
    known(Dependencies, Name("NuGet.Config")),
    known(Dependencies, Name("nuget.config")),
    // PHP, Elixir, Swift, Dart and Nix.
    known(Dependencies, Name("composer.json")),
    known(Dependencies, Name("composer.lock")),
    known(Dependencies, Name("mix.exs")),
    known(Dependencies, Name("mix.lock")),
    known(Dependencies, Name("Package.swift")),
    known(Dependencies, Name("Package.resolved")),
    known(Dependencies, Name("pubspec.yaml")),
    known(Dependencies, Name("pubspec.lock")),
    known(Dependencies, Name("flake.nix")),
    known(Dependencies, Name("flake.lock")),
    // The build. Rust.
    known(Build, Name("build.rs")),
    known(Build, Within(".cargo")),
    known(Build, Name("rust-toolchain")),
    known(Build, Name("rust-toolchain.toml")),
    // Make and its kin.
    known(Build, Name("Makefile")),
    known(Build, Name("makefile")),
    known(Build, Name("GNUmakefile")),
    known(Build, Name("justfile")),
    known(Build, Name("Justfile")),
    known(Build, Name("CMakeLists.txt")),
    // Containers.
    known(Build, Name("Dockerfile")),
    known(Build, Around("Dockerfile.", "")),
    known(Build, Extension("dockerfile")),
    known(Build, Name("Containerfile")),
    known(Build, Name("compose.yml")),
    known(Build, Name("compose.yaml")),
    known(Build, Name("docker-compose.yml")),
    known(Build, Name("docker-compose.yaml")),
    known(Build, Under(".devcontainer")),
    // Toolchains' pins.
    known(Build, Name(".tool-versions")),
    known(Build, Name("mise.toml")),
    known(Build, Name(".mise.toml")),
    known(Build, Name(".nvmrc")),
    known(Build, Name(".node-version")),
    known(Build, Name(".python-version")),
    known(Build, Name(".ruby-version")),
    known(Build, Name(".go-version")),
    known(Build, Name(".sdkmanrc")),
    known(Build, Name("gradle-wrapper.properties")),
    known(Build, Name("gradlew")),
    known(Build, Name("build.gradle")),
    known(Build, Name("build.gradle.kts")),
    known(Build, Name("settings.gradle")),
    known(Build, Name("settings.gradle.kts")),
    // MSBuild, which imports these into every project below them.
    known(Build, Name("Directory.Build.props")),
    known(Build, Name("Directory.Build.targets")),
    known(Build, Name("mvnw")),
    known(Build, Under(".mvn")),
    // Install hooks, and hooks that a checkout runs.
    known(Build, Name("setup.py")),
    known(Build, Name("setup.cfg")),
    known(Build, Under(".husky")),
    known(Build, Under(".githooks")),
    known(Build, Name(".pre-commit-config.yaml")),
    known(Build, Name("lefthook.yml")),
    known(Build, Name(".envrc")),
    // CI.
    known(Ci, Under(".github/workflows")),
    known(Ci, Under(".github/actions")),
    known(Ci, Under(".forgejo/workflows")),
    known(Ci, Under(".gitea/workflows")),
    known(Ci, Name(".gitlab-ci.yml")),
    known(Ci, Under(".circleci")),
    known(Ci, Under(".buildkite")),
    known(Ci, Under(".woodpecker")),
    known(Ci, Name("azure-pipelines.yml")),
    known(Ci, Name("bitbucket-pipelines.yml")),
    known(Ci, Name("Jenkinsfile")),
    known(Ci, Name(".travis.yml")),
    known(Ci, Name(".drone.yml")),
    // What an agent loads: its settings, hooks, tool servers and skills.
    known(Agent, Within(".claude")),
    known(Agent, Within(".agents")),
    known(Agent, Within(".codex")),
    known(Agent, Within(".gemini")),
    known(Agent, Within(".cursor")),
    known(Agent, Within(".windsurf")),
    known(Agent, Within(".kiro")),
    known(Agent, Within(".roo")),
    known(Agent, Within(".continue")),
    known(Agent, Within(".vscode")),
    known(Agent, Name(".mcp.json")),
    known(Agent, Name(".aider.conf.yml")),
    // What an agent is told to read.
    known(Guides, Name("AGENTS.md")),
    known(Guides, Name("AGENT.md")),
    known(Guides, Name("CLAUDE.md")),
    known(Guides, Name("CLAUDE.local.md")),
    known(Guides, Name("GEMINI.md")),
    known(Guides, Name(".cursorrules")),
    known(Guides, Name(".windsurfrules")),
    known(Guides, Name(".clinerules")),
    known(Guides, Name("copilot-instructions.md")),
    known(Guides, Under(".github/instructions")),
    known(Guides, Under(".github/prompts")),
    // Tests, which a pull touches by removing one.
    known(Tests, Within("tests")),
    known(Tests, Within("test")),
    known(Tests, Within("__tests__")),
    known(Tests, Ends("_test.go")),
    known(Tests, Around("test_", ".py")),
    known(Tests, Ends("_test.py")),
    known(Tests, Ends(".test.js")),
    known(Tests, Ends(".test.jsx")),
    known(Tests, Ends(".test.ts")),
    known(Tests, Ends(".test.tsx")),
    known(Tests, Ends(".spec.js")),
    known(Tests, Ends(".spec.jsx")),
    known(Tests, Ends(".spec.ts")),
    known(Tests, Ends(".spec.tsx")),
    known(Tests, Ends("Test.java")),
    known(Tests, Ends("Tests.java")),
    known(Tests, Ends("Test.kt")),
    known(Tests, Ends("Tests.cs")),
    known(Tests, Ends("Tests.swift")),
    known(Tests, Ends("_spec.rb")),
    known(Tests, Ends("_test.rb")),
    known(Tests, Ends("_test.exs")),
    known(Tests, Ends("_test.dart")),
    // Binary files, by their extension. Images and documents.
    known(Binary, Extension("png")),
    known(Binary, Extension("jpg")),
    known(Binary, Extension("jpeg")),
    known(Binary, Extension("gif")),
    known(Binary, Extension("bmp")),
    known(Binary, Extension("ico")),
    known(Binary, Extension("webp")),
    known(Binary, Extension("avif")),
    known(Binary, Extension("tif")),
    known(Binary, Extension("tiff")),
    known(Binary, Extension("psd")),
    known(Binary, Extension("pdf")),
    // Archives and packages.
    known(Binary, Extension("zip")),
    known(Binary, Extension("gz")),
    known(Binary, Extension("tgz")),
    known(Binary, Extension("bz2")),
    known(Binary, Extension("xz")),
    known(Binary, Extension("zst")),
    known(Binary, Extension("7z")),
    known(Binary, Extension("rar")),
    known(Binary, Extension("tar")),
    known(Binary, Extension("jar")),
    known(Binary, Extension("war")),
    known(Binary, Extension("whl")),
    known(Binary, Extension("egg")),
    known(Binary, Extension("apk")),
    known(Binary, Extension("deb")),
    known(Binary, Extension("rpm")),
    known(Binary, Extension("dmg")),
    known(Binary, Extension("msi")),
    // Compiled code.
    known(Binary, Extension("exe")),
    known(Binary, Extension("dll")),
    known(Binary, Extension("so")),
    known(Binary, Extension("dylib")),
    known(Binary, Extension("a")),
    known(Binary, Extension("o")),
    known(Binary, Extension("obj")),
    known(Binary, Extension("lib")),
    known(Binary, Extension("bin")),
    known(Binary, Extension("wasm")),
    known(Binary, Extension("class")),
    known(Binary, Extension("dex")),
    known(Binary, Extension("pyc")),
    known(Binary, Extension("node")),
    // Fonts, sound, video and stores.
    known(Binary, Extension("ttf")),
    known(Binary, Extension("otf")),
    known(Binary, Extension("woff")),
    known(Binary, Extension("woff2")),
    known(Binary, Extension("eot")),
    known(Binary, Extension("mp3")),
    known(Binary, Extension("wav")),
    known(Binary, Extension("ogg")),
    known(Binary, Extension("flac")),
    known(Binary, Extension("mp4")),
    known(Binary, Extension("mov")),
    known(Binary, Extension("webm")),
    known(Binary, Extension("sqlite")),
];
