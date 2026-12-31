// SPDX-License-Identifier: Apache-2.0
// The generated types against the schemas that they are written from. It follows kinegraph's at
// d1a5293.
import { readdir, readFile } from "node:fs/promises";

import { expect, test } from "vitest";

import { files, orphans, stale, written } from "../generate.ts";
import { isSchema } from "../parts.ts";
import { named } from "../references.ts";
import { type KnownRole, type Role, ROLE_VALUES } from "../src/contracts/cards-page.ts";
import { header as opened, placed, SIGHTING } from "./placed.ts";

const SCHEMA = "contracts/describe.json";

/** The repository's root, from which a schema and a module are named. */
const ROOT = new URL("../../../", import.meta.url);

/** Returns the names of the types of a schema's definitions. */
async function definitions(schema: string): Promise<string[]> {
  const read: unknown = JSON.parse(await readFile(new URL(schema, ROOT), "utf8"));
  const all = typeof read === "object" && read !== null && "$defs" in read ? read.$defs : {};
  return Object.keys(all ?? {}).map((key) => named(key));
}

/** Returns the name of the constant and of the type of the known values of each set that a schema's root or a definition of it states: `ASK_KIND_VALUES` and `KnownAskKind`. */
async function valued(schema: string): Promise<string[]> {
  const read: unknown = JSON.parse(await readFile(new URL(schema, ROOT), "utf8"));
  const all = isSchema(read) && isSchema(read["$defs"]) ? read["$defs"] : {};
  const parts: [string, unknown][] = [
    [await titled(schema), read],
    ...Object.entries(all).map(([key, value]): [string, unknown] => [named(key), value]),
  ];
  return parts
    .filter(([, part]) => isSchema(part) && "x-known-values" in part)
    .flatMap(([name]) => [
      `${name.replaceAll(/\B[A-Z]/gu, "_$&").toUpperCase()}_VALUES`,
      `Known${name}`,
    ]);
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
  const declared = [...text.matchAll(/^export (?:type|interface|const) (\w+)/gmu)];
  const passed = [...text.matchAll(/^export type \{ ([^}]+) \};$/gmu)];
  return [
    ...declared.map(([, name]) => name ?? ""),
    ...passed.flatMap(([, names]) => (names ?? "").split(", ")),
  ];
}

const committed = await readFile(new URL("../src/contracts/describe.ts", import.meta.url), "utf8");

/**
 * Each schema of `contracts/` is written to a module of its own, named as the schema is.
 *
 * Scenario: the generated files are listed beside the contracts that the repository holds.
 *
 * Expected behavior:
 * - each contract but `api.json`, which is no schema, and nothing else, is listed, in the order of its name;
 * - the schema `describe.json` is written to `src/contracts/describe.ts`.
 */
test("each schema has a module of its own", async () => {
  const names = await readdir(new URL("../../../contracts/", import.meta.url));
  const contracts = names.filter((name) => name.endsWith(".json")).toSorted();
  const schemas = contracts.filter((name) => name !== "api.json");

  const listed = await files();

  expect(listed.map(({ schema }) => schema)).toEqual(schemas.map((name) => `contracts/${name}`));
  expect(listed.find(({ schema }) => schema === SCHEMA)?.path).toBe(
    "typescript/firstorder/src/contracts/describe.ts",
  );
});

/**
 * A document of OpenAPI is told from a schema by what it says, and not by its file's name.
 *
 * Scenario: a folder holds two schemas, one of them with a field named `openapi`, and a document that says its version of OpenAPI, each under a name of no meaning.
 *
 * Expected behavior:
 * - the two schemas are listed, and the document is not.
 */
test("a document of OpenAPI has no module", async () => {
  const place = await placed({
    "a.json": SIGHTING,
    "b.json": { openapi: "3.1.0", paths: {} },
    "c.json": { type: "object", properties: { openapi: { type: "string" } } },
  });

  const listed = await files(place);

  expect(listed.map(({ schema }) => schema)).toEqual(["contracts/a.json", "contracts/c.json"]);
});

/**
 * Every definition of every contract is a type of the TypeScript client, once, by its own name.
 *
 * Scenario: for each schema of `contracts/`, the names of its definitions are counted against the types that its committed module exports.
 *
 * Expected behavior:
 * - each definition is exported, by its name, and no name is exported twice: so one that the schema's root does not reach, as a command's or an event's, is there too;
 * - so are the known values of each set that states them, as a constant and as a type;
 * - nothing else is exported but the root's type: no part of a definition that the compiler names on its own.
 */
