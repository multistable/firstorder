// SPDX-License-Identifier: Apache-2.0
// Writes the package's types from the schemas of `contracts/`, a module for each, with a type
// for the root and for each definition of the schema. It follows kinegraph's at d1a5293.
//
// Run from the repository's root:
//
// - `pnpm --dir typescript/firstorder run generate` writes each file that is stale, and prints `wrote <path>`, and
//   removes each module that no schema writes, and prints `removed <path>`;
// - with `--check` it changes nothing, prints `stale <path>` with the command that mends it for each, and exits 1.
import { existsSync } from "node:fs";
import { readdir, readFile, rm, writeFile } from "node:fs/promises";

import { compile, type JSONSchema } from "json-schema-to-typescript";

const COMMAND = "pnpm --dir typescript/firstorder run generate";

/** The repository's root, from which every path here is named. */
const ROOT = new URL("../../", import.meta.url);

/** The folder of the schemas, and the folder of the modules written from them. */
const [SCHEMAS, MODULES] = ["contracts/", "typescript/firstorder/src/contracts/"];

/** Returns each generated file, and the schema that it is written from: one for each schema. */
export async function files(): Promise<{ path: string; schema: string }[]> {
  const names = await readdir(new URL(SCHEMAS, ROOT));
  const schemas = names.filter((name) => name.endsWith(".json")).toSorted();
  return schemas.map((name) => ({
    path: `${MODULES}${name.replace(/\.json$/u, ".ts")}`,
    schema: `${SCHEMAS}${name}`,
  }));
}

/** Returns each module of the folder of generated files that no schema writes now, such as one whose schema moved. */
export async function orphans(): Promise<string[]> {
  const owed = new Set((await files()).map(({ path }) => path));
  const names = await readdir(new URL(MODULES, ROOT));
  const modules = names.filter((name) => name.endsWith(".ts")).map((name) => `${MODULES}${name}`);
  return modules.filter((path) => !owed.has(path)).toSorted();
}

/** Returns the name of a definition's type: `card.created` is `CardCreated`. */
export function named(key: string): string {
  return key.replaceAll(/(?:^|[^A-Za-z0-9]+)([A-Za-z0-9])/gu, (_whole, first: string) =>
    first.toUpperCase(),
  );
}

