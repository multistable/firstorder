The Python tools, and the packages to come.

`python/` is the uv workspace of the tools that hold the Python under `python/` to its rules. It holds no package yet: the Python client and the agent enter here, each with its tests, and the tool that runs their tests is locked with the first of them.

## Rules

- **One file sets the rules of the Python under `python/`,** [`python/pyproject.toml`](pyproject.toml). A package's own manifest, once there is one, says what the package is, and sets no rule. Held by review.
- **Each tool is locked by the hashes of its files, and no release younger than 14 days is taken,** since a bad one is most often withdrawn in its first days. Held by the check `install`, which takes the lock as it is, and by `exclude-newer` in `python/pyproject.toml`.
- **A tool is locked once a check runs it, and not before, at the one version that `python/pyproject.toml` names,** so that a new lock moves no tool that judges a change. Held by review.
- **ruff lays out every Python file under `python/`,** as it does by itself, with the length of a line that the other languages here have. Held by the check `layout`.
- **Change this file in the change that adds a package, a tool, or a rule that is Python's alone,** so that it stays true. Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->

- `python/pyproject.toml`: the workspace, each tool at its version, and every rule.
- `python/uv.lock`: each tool's files, by their hashes.
- `python/.python-version`: the Python that the tools run on, the oldest that the repository's Python supports.

## Language

Owns:

- **package**: a folder under `python/` with a `pyproject.toml` of its own, which uv builds; none stands here yet. Not TypeScript's package, a folder with a `package.json`.
- **lock**: `python/uv.lock`, which names each tool at one version and by the hashes of its files. Not the TypeScript client's lock, `typescript/firstorder/pnpm-lock.yaml`.

Reads from [`members.toml`](../members.toml): check.

Never says: lane; ledger.

## Commands

Put `target/tools/bin` first on your `PATH`, so that `uv` is the pinned one.

```sh
cargo xtask verify --member python  # every check of the member
uv run --directory python --locked ruff format  # lays the files out
uv lock --directory python  # writes the lock again, after a tool's version changes
```
