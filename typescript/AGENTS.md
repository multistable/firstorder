The TypeScript client.

`typescript/firstorder` is the package `firstorder`, which holds the types of the contracts and a call for each endpoint of the program that takes a token. Every TypeScript file of the repository is held to the settings that this hub names, but where [`ui/AGENTS.md`](../ui/AGENTS.md) says otherwise of its own.

## Rules

- **Three files at the root set the rules of all TypeScript:** `tsconfig.base.json` for the compiler, `.oxlintrc.jsonc` for oxlint, and `.prettierrc.yaml` for the layout. A package extends the first, and adds only what it runs on, what it may read and what it publishes, so that every package is judged alike. Held by review.
- **Every name is typed, with no way round:** the compiler is strict, and oxlint refuses `any` and an assertion that a value is not null. Held by the checks `tsc` and `lint`.
- **Every exported name states its type,** so that a file's declarations can be written from that file alone. Held by the setting `isolatedDeclarations` in `typescript/firstorder/tsconfig.json`.
- **TypeScript only checks here:** Node and vitest strip the types, so a file holds no syntax that cannot be erased. Held by the setting `erasableSyntaxOnly` in `tsconfig.base.json`.
- **`typescript/firstorder/src/contracts/` is written from the schemas of `contracts/`, a module for each, never by hand,** so that a type cannot drift from what the program publishes. A reference into another contract is an import of that contract's module, so each type is written once. A set that may grow is a text by its type, and its known values stand beside it, as `ROLE_VALUES` and `KnownRole` beside `Role`: code that names one types it by these, so that a misspelt one does not compile. A set that a contract states in place, as an event's `kind`, has no type of its own and none of the two. After a change to a contract, run the generator. Held by the check `gen`.
- **`typescript/firstorder/src/api/` is written from the document of the endpoints, `contracts/api.json`, a module for each collection, never by hand,** so that the TypeScript client calls what the program answers, by the types that it publishes. A collection's commands stand in a module of their own, `cards-commands.ts`, and those past what one file may hold in the next, `cards-commands-2.ts`; the collection's module passes them on, so a caller imports `cards.ts` alone. An endpoint whose `security` is an empty list has no call: a forge alone calls it, by a signature that no caller of this client can make. Unlike the types, a call is code, so every check of code judges it. Held by this member's check `gen`, which `cargo xtask verify` runs and `cargo xtask gen --check` does not, and by the test `the_typescript_client_calls_each_endpoint_of_the_table`, which makes each call to the built program and names the endpoint that has none.
- **A call is sent once, and the TypeScript client keeps nothing and decides nothing:** it tries nothing again, follows no redirect, reads a refusal as an answer, and fails with `Unanswered` where no envelope answers, or where lines break off before their end or hold one that is no JSON, so that a rule is the server's alone. The TypeScript client is tested against the built program, never a copy of it; a listener stands only for what the program would not answer. Held by `tests/send.test.ts`, and by review.
- **The package has a lock of its own, and takes no release younger than 14 days,** so that a bad release is most often withdrawn before it is taken. Held by the check `install`, which takes the lock as it is, and by `minimumReleaseAge` in the package's `pnpm-workspace.yaml`. The packages of `ui/` share their workspace's lock.
- **A test file mirrors what it tests:** `tests/<path>.test.ts` for `src/<path>.ts`, as `tests/contracts/describe.test.ts` for `src/contracts/describe.ts`. The generator's tests are `tests/generate.test.ts`, over the repository's own contracts, and `tests/references.test.ts`, `tests/titles.test.ts` and, in the first file, the tests of a document of OpenAPI, of a part that states no shape and of known values, over contracts that `tests/placed.ts` places in a folder of their own; those of `calls.ts` are `tests/calls.test.ts`. The tests of `crates/hosts/firstorder` run `tests/call.ts` against the built program. Held by review.
- **A test ends within 4 seconds,** as in the other languages. Held by the setting `--testTimeout` in `typescript/firstorder/package.json`.
- **Prettier lays out every file under `typescript/`,** but what `.prettierignore` names, which a program writes. Held by the check `layout`.
- **A file opens with what it is,** in a `//` comment under its licence, **and each export under `src/` says what it is** in a `/** */` comment above it, so that a reader knows a file and a name before their code. Held by STRUCT-008 and STRUCT-009.
- **What the code under a package's `src/` throws is a class of its own that extends `Error`,** so that a caller tells failures apart by their class. Its tests and its scripts, as `generate.ts`, are no caller's, and may throw the language's own. Held by NAME-006.
- **The rules of Rust's code hold here too:** a suppression silences one of oxlint's rules on one line and says why, and none of ours is turned off (LINTS-002); a test says its scenario in three parts (TEST-005); a file holds at most 500 lines (STRUCT-001, by oxlint's `max-lines`), and a folder at most 15 files of code, counted with those of Rust (STRUCT-006). The count leaves out a file that opens with the generator's whole header, and the other rules that read code leave out the folder of the types, which `gen` judges; ast-grep's word is looked for there too.

## Map

<!-- begin generated map -->
<!-- end generated map -->

- `typescript/firstorder/package.json`: the package, its scripts, and its tools at their versions.
- `typescript/firstorder/generate.ts`: writes the types from the schemas of `contracts/`, and the calls that `typescript/firstorder/calls.ts` makes of its document of the endpoints; `typescript/firstorder/references.ts` says what a reference into another contract names.
- `typescript/firstorder/parts.ts`: the parts of a schema that the compiler reads, and what the generator refuses of them before it compiles.
- `typescript/firstorder/src/contracts/`: the types; `typescript/firstorder/src/api/`, the calls; `typescript/firstorder/src/send.ts`, what carries each; and `typescript/firstorder/tests/`, the tests.

## Language

Owns:

- **package**: a folder with a `package.json` of its own, which pnpm installs and npm would publish. `firstorder` is the one here. Another sense than a package of `ui/`'s workspace, which shares the workspace's lock and is never published (`ui/AGENTS.md`), and than Cargo's package, which is a crate.
- **TypeScript client**: this package, which holds the types of the contracts and makes the program's calls. It is not the client of `crates/cli/client`, which makes each call of the command line and of a pool's runner to the server and reads its answer.
- **call (of the TypeScript client)**: a function that sends one request to one endpoint and brings back its envelope, or gives its lines one by one, or fails as unanswered where neither came.
- **lock (of a package)**: a package's `pnpm-lock.yaml`, which names every package that it installs, at one version and by the hash of its bytes. Another sense than the lock of `ui/`'s workspace, which its packages share.

Reads from [`members.toml`](../members.toml): check.

Never says: workspace, alone, for which it says package; client, alone, for which it says TypeScript client; lane; ledger.

## Commands

Put `target/tools/bin` first on your `PATH`, so that `node` and `pnpm` are the pinned ones.

```sh
cargo xtask verify --member typescript  # every check of the member
pnpm --dir typescript/firstorder install --frozen-lockfile  # once, and when the lock changes
pnpm --dir typescript/firstorder run test tests/generate.test.ts  # one file's tests
pnpm --dir typescript/firstorder run generate  # writes the types and the calls again, after a contract changes
typescript/firstorder/node_modules/.bin/prettier --write typescript  # lays the files out
```