/** Returns whether a value read from a schema is an object of it, and no list. */
function isSchema(value: unknown): value is JSONSchema {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/**
 * Returns the schema with each reference that stands beside other words, such as a description,
 * made a reference of its own, so that the type of the definition that it reaches is named where
 * it is used, and not written out again.
 */
function referenced(node: unknown): unknown {
  if (Array.isArray(node)) {
    return node.map((item) => referenced(item));
  }
  if (!isSchema(node)) {
    return node;
  }
  const entries = Object.entries(node).map(([key, value]) => [key, referenced(value)] as const);
  const { $ref: reference, ...rest } = Object.fromEntries(entries);
  if (typeof reference !== "string") {
    return rest;
  }
  return Object.keys(rest).length === 0
    ? { $ref: reference }
    : { ...rest, allOf: [{ $ref: reference }] };
}

/** Returns each declaration of a module that the generator wrote, by the name that it declares, with the comment above it. */
function declarations(text: string): Map<string, string> {
  const found = new Map<string, string>();
  let comment = "";
  for (const part of text.split(/\n(?=\/\*\*|export )/u)) {
    const name = /^export (?:type|interface) (\w+)/mu.exec(part)?.[1];
    if (name === undefined) {
      comment = part.trim();
    } else {
      found.set(name, `${comment}\n${part.trim()}`.trim());
      comment = "";
    }
  }
  return found;
}

/** Returns the types that a schema states, as its generated file holds them: its root's, and a type for each of its definitions, each once. */
export async function written(schema: string): Promise<string> {
  const read: unknown = referenced(JSON.parse(await readFile(new URL(schema, ROOT), "utf8")));
  if (!isSchema(read)) {
    throw new TypeError(`\`${schema}\` is no schema`);
  }
  const all: unknown = read["$defs"];
  const definitions = Object.entries(isSchema(all) ? all : {});
  const options = {
    // A field that the schema does not name is the reader's to pass over, and is no part of the type.
    additionalProperties: false,
    bannerComment: "",
    // Each definition is written once, by its own name, and no type that it reaches is written with it.
    declareExternallyReferenced: false,
  };
  const name = named(schema.replaceAll(/^.*\/|\.json$/gu, ""));
  // A root that is one of its definitions, by its title, is written as that definition.
  const own = definitions.some(([key]) => key === read.title);
  const roots: [string, JSONSchema][] = own ? [] : [[name, read]];
  const each = definitions.map(([key, definition]): [string, JSONSchema] => [
    named(key),
    { ...(isSchema(definition) ? definition : {}), $defs: all },
  ]);
  const parts = await Promise.all(
    [...roots, ...each].map(async ([owner, whole]): Promise<[string, string]> => [
      owner,
      await compile(whole, owner, options),
    ]),
  );
  // A declaration that two parts write is the one of the part that it is named for.
  const kept = new Map<string, string>();
  const helpers = new Set<string>();
  const types = new Set(each.map(([owner]) => owner));
  for (const [owner, text] of parts) {
    for (const [declared, declaration] of declarations(text)) {
      if (!kept.has(declared) || declared === owner) {
        kept.set(declared, declaration);
      }
      // What a definition's part writes by a name of the compiler's own is no type of the contract.
      if (owner !== name && !types.has(declared)) {
        helpers.add(declared);
      }
    }
  }
  for (const helper of helpers) {
    const word = new RegExp(`\\b${helper}\\b`, "u");
    const reached = [...kept].some(([other, text]) => other !== helper && word.test(text));
    if (!reached) {
      kept.delete(helper);
    }
  }
  const banner = `// SPDX-License-Identifier: Apache-2.0
// Written from \`${schema}\`, and never by hand, by:
//     ${COMMAND}`;
  return `${[banner, ...kept.values()].join("\n\n")}\n`;
}

/** Returns whether the committed text, or none where the file does not exist, is not what its schema says now. */
export function stale(committed: string | undefined, text: string): boolean {
  return committed !== text;
}

/** Writes a file where it is stale, or with `check` only finds that it is. Returns the line that says so, or none. */
async function renew(check: boolean, path: string, schema: string): Promise<string[]> {
  const place = new URL(path, ROOT);
  const committed = existsSync(place) ? await readFile(place, "utf8") : undefined;
  const text = await written(schema);
  if (!stale(committed, text)) {
    return [];
  }
  if (check) {
    process.exitCode = 1;
    return [`stale ${path}: run \`${COMMAND}\`, and commit what it writes`];
  }
  await writeFile(place, text);
  return [`wrote ${path}`];
}

/** Removes a module that no schema writes, or with `check` only finds it. Returns the line that says so. */
async function removed(check: boolean, path: string): Promise<string> {
  if (check) {
    process.exitCode = 1;
    return `stale ${path}: run \`${COMMAND}\`, which removes it, and commit what it changes`;
  }
  await rm(new URL(path, ROOT));
  return `removed ${path}`;
}

if (import.meta.main) {
  const words = process.argv.slice(2);
  const check = words.length === 1 && words[0] === "--check";
  if (!check && words.length > 0) {
    throw new Error("give nothing, which writes the files, or `--check`");
  }
  const listed = await files();
  const said = await Promise.all(listed.map(({ path, schema }) => renew(check, path, schema)));
  const left = await Promise.all((await orphans()).map((path) => removed(check, path)));
  for (const line of [...said.flat(), ...left]) {
    // oxlint-disable-next-line eslint/no-console -- this is a program, and the line is what it says
    console.log(line);
  }
}
