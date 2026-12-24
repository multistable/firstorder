// SPDX-License-Identifier: Apache-2.0
// The generated types against the schemas that they are written from. It follows kinegraph's at
// d1a5293.
import { mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

import { expect, onTestFinished, test } from "vitest";

import { files, generate, named, orphans, type Place, stale, written } from "../generate.ts";

const SCHEMA = "contracts/describe.json";

/** The repository's root, from which a schema and a module are named. */
const ROOT = new URL("../../../", import.meta.url);

/** Returns the names of the types of a schema's definitions. */
async function definitions(schema: string): Promise<string[]> {
  const read: unknown = JSON.parse(await readFile(new URL(schema, ROOT), "utf8"));
  const all = typeof read === "object" && read !== null && "$defs" in read ? read.$defs : {};
  return Object.keys(all ?? {}).map((key) => named(key));
}

/** Returns the name of the type of a schema's root: that of its title, or of its file. */
async function titled(schema: string): Promise<string> {
  const read: unknown = JSON.parse(await readFile(new URL(schema, ROOT), "utf8"));
  const title = typeof read === "object" && read !== null && "title" in read ? read.title : "";
  return named(
    typeof title === "string" && title !== "" ? title : schema.replaceAll(/^.*\/|\.json$/gu, ""),
  );
}

/** Returns each name that a module exports, as often as it exports it: those that it declares, and those that it passes on from another module. */
async function exports(path: string): Promise<string[]> {
  const text = await readFile(new URL(path, ROOT), "utf8");
  const declared = [...text.matchAll(/^export (?:type|interface) (\w+)/gmu)];
  const passed = [...text.matchAll(/^export type \{ ([^}]+) \};$/gmu)];
  return [
    ...declared.map(([, name]) => name ?? ""),
    ...passed.flatMap(([, names]) => (names ?? "").split(", ")),
  ];
}

/** Returns a place in a folder of its own, removed once the test ends, whose `contracts/` holds the schemas given by their file's names, and whose `modules/` is empty. */
async function placed(schemas: Record<string, unknown>): Promise<Place> {
  const folder = await mkdtemp(join(tmpdir(), "generate-"));
  onTestFinished(() => rm(folder, { recursive: true }));
  const root = pathToFileURL(`${folder}/`);
  await Promise.all(["contracts/", "modules/"].map((made) => mkdir(new URL(made, root))));
  const writes = Object.entries(schemas).map(([name, schema]) =>
    writeFile(new URL(`contracts/${name}`, root), JSON.stringify(schema)),
  );
  await Promise.all(writes);
  return { root, schemas: "contracts/", modules: "modules/" };
}

/** Returns the text of a module of a place. */
function module(place: Place, name: string): Promise<string> {
  return readFile(new URL(`${place.modules}${name}`, place.root), "utf8");
}

/** Two contracts that refer to one another: the first to a code and to the root of the second, which refers to a note of the first. */
const PAIR = {
  "a.json": {
    title: "Answer",
    description: "An answer, which names a code and a sighting of the other contract.",
    type: "object",
    properties: { why: { $ref: "#/$defs/Why" }, seen: { $ref: "b.json" } },
    required: ["why"],
    $defs: {
      Why: { $ref: "b.json#/$defs/Code" },
      Note: { type: "string", description: "A note." },
    },
  },
  "b.json": {
    title: "Seen",
    description: "A sighting, with a note of the first contract.",
    type: "object",
    properties: { note: { $ref: "a.json#/$defs/Note" }, code: { $ref: "#/$defs/Code" } },
    required: ["note"],
    $defs: { Code: { enum: ["lost", "late"], description: "Why it was seen." } },
  },
};

/** What the generator writes for the first of the pair. */
const ANSWER = `// SPDX-License-Identifier: Apache-2.0
// Written from \`contracts/a.json\`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Code as Why, Seen } from "./b.ts";

export type { Why };

/**
 * An answer, which names a code and a sighting of the other contract.
 */
export interface Answer {
  why: Why;
  seen?: Seen;
}

/**
 * A note.
 */
export type Note = string;
`;

