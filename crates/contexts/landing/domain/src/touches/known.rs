// SPDX-License-Identifier: Apache-2.0
//! The table of known paths, by ecosystem: which paths show which touch, as law 14 of landing's page states. It is the one place where a path is known for what it is.

use wire::landing::FilePath;

use super::Touch;
use super::Touch::{Agent, Binary, Build, Ci, Dependencies, Guides, Tests};
use Shape::{Around, Ends, Kind, Name, Under, Within};

/// How a row of [`KNOWN`] knows a path. A path's parts are parted by `/`, its last part is the file's name, and every other part is a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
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
    /// A file of this kind: the letters after the last full stop of its name, with at least one character before that stop, compared whatever their case: `png` knows `assets/Logo.PNG`.
    Kind(&'static str),
}

impl Shape {
    /// Returns whether this shape knows `path`. Every text but a kind is compared as it is written, character by character.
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
            Self::Kind(kind) => name.rsplit_once('.').is_some_and(|(stem, letters)| {
                !stem.is_empty() && letters.eq_ignore_ascii_case(kind)
            }),
        }
    }
}

/// One row of [`KNOWN`]: a touch, and how a path that shows it is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    /// What a path of this shape touches; for [`Touch::Tests`], that it holds a test.
    pub touch: Touch,
    /// How such a path is known.
    pub shape: Shape,
}

/// Returns the row whose paths of `shape` show `touch`.
const fn row(touch: Touch, shape: Shape) -> Row {
    Row { touch, shape }
}

