The design system, its kit and its tools.

`ui/` is a pnpm workspace with one lock: `design-system`, which [`design-system/README.md`](design-system/README.md) opens; `tools`, the programs that write and check it; and `packages/kit`, its kit in React. Each is held to the settings that [`typescript/AGENTS.md`](../typescript/AGENTS.md) names, but where a rule here says otherwise. [`ORIGIN.md`](ORIGIN.md) says where it comes from; [`README.md`](README.md), what was left behind, kept and added.

## Rules

- **A package of the workspace reads what it imports only by a name that its own manifest names,** so that the kit reads nothing of the TypeScript client, and no package of the workspace reads another's files by their path. Held by each one's `rootDir`, which refuses a file of code outside it (TS6059); by `hoistWorkspacePackages: false` in `ui/pnpm-workspace.yaml`, which links no package of the workspace into pnpm's own folder (TS2307); by oxlint's `no-restricted-imports`, which refuses an import by a path through `node_modules`, and `consistent-type-imports`, which refuses a type written as `import("…")`, whatever its path; and by pnpm's strict layout, which leaves unresolved a name that neither the importer's manifest nor the workspace's names (TS2307): the planted faults of `tools/xtask/planted/ui/` show each. A reader holds the rest: that `ui/package.json` names only the door's tools, which no code imports, and that no package of the workspace imports another's JSON file, which `rootDir` does not judge.
- **The workspace has one lock, and takes no release younger than 14 days,** so that a bad release is most often withdrawn before it is taken. Held by the check `install`, which takes the lock as it is, and by `minimumReleaseAge` in `ui/pnpm-workspace.yaml`.
- **The tools' exports need not state their types,** since nothing reads their declarations: `ui/tools/tsconfig.json` leaves out the client's `isolatedDeclarations`. The planted faults of TypeScript stand beside the tools' code, but that one. Held by `tools/xtask/tests/xtask/planted.rs`.
- **A test ends within 4 seconds,** as in the other languages. Held by the setting `--testTimeout` in `ui/tools/package.json`.
- **A generated file and the canvas are written by their programs, never by hand, but for the sheet that the boards link,** which no program writes: whoever signs a new one copies it there. Held by the checks `gen` and `draw`, and by the tests "the committed generated files are what their sources write", "the committed canvas is what its sources draw" and "the generated sheet is the signed-off one, byte for byte".
- **What a board of a canvas draws, and what a design rule says, changes only where the change is signed off.** The boards, the sheet that they link, `kit.css` and `additions.css` are laid out by no tool. Held by review, and by the root `.prettierignore`.
- **Change this file in the change that adds a package to the workspace, or a word to its language.** Held by review.

## Map

<!-- begin generated map -->
<!-- end generated map -->

- `ui/design-system/`: the design tokens, the leaves, the kit in CSS, the faces and the canvas.
- `ui/tools/`: the programs, their modules in `src/` and their tests in `tests/`. `generate.ts` writes the generated files; `draw.ts` the canvas, from `src/draw/`; `boards.ts` checks each board of a canvas. `src/findings.ts` writes a finding in the form that GitHub reads, which the member's checks read.
- `ui/packages/kit/`: the kit in React, by area in `src/<area>/`. `src/state/` draws a state.

## Language

Owns:

