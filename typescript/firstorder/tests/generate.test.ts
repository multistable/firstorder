// SPDX-License-Identifier: Apache-2.0
// The generated types against the schemas that they are written from. It follows kinegraph's at
// d1a5293.
import { readdir, readFile } from "node:fs/promises";

import { expect, test } from "vitest";

import { files, stale, written } from "../generate.ts";

const SCHEMA = "contracts/describe.json";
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