/** What the generator writes for the second of the pair. */
const SEEN = `// SPDX-License-Identifier: Apache-2.0
// Written from \`contracts/b.json\`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type { Note } from "./a.ts";

/**
 * A sighting, with a note of the first contract.
 */
export interface Seen {
  note: Note;
  code?: Code;
}

/**
 * Why it was seen.
 */
export type Code = "lost" | "late";
`;
const committed = await readFile(new URL("../src/contracts/describe.ts", import.meta.url), "utf8");

/**
 * Each schema of `contracts/` is written to a module of its own, named as the schema is.
 *
 * Scenario: the generated files are listed beside the schemas that the repository holds.
 *
 * Expected behavior:
 * - each schema, and nothing else, is listed, in the order of its name;
 * - the schema `describe.json` is written to `src/contracts/describe.ts`.
 */
test("each schema has a module of its own", async () => {
  const names = await readdir(new URL("../../../contracts/", import.meta.url));
  const schemas = names.filter((name) => name.endsWith(".json")).toSorted();

  const listed = await files();

  expect(listed.map(({ schema }) => schema)).toEqual(schemas.map((name) => `contracts/${name}`));
  expect(listed.find(({ schema }) => schema === SCHEMA)?.path).toBe(
    "typescript/firstorder/src/contracts/describe.ts",
  );
});

/**
 * Every definition of every contract is a type of the client, once, by its own name.
 *
 * Scenario: for each schema of `contracts/`, the names of its definitions are counted against the types that its committed module exports.
 *
 * Expected behavior:
 * - each definition is exported, by its name, and no name is exported twice: so one that the schema's root does not reach, as a command's or an event's, is there too;
 * - nothing else is exported but the root's type: no part of a definition that the compiler names on its own.
 */
test("every definition of every contract is a type of the client", async () => {
  const counted = await Promise.all(
    (await files()).map(async ({ path, schema }) => {
      const [names, rooted, exported] = await Promise.all([
        definitions(schema),
        titled(schema),
        exports(path),
      ]);
      const missing = names.filter((name) => !exported.includes(name));
      const twice = exported.filter((name, at) => exported.indexOf(name) !== at);
      // The root's type is the one that may be no definition.
      const stated = new Set([...names, rooted]);
      const others = exported.filter((name) => !stated.has(name));
      return { schema, missing, twice, others };
    }),
  );

  const wrong = counted.filter(
    ({ missing, twice, others }) => missing.length + twice.length + others.length > 0,
  );
  expect(wrong).toEqual([]);
  expect(counted.length).toBeGreaterThan(0);
});

/**
 * No module is left that no schema writes.
 *
 * Scenario: the modules of `src/contracts/` are listed beside the schemas of `contracts/`.
 *
 * Expected behavior:
 * - none is left over, as one would be whose schema moved or went.
 */
test("no module is left that no schema writes", async () => {
  expect(await orphans()).toEqual([]);
});

/**
 * The committed types are what their schema says now.
 *
 * Scenario: the types of `describe` are written again from the committed schema.
 *
 * Expected behavior:
 * - the committed file is not stale.
 */
test("the committed types are what their schema says", async () => {
  expect(stale(committed, await written(SCHEMA))).toBe(false);
});

/**
 * Types that were edited by hand, or left behind by a change of their schema, are stale.
 *
 * Scenario: the committed types are planted with one fault at a time: a field's name changed, the last line feed lost, and no file at all.
 *
 * Expected behavior:
 * - each is stale.
 */
test("planted types are stale", async () => {
  const text = await written(SCHEMA);
  const renamed = committed.replace("version:", "release:");
  expect(renamed).not.toBe(committed);

  const planted = [renamed, committed.trimEnd(), undefined];

  expect(planted.map((types) => stale(types, text))).toEqual([true, true, true]);
});

