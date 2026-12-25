The design system, its kit and its tools.

`ui/` is a pnpm workspace with one lock: `tools`, the programs that write and check the design system, and `packages/kit`, its kit in React. Each package is held to the settings that [`typescript/AGENTS.md`](../typescript/AGENTS.md) names, but where a rule here says otherwise.

## Rules

- **A package reads another only by its name, and only one that its own manifest names,** so that the kit reads nothing of the TypeScript client, and no package reads another's files by their path. Held by each package's `rootDir`, which refuses a file of code outside the package (TS6059); by `hoistWorkspacePackages: false` in `ui/pnpm-workspace.yaml`, which links no package of the workspace into pnpm's own folder (TS2307); by oxlint's `no-restricted-imports`, which refuses a path through `node_modules`; and by pnpm's strict layout, which leaves unresolved a name that neither the package's manifest nor the workspace's names (TS2307): the planted faults of `tools/xtask/planted/ui/` show each. A reader holds the rest: that `ui/package.json` names only the door's tools, which no code imports, and that no package imports another's JSON file, which `rootDir` does not judge.
- **The workspace has one lock, and takes no release younger than 14 days,** so that a bad release is most often withdrawn before it is taken. Held by the check `install`, which takes the lock as it is, and by `minimumReleaseAge` in `ui/pnpm-workspace.yaml`.
- **The tools' exports need not state their types,** since nothing reads their declarations: `ui/tools/tsconfig.json` leaves out the client's `isolatedDeclarations`. The planted faults of TypeScript stand beside the tools' code, but that one. Held by `tools/xtask/tests/xtask/planted.rs`.
- **A test ends within 4 seconds,** as in the other languages. Held by the setting `--testTimeout` in `ui/tools/package.json`.
- **Change this file in the change that adds a package to the workspace, or a word to its language.** Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->

- `ui/tools/`: the programs of the design system, their modules in `src/` and their tests in `tests/`. `src/findings.ts` writes a finding in the form that GitHub reads, which the member's checks read.
- `ui/packages/kit/`: the kit in React, by area in `src/<area>/`. `src/state/` draws a state.

## Language

Owns:

- **workspace**: `ui/`, the packages that pnpm installs together from one lock, `ui/pnpm-lock.yaml`. The TypeScript client is no package of it, and has a lock of its own.
- **kit**: the parts that the boards and the screens are drawn with; in React, the components of `ui/packages/kit/`.
- **look (of a state)**: how the kit draws a state: the shape of its mark, its tone and its word.
- **mark**: a state's shape in its tone, in a box of 16 by 16. Assistive technology does not read it, since the state's word stands beside it.

Reads from [`typescript/AGENTS.md`](../typescript/AGENTS.md): package and lock; from [`tools/AGENTS.md`](../tools/AGENTS.md): finding; from [`members.toml`](../members.toml): check.

Never says: ledger.

## Commands

Put `target/tools/bin` first on your `PATH`, so that `node` and `pnpm` are the pinned ones.

```sh
cargo xtask verify --member ui  # every check of the member
pnpm --dir ui install --frozen-lockfile  # once, and when the lock changes
pnpm --dir ui/tools run test tests/findings.test.ts  # one file's tests
ui/node_modules/.bin/prettier --write ui  # lays the files out
```