/// The table of known paths, by ecosystem: each row a touch and how a path that shows it is known. A path that no row knows shows nothing by itself.
pub const KNOWN: &[Row] = &[
    // Dependencies. Rust.
    row(Dependencies, Name("Cargo.toml")),
    row(Dependencies, Name("Cargo.lock")),
    // JavaScript and TypeScript.
    row(Dependencies, Name("package.json")),
    row(Dependencies, Name("package-lock.json")),
    row(Dependencies, Name("npm-shrinkwrap.json")),
    row(Dependencies, Name("yarn.lock")),
    row(Dependencies, Name("pnpm-lock.yaml")),
    row(Dependencies, Name("pnpm-workspace.yaml")),
    row(Dependencies, Name("bun.lock")),
    row(Dependencies, Name("bun.lockb")),
    row(Dependencies, Name(".npmrc")),
    row(Dependencies, Name(".yarnrc")),
    row(Dependencies, Name(".yarnrc.yml")),
    // Python.
    row(Dependencies, Name("pyproject.toml")),
    row(Dependencies, Name("uv.lock")),
    row(Dependencies, Name("poetry.lock")),
    row(Dependencies, Name("Pipfile")),
    row(Dependencies, Name("Pipfile.lock")),
    row(Dependencies, Around("requirements", ".txt")),
    row(Dependencies, Name("requirements.txt")),
    row(Dependencies, Around("constraints", ".txt")),
    row(Dependencies, Name("constraints.txt")),
    // Go.
    row(Dependencies, Name("go.mod")),
    row(Dependencies, Name("go.sum")),
    row(Dependencies, Name("go.work")),
    row(Dependencies, Name("go.work.sum")),
    // Ruby.
    row(Dependencies, Name("Gemfile")),
    row(Dependencies, Name("Gemfile.lock")),
    row(Dependencies, Kind("gemspec")),
    // The JVM.
    row(Dependencies, Name("pom.xml")),
    row(Dependencies, Name("build.gradle")),
    row(Dependencies, Name("build.gradle.kts")),
    row(Dependencies, Name("settings.gradle")),
    row(Dependencies, Name("settings.gradle.kts")),
    row(Dependencies, Name("gradle.lockfile")),
    row(Dependencies, Name("libs.versions.toml")),
    // .NET.
    row(Dependencies, Kind("csproj")),
    row(Dependencies, Kind("fsproj")),
    row(Dependencies, Name("packages.lock.json")),
    row(Dependencies, Name("Directory.Packages.props")),
    row(Dependencies, Name("NuGet.config")),
    // PHP, Elixir, Swift, Dart and Nix.
    row(Dependencies, Name("composer.json")),
    row(Dependencies, Name("composer.lock")),
    row(Dependencies, Name("mix.exs")),
    row(Dependencies, Name("mix.lock")),
    row(Dependencies, Name("Package.swift")),
    row(Dependencies, Name("Package.resolved")),
    row(Dependencies, Name("pubspec.yaml")),
    row(Dependencies, Name("pubspec.lock")),
    row(Dependencies, Name("flake.nix")),
    row(Dependencies, Name("flake.lock")),
    // The build. Rust.
    row(Build, Name("build.rs")),
    row(Build, Under(".cargo")),
    row(Build, Name("rust-toolchain")),
    row(Build, Name("rust-toolchain.toml")),
    // Make and its kin.
    row(Build, Name("Makefile")),
    row(Build, Name("GNUmakefile")),
    row(Build, Name("justfile")),
    row(Build, Name("Justfile")),
    row(Build, Name("CMakeLists.txt")),
    // Containers.
    row(Build, Name("Dockerfile")),
    row(Build, Around("Dockerfile.", "")),
    row(Build, Kind("dockerfile")),
    row(Build, Name("Containerfile")),
    row(Build, Name("compose.yml")),
    row(Build, Name("compose.yaml")),
    row(Build, Name("docker-compose.yml")),
    row(Build, Name("docker-compose.yaml")),
    row(Build, Under(".devcontainer")),
    // Toolchains' pins.
    row(Build, Name(".tool-versions")),
    row(Build, Name("mise.toml")),
    row(Build, Name(".mise.toml")),
    row(Build, Name(".nvmrc")),
    row(Build, Name(".node-version")),
    row(Build, Name(".python-version")),
    row(Build, Name(".ruby-version")),
    row(Build, Name(".go-version")),
    row(Build, Name(".sdkmanrc")),
    row(Build, Name("gradle-wrapper.properties")),
    row(Build, Name("gradlew")),
    row(Build, Name("mvnw")),
    row(Build, Under(".mvn")),
    // Install hooks, and hooks that a checkout runs.
    row(Build, Name("setup.py")),
    row(Build, Name("setup.cfg")),
    row(Build, Under(".husky")),
    row(Build, Under(".githooks")),
    row(Build, Name(".pre-commit-config.yaml")),
    row(Build, Name("lefthook.yml")),
    row(Build, Name(".envrc")),
    // CI.
    row(Ci, Under(".github/workflows")),
    row(Ci, Under(".github/actions")),
    row(Ci, Under(".forgejo/workflows")),
    row(Ci, Under(".gitea/workflows")),
    row(Ci, Name(".gitlab-ci.yml")),
    row(Ci, Under(".circleci")),
    row(Ci, Under(".buildkite")),
    row(Ci, Under(".woodpecker")),
    row(Ci, Name("azure-pipelines.yml")),
    row(Ci, Name("bitbucket-pipelines.yml")),
    row(Ci, Name("Jenkinsfile")),
    row(Ci, Name(".travis.yml")),
    row(Ci, Name(".drone.yml")),
    // What an agent loads: its settings, hooks, tool servers and skills.
    row(Agent, Within(".claude")),
    row(Agent, Within(".agents")),
    row(Agent, Within(".codex")),
    row(Agent, Within(".gemini")),
    row(Agent, Within(".cursor")),
    row(Agent, Within(".windsurf")),
    row(Agent, Within(".kiro")),
    row(Agent, Within(".roo")),
    row(Agent, Within(".continue")),
    row(Agent, Within(".vscode")),
    row(Agent, Name(".mcp.json")),
    row(Agent, Name(".aider.conf.yml")),
    // What an agent is told to read.
    row(Guides, Name("AGENTS.md")),
    row(Guides, Name("AGENT.md")),
    row(Guides, Name("CLAUDE.md")),
    row(Guides, Name("CLAUDE.local.md")),
    row(Guides, Name("GEMINI.md")),
    row(Guides, Name(".cursorrules")),
    row(Guides, Name(".windsurfrules")),
    row(Guides, Name(".clinerules")),
    row(Guides, Name("copilot-instructions.md")),
    row(Guides, Under(".github/instructions")),
    row(Guides, Under(".github/prompts")),
    // Tests, which a pull touches by removing one.
    row(Tests, Within("tests")),
    row(Tests, Within("test")),
    row(Tests, Within("__tests__")),
    row(Tests, Ends("_test.go")),
    row(Tests, Around("test_", ".py")),
    row(Tests, Ends("_test.py")),
    row(Tests, Ends(".test.js")),
    row(Tests, Ends(".test.jsx")),
    row(Tests, Ends(".test.ts")),
    row(Tests, Ends(".test.tsx")),
    row(Tests, Ends(".spec.js")),
    row(Tests, Ends(".spec.jsx")),
    row(Tests, Ends(".spec.ts")),
    row(Tests, Ends(".spec.tsx")),
    row(Tests, Ends("Test.java")),
    row(Tests, Ends("Tests.java")),
    row(Tests, Ends("Test.kt")),
    row(Tests, Ends("Tests.cs")),
    row(Tests, Ends("Tests.swift")),
    row(Tests, Ends("_spec.rb")),
    row(Tests, Ends("_test.rb")),
    row(Tests, Ends("_test.exs")),
    row(Tests, Ends("_test.dart")),
    // Binary files, by their kind. Images and documents.
    row(Binary, Kind("png")),
    row(Binary, Kind("jpg")),
    row(Binary, Kind("jpeg")),
    row(Binary, Kind("gif")),
    row(Binary, Kind("bmp")),
    row(Binary, Kind("ico")),
    row(Binary, Kind("webp")),
    row(Binary, Kind("avif")),
    row(Binary, Kind("tif")),
    row(Binary, Kind("tiff")),
    row(Binary, Kind("psd")),
    row(Binary, Kind("pdf")),
    // Archives and packages.
    row(Binary, Kind("zip")),
    row(Binary, Kind("gz")),
    row(Binary, Kind("tgz")),
    row(Binary, Kind("bz2")),
    row(Binary, Kind("xz")),
    row(Binary, Kind("zst")),
    row(Binary, Kind("7z")),
    row(Binary, Kind("rar")),
    row(Binary, Kind("tar")),
    row(Binary, Kind("jar")),
    row(Binary, Kind("war")),
    row(Binary, Kind("whl")),
    row(Binary, Kind("egg")),
    row(Binary, Kind("apk")),
    row(Binary, Kind("deb")),
    row(Binary, Kind("rpm")),
    row(Binary, Kind("dmg")),
    row(Binary, Kind("msi")),
    // Compiled code.
    row(Binary, Kind("exe")),
    row(Binary, Kind("dll")),
    row(Binary, Kind("so")),
    row(Binary, Kind("dylib")),
    row(Binary, Kind("a")),
    row(Binary, Kind("o")),
    row(Binary, Kind("obj")),
    row(Binary, Kind("lib")),
    row(Binary, Kind("bin")),
    row(Binary, Kind("wasm")),
    row(Binary, Kind("class")),
    row(Binary, Kind("dex")),
    row(Binary, Kind("pyc")),
    row(Binary, Kind("node")),
    // Fonts, sound, video and stores.
    row(Binary, Kind("ttf")),
    row(Binary, Kind("otf")),
    row(Binary, Kind("woff")),
    row(Binary, Kind("woff2")),
    row(Binary, Kind("eot")),
    row(Binary, Kind("mp3")),
    row(Binary, Kind("wav")),
    row(Binary, Kind("ogg")),
    row(Binary, Kind("flac")),
    row(Binary, Kind("mp4")),
    row(Binary, Kind("mov")),
    row(Binary, Kind("webm")),
    row(Binary, Kind("sqlite")),
];