/**
 * A reference into another contract is an import of that contract's type from its module, so each type is written once, and two contracts that refer to one another import from one another.
 *
 * Scenario: the pair of contracts is written, then checked.
 *
 * Expected behavior:
 * - the first imports the second's code by the name that its own definition gives it, and passes that name on, and imports the second's root;
 * - the second imports the first's note, and neither declares what the other defines;
 * - once written, nothing is stale.
 */
test("a reference into another contract is an import of its module", async () => {
  const place = await placed(PAIR);

  const said = await generate(false, place);

  expect(said).toEqual(["wrote modules/a.ts", "wrote modules/b.ts"]);
  expect([await module(place, "a.ts"), await module(place, "b.ts")]).toEqual([ANSWER, SEEN]);
  expect(await generate(true, place)).toEqual([]);
});

/**
 * A reference to a contract or to a definition that does not exist fails the generation, with the contract and the reference.
 *
 * Scenario: one contract refers to a file that is not there, and another to a definition that the second of the pair does not hold.
 *
 * Expected behavior:
 * - each is refused, by the contract that refers and the reference, with what is missing.
 */
test("a reference to what does not exist fails with the contract and the reference", async () => {
  const place = await placed({
    ...PAIR,
    "lost.json": { type: "object", properties: { gone: { $ref: "c.json" } } },
    "late.json": { type: "object", properties: { gone: { $ref: "b.json#/$defs/Gone" } } },
  });

  const [lost, late] = ["contracts/lost.json", "contracts/late.json"].map((schema) =>
    written(schema, place),
  );

  await expect(lost).rejects.toThrow(
    "`contracts/lost.json` refers to `c.json`: `contracts/c.json` does not exist",
  );
  await expect(late).rejects.toThrow(
    "`contracts/late.json` refers to `b.json#/$defs/Gone`: `contracts/b.json` defines no `Gone`",
  );
});

/**
 * Two definitions that each are a reference to the other alone name no type, and fail in words.
 *
 * Scenario: the first contract's `X` is the second's `Y`, and the second's `Y` is the first's `X`.
 *
 * Expected behavior:
 * - writing the first is refused, naming the way round.
 */
test("two definitions that name one another fail in words", async () => {
  const place = await placed({
    "a.json": { $defs: { X: { $ref: "b.json#/$defs/Y" } } },
    "b.json": { $defs: { Y: { $ref: "a.json#/$defs/X" } } },
  });

  const refused = written("contracts/a.json", place);

  await expect(refused).rejects.toThrow(
    "`contracts/a.json` refers to `b.json#/$defs/Y`: it leads back to itself, through contracts/b.json#/$defs/Y and contracts/a.json#/$defs/X, and so names no type",
  );
});

/**
 * The checks of freshness and of modules left over count a module that another imports from as any other.
 *
 * Scenario: the pair is checked before it is written; then it is written, the module of the second removed, and a module written that no contract writes.
 *
 * Expected behavior:
 * - before, both modules are stale;
 * - after, the second is stale, and the module of no contract is left over.
 */
test("the checks count a module that another imports from as any other", async () => {
  const place = await placed(PAIR);
  const before = await generate(true, place);
  await generate(false, place);
  await rm(new URL("modules/b.ts", place.root));
  await writeFile(new URL("modules/c.ts", place.root), "");

  const after = await generate(true, place);

  const mend = "run `pnpm --dir typescript/firstorder run generate`";
  expect(before).toEqual([
    `stale modules/a.ts: ${mend}, and commit what it writes`,
    `stale modules/b.ts: ${mend}, and commit what it writes`,
  ]);
  expect(after).toEqual([
    `stale modules/b.ts: ${mend}, and commit what it writes`,
    `stale modules/c.ts: ${mend}, which removes it, and commit what it changes`,
  ]);
});
