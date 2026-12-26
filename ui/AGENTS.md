The design system, its kit and its tools.

`ui/` is a pnpm workspace with one lock: `tools`, the programs that write and check the design system, and `packages/kit`, its kit in React. Each package of the workspace is held to the settings that [`typescript/AGENTS.md`](../typescript/AGENTS.md) names, but where a rule here says otherwise.

## Rules

- **A package of the workspace reads what it imports only by a name that its own manifest names,** so that the kit reads nothing of the TypeScript client, and no package of the workspace reads another's files by their path. Held by each one's `rootDir`, which refuses a file of code outside it (TS6059); by `hoistWorkspacePackages: false` in `ui/pnpm-workspace.yaml`, which links no package of the workspace into pnpm's own folder (TS2307); by oxlint's `no-restricted-imports`, which refuses an import by a path through `node_modules`, and `consistent-type-imports`, which refuses a type written as `import("…")`, whatever its path; and by pnpm's strict layout, which leaves unresolved a name that neither the importer's manifest nor the workspace's names (TS2307): the planted faults of `tools/xtask/planted/ui/` show each. A reader holds the rest: that `ui/package.json` names only the door's tools, which no code imports, and that no package of the workspace imports another's JSON file, which `rootDir` does not judge.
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

- **workspace (of pnpm)**: `ui/`, whose packages pnpm installs together from one lock. The TypeScript client is no package of it, and has a lock of its own. Another sense than Cargo's workspace, whose crates `crates/AGENTS.md` states.
- **package (of the workspace)**: `tools` or `packages/kit`, a folder with a `package.json` of its own that pnpm installs from the workspace's lock, and npm never publishes. Another sense than the TypeScript client's package, which `typescript/AGENTS.md` states.
- **lock (of the workspace)**: `ui/pnpm-lock.yaml`, which its packages share, and which names everything that they install from the registry, each at one version and by the hash of its bytes. Another sense than a package's lock, which the TypeScript client has.
- **kit**: the parts that the boards of a canvas and the screens are drawn with; in React, the components of `ui/packages/kit/`.
- **canvas**: the drawings of the design system, or of a screen, before any code of it is written.
- **board (of a canvas)**: one drawing of a canvas. Never the board that a project's work flows on, which the context `board` keeps.
- **state (of the kit)**: one of the conditions that the kit draws a thing in, each with its look. Which state a value of the TypeScript client takes is a screen's to say. Never the state of a piece or of a check, which are the board's, nor of a pull or of a status, which are landing's.
- **look (of a state)**: how the kit draws a state: the shape of its mark, its tone and its word.
- **shape (of a mark)**: one of the forms that a mark takes, each unlike every other in form or fill, so that a state reads without colour. Never a published shape, which is the wire's.
- **tone**: the colour that the kit draws a state in, one of the five that its classes `k-tone-` give.
- **mark (of a state)**: a state's shape in its tone, in a box of 16 by 16. Assistive technology does not read it, since the state's word stands beside it. Another sense than landing's mark, a status that the program sets on a commit.

Reads from [`tools/AGENTS.md`](../tools/AGENTS.md): finding; from [`members.toml`](../members.toml): check.

Never says: lane; ledger; board, alone, for a board of a canvas.

## Commands

Put `target/tools/bin` first on your `PATH`, so that `node` and `pnpm` are the pinned ones.

```sh
cargo xtask verify --member ui  # every check of the member
pnpm --dir ui install --frozen-lockfile  # once, and when the lock changes
pnpm --dir ui/tools run test tests/findings.test.ts  # one file's tests
ui/node_modules/.bin/prettier --write ui  # lays the files out
```