- **workspace (of pnpm)**: `ui/`, whose packages pnpm installs together from one lock. The TypeScript client is no package of it, and has a lock of its own. Another sense than Cargo's workspace, whose crates `crates/AGENTS.md` states.
- **package (of the workspace)**: `design-system`, `tools` or `packages/kit`, a folder with a `package.json` of its own that pnpm installs from the workspace's lock, and npm never publishes. Another sense than the TypeScript client's package, which `typescript/AGENTS.md` states.
- **lock (of the workspace)**: `ui/pnpm-lock.yaml`, which its packages share, and which names everything that they install from the registry, each at one version and by the hash of its bytes. Another sense than a package's lock, which the TypeScript client has.
- **lock (of a managed object)**: the mark and the manager's name that an object carries which a manager manages, such as a repository's settings (`k-lock`): its edits are off, and say where it is changed. Another sense than the workspace's lock.
- **design system**: `ui/design-system/`, what the screens are drawn to: the design tokens, the leaves, the kit in CSS, the faces and the canvas.
- **design token**: a named value of `foundations/tokens.json`, in one of three layers: raw (a value), meaning (what a value is for) and component (a part's own). Never access's token, which a caller shows to act as an actor.
- **leaf**: a file of the design system that holds design rules.
- **design rule**: a rule of a leaf, by its id, `DS-<AREA>-<NNN>`, with its why and what holds it. `design-rules.md` lists them.
- **kit**: the parts that the boards of a canvas and the screens are drawn with; in CSS, `components/kit.css` and `components/additions.css`; in React, the components of `ui/packages/kit/`.
- **part**: a set of the kit's classes, each named `k-`, drawn as one thing.
- **addition**: a part of `additions.css`, this product's own beside kinegraph's.
- **sheet**: the stylesheet that `generate.ts` writes from the design tokens, the faces, the kit and the additions. Another sense than the sheet over the page.
- **sheet (over the page)**: the part that holds what stands over a page (`k-sheet`): what a search found, which hangs from its field at a desk and fills a phone, and, on a phone, a plan's pane.
- **face**: a typeface of `fonts/`, beside its open licence.
- **canvas**: the drawings of the design system, or of a screen, before any code of it is written; a folder under `canvases/`, with the copy of the sheet that they link.
- **board (of a canvas)**: one drawing of a canvas. Never the board that work flows on, which the context `board` keeps.
- **post-it**: a note on a board of a canvas, which says a choice, or names the additions that the board draws.
- **state (of the kit)**: one of the conditions that the kit draws a thing in, each with its look. Which state a value of the TypeScript client takes is a screen's to say. Never the state of board's piece or of a check, which are board's, nor of a pull or of a status, which are landing's.
- **look (of a state)**: how the kit draws a state: the shape of its mark, its tone and its word.
- **shape (of a mark)**: one of the forms that a mark takes, each unlike every other in form or fill, so that a state reads without colour. Never a published shape, which is the wire's.
- **tone**: the colour that the kit draws a state in, one of the five that its classes `k-tone-` give.
- **mark (of a state)**: a state's shape in its tone, in a box of 16 by 16. Assistive technology does not read it, since the state's word stands beside it. Another sense than landing's mark, a status that the program sets on a commit.
- **Needs you**: what waits on the reader. This word and those after it are said at a screen, and no page of the specification states them yet, but for what _way in_ names.
- **Outside any plan**: the pieces of no plan.
- **Board, Table**: the two sides of a project's control of two.
- **Delivered**: the view of what closed, a line for each close and each revert: landed, answered, dropped, reverted. "What closed" is the part's name in the design system alone.
- **reverts … its landing of …, by …**: what a revert's line says of the landing that it undid.
- **trace (of a piece)**: its one timeline of events, over every session and turn. Another sense than a request's trace, which `crates/AGENTS.md` states.
- **Live, Back to live**: a trace kept at its end, and the press that goes back to it.
- **calls, files changed so far**: what stands under an agent's note, and what stands at the head of a trace.
- **reached, not yet reached**: said of a comment and its agent.
- **The planner**: who writes a planner's summary, a comment on how its plan stands.
- **held for, Pass on, Edit, then pass on**: an agent's words held for a member, and the presses that pass them on, as written or changed.
- **Send**: the press of a comment.
- **Nothing found**: what search says where it finds nothing.
- **keeping up, paused at line N**: a list that follows the organisation's feed, and one that the reader paused.
- **out of reach, Offline**: what was read before and cannot be read now, and the word that a page says of it.
- **Reading**: a page that is not read yet.
- **managed by**: who manages what a lock holds.
- **way in**: how a piece came in: board's **channel**.
- **broken**: a place of the organisation's set-up that is broken; disabled, suspended and repair are said of the places themselves.

Reads from [`tools/AGENTS.md`](../tools/AGENTS.md): finding; from [`members.toml`](../members.toml): check.

Translates at: a screen, where the pages' card is a piece, their board, the place, a project, and their project, an aim inside that place, a plan (DS-WORDS-001). Board's page owns the three words in other senses: its piece is a part of a card's work, its project a card whose work other cards do, and its plan that project's brief.

Never says: lane; ledger; board, alone, for a board of a canvas. These hold for what is written for the repository; the design system's own files, its tools' among them, keep the words that they were signed off with.

## Commands

Put `target/tools/bin` first on your `PATH`, so that `node` and `pnpm` are the pinned ones.

```sh
cargo xtask verify --member ui  # every check of the member
pnpm --dir ui install --frozen-lockfile  # once, and when the lock changes
pnpm --dir ui run gen  # writes the generated files
pnpm --dir ui run draw  # writes the canvas
pnpm --dir ui run boards  # checks each board of a canvas
pnpm --dir ui/tools run test tests/findings.test.ts  # one file's tests
ui/node_modules/.bin/prettier --write ui  # lays the files out
```