test("every definition of every contract is a type of the TypeScript client", async () => {
  const counted = await Promise.all(
    (await files()).map(async ({ path, schema }) => {
      const [names, values, rooted, exported] = await Promise.all([
        definitions(schema),
        valued(schema),
        titled(schema),
        exports(path),
      ]);
      const owed = [...names, ...values];
      const missing = owed.filter((name) => !exported.includes(name));
      const twice = exported.filter((name, at) => exported.indexOf(name) !== at);
      // The root's type is the one that may be no definition.
      const stated = new Set([...owed, rooted]);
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
 * A part of a schema that says what it is and states no shape may be any value, so it is of no type that would refuse one.
 *
 * Scenario: the types are written of a schema with a field that is a description alone, a field that is an object of any fields, and a field named `description`; and with a definition that is a description alone.
 *
 * Expected behavior:
 * - the field and the definition that are descriptions alone are `unknown`, each under its sentence;
 * - the object of any fields stays an object, and the field named `description` keeps its type.
 */
test("a part that states no shape may be any value", async () => {
  const place = await placed({
    "seen.json": {
      title: "Seen",
      type: "object",
      required: ["any", "open", "described"],
      properties: {
        any: { description: "Whatever was seen." },
        open: { type: "object", additionalProperties: true },
        described: { type: "object", properties: { description: { type: "string" } } },
      },
      $defs: { Other: { description: "Whatever else was seen." } },
    },
  });

  const text = await written("contracts/seen.json", place);

  expect(text).toBe(`${opened("seen.json")}
export interface Seen {
  /**
   * Whatever was seen.
   */
  any: unknown;
  open: {
    [k: string]: unknown;
  };
  described: {
    description?: string;
  };
}

/**
 * Whatever else was seen.
 */
export type Other = unknown;
`);
});

/**
 * A set that may grow has the values that its contract knows beside its type, and its type stays a text.
 *
 * Scenario: the types are written of a schema whose root and one of whose definitions are each a set that states its known values, and of one with a set that a field states in place.
 *
 * Expected behavior:
 * - after the type of the root and of the definition stand their known values, in the contract's order, as a constant, and as a type made of it;
 * - the set that a field states in place is a text, with nothing beside it.
 */
test("the known values of a set stand beside its type", async () => {
  const place = await placed({
    "colour.json": {
      title: "Colour",
      type: "string",
      "x-known-values": { red: "As blood.", green: "As grass." },
      $defs: { SignKind: { type: "string", "x-known-values": { stop_here: "Stop." } } },
    },
    "seen.json": {
      title: "Seen",
      type: "object",
      required: ["who"],
      properties: { who: { type: "string", "x-known-values": { person: "Somebody." } } },
    },
  });

  const [sets, seen] = await Promise.all([
    written("contracts/colour.json", place),
    written("contracts/seen.json", place),
  ]);

  expect(sets).toBe(`${opened("colour.json")}
export type Colour = string;

/**
 * Each value of \`Colour\` that its contract knows.
 */
export const COLOUR_VALUES = [
  "red",
  "green",
] as const;

/**
 * A value of \`Colour\` that its contract knows.
 */
export type KnownColour = (typeof COLOUR_VALUES)[number];

export type SignKind = string;

/**
 * Each value of \`SignKind\` that its contract knows.
 */
export const SIGN_KIND_VALUES = [
  "stop_here",
] as const;

/**
 * A value of \`SignKind\` that its contract knows.
 */
export type KnownSignKind = (typeof SIGN_KIND_VALUES)[number];
`);
  expect(seen).toBe(`${opened("seen.json")}
export interface Seen {
  who: string;
}
`);
});

/**
 * A role that is misspelt does not compile where a known one is asked for, and a newer server's is a role all the same.
 *
 * Scenario: a role of the contract, one that is misspelt and one that no contract knows yet are each written down, the second in code that the compiler is to refuse.
 *
 * Expected behavior:
 * - the compiler takes the first as a known role, refuses the second as one, and takes the third as a role;
 * - the constant holds the first and neither of the others.
 */
test("a known value that is misspelt does not compile", () => {
  const spelt: KnownRole = "needs_person";
  // @ts-expect-error -- the contract knows no role by this name
  const misspelt: KnownRole = "needs_persons";
  const newer: Role = "proving";

  expect(
    [spelt, misspelt, newer].map((role) => ROLE_VALUES.some((known) => known === role)),
  ).toEqual([true, false, false]);
});

/** Returns the strings of a constant of two that the shape check, `tools/xtask/src/checks/shape.rs`, declares, as `const HEADER: [&str; 2] = ["…", "…"];`. */
async function constant(name: string): Promise<string[]> {
  const shape = await readFile(new URL("tools/xtask/src/checks/shape.rs", ROOT), "utf8");
  const body = new RegExp(String.raw`const ${name}: \[&str; 2\] = \[([^\]]*)\];`, "u").exec(shape);
  return [...(body?.[1] ?? "").matchAll(/"([^"]*)"/gu)].map(([, text]) => text ?? "");
}

/**
 * Each committed module opens with the header by which the shape check knows a file that the generator wrote, so that its folder is left out of the count of files that a folder may hold.
 *
 * Scenario: the shape check's two constants of the header are read from its source; the first three lines of each module of `src/contracts/` are read beside them.
 *
 * Expected behavior:
 * - the check declares the licence's and the command's lines, and the two halves of the line that names the contract;
 * - each module opens with the licence, then the line that names its own contract between the two halves, then the command.
 */
test("each committed module opens with the header that the shape check knows", async () => {
  const [header, from] = await Promise.all([constant("HEADER"), constant("FROM")]);
  const [licence = "", command = ""] = header;
  const [before = "", after = ""] = from;

  const read = await Promise.all(
    (await files()).map(async ({ path, schema }) => {
      const text = await readFile(new URL(path, ROOT), "utf8");
      return {
        path,
        opens: text.split("\n").slice(0, 3),
        owed: [licence, `${before}${schema}${after}`, command],
      };
    }),
  );

  expect([header.length, from.length]).toEqual([2, 2]);
  expect(read.filter(({ opens, owed }) => opens.join("\n") !== owed.join("\n"))).toEqual([]);
  expect(read.length).toBeGreaterThan(0);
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
