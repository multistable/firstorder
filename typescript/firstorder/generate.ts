// SPDX-License-Identifier: Apache-2.0
// Writes the package's types from the schemas of `contracts/`, a module for each, with a type
// for the root and for each definition of the schema; and the calls from the document of the
// endpoints, as `calls.ts` says. It follows kinegraph's at d1a5293.
//
// Run from the repository's root:
//
// - `pnpm --dir typescript/firstorder run generate` writes each file that is stale, and prints `wrote <path>`, and
//   removes each module that no contract writes, and prints `removed <path>`;
// - with `--check` it changes nothing, prints `stale <path>` with the command that mends it for each, and exits 1.
//
// A reference into another contract, `<file>.json` or `<file>.json#/$defs/<Name>`, is written as an
// import of that contract's type from its module, so the package holds each type once, as the
// contracts do. A definition that is such a reference alone is passed on by its own name, and
// another that is the same reference is declared as the first; an import whose name the module
// holds already, by a definition or its root, goes by its module's namespace, as
// `refusal.Refusal`, so a contract's name must make one, and no two contracts that a module
// imports from may make the same. Two contracts that refer to one another import from one
// another, which TypeScript resolves, since an import of types is erased; two definitions that
// are each a reference to the other alone name no type, and fail. A title stands at a contract's
// root alone: the compiler names a definition's type by it, in place of its key, and another
// part's, which it then declares nowhere, so such a contract fails, and says to remove it. So
// does a reference within a contract to any part but its root or a definition, which the compiler
// reads where the reference stands.
//
// A set that may grow is a text by its type, and its contract states the values that it knows, as
// `x-known-values`. Where the set is a root or a definition, those stand beside its type, as
// `ROLE_VALUES` and `KnownRole` beside `Role`. A set that a field states in place has no type of its
// own for them to stand beside, so none is written.
import { existsSync } from "node:fs";
import { mkdir, readdir, readFile, rm, writeFile } from "node:fs/promises";

import { compile, type JSONSchema } from "json-schema-to-typescript";

import { calls, DOCUMENT } from "./calls.ts";
import { contained, isSchema, untitled } from "./parts.ts";
import { type Imported, isElsewhere, named, type Place, resolved, rooted } from "./references.ts";

const COMMAND = "pnpm --dir typescript/firstorder run generate";

/** The repository's own place. */
const HERE: Place = {
  root: new URL("../../", import.meta.url),
  schemas: "contracts/",
  modules: "typescript/firstorder/src/contracts/",
  calls: "typescript/firstorder/src/api/",
};

/** Returns each generated file, and the schema that it is written from: one for each contract but a document of OpenAPI, which says so in its `openapi` and is no schema. */
export async function files(place: Place = HERE): Promise<{ path: string; schema: string }[]> {
  const folder = new URL(place.schemas, place.root);
  const names = (await readdir(folder)).filter((name) => name.endsWith(".json")).toSorted();
  const contracts = await Promise.all(
    names.map(async (name): Promise<[string, unknown]> => [
      name,
      JSON.parse(await readFile(new URL(name, folder), "utf8")),
    ]),
  );
  const schemas = contracts.filter(([, read]) => !(isSchema(read) && "openapi" in read));
  return schemas.map(([name]) => ({
    path: `${place.modules}${name.replace(/\.json$/u, ".ts")}`,
    schema: `${place.schemas}${name}`,
  }));
}

/** Returns the path of each module that a folder of a place holds, or none where it has no such folder. */
async function held(place: Place, folder: string): Promise<string[]> {
  const at = new URL(folder, place.root);
  const names = existsSync(at) ? await readdir(at) : [];
  return names.filter((name) => name.endsWith(".ts")).map((name) => `${folder}${name}`);
}

/** Returns each module of the two folders of generated files that no contract writes now, such as one whose schema moved. */
export async function orphans(place: Place = HERE): Promise<string[]> {
  const owed = new Set([
    ...(await files(place)).map(({ path }) => path),
    ...(await calls(place)).keys(),
  ]);
  const modules = [...(await held(place, place.modules)), ...(await held(place, place.calls))];
  return modules.filter((path) => !owed.has(path)).toSorted();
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

/** Returns each reference into another contract that a schema holds, once. */
function elsewhere(node: unknown, found: Set<string> = new Set()): Set<string> {
  if (isElsewhere(node)) {
    found.add(node.$ref);
  } else if (Array.isArray(node) || isSchema(node)) {
    for (const value of Object.values(node)) {
      elsewhere(value, found);
    }
  }
  return found;
}

/** Returns whether a part of a schema is a description alone, which states no shape. A map of fields whose one field is named `description` is none, since what it holds there is a schema and no text. */
function isShapeless(node: unknown): node is JSONSchema {
  return isSchema(node) && Object.keys(node).length === 1 && typeof node.description === "string";
}

/** Returns the schema with each reference into another contract written as the name of the type that it imports, and each part that states no shape as `unknown`, which the compiler would take for an object. */
function imported(node: unknown, names: Map<string, string>): unknown {
  if (isElsewhere(node)) {
    return { tsType: names.get(node.$ref) };
  }
  if (isShapeless(node)) {
    return { ...node, tsType: "unknown" };
  }
  if (Array.isArray(node)) {
    return node.map((item) => imported(item, names));
  }
  if (!isSchema(node)) {
    return node;
  }
  const entries = Object.entries(node).map(([key, value]) => [key, imported(value, names)]);
  return Object.fromEntries(entries);
}

/** Fails where two contracts that a schema imports from would go by one namespace, as `card-x.json` and `card_x.json` both would by `cardX`, naming both. */
function apart(schema: string, found: Imported[]): void {
  for (const one of found) {
    const other = found.find((it) => it.space === one.space && it.contract !== one.contract);
    if (other !== undefined) {
      const both = `\`${one.contract}\` and \`${other.contract}\``;
      throw new Error(
        `\`${schema}\` refers to \`${one.reference}\` and \`${other.reference}\`: ${both} would both be imported as \`${one.space}\`: rename one of them`,
      );
    }
  }
}

/**
 * What a schema takes from other contracts: what it imports, each by the name that it goes by
 * here; the definitions that are such a reference alone, which its module passes on by their own
 * names; and each other definition that is the same reference alone, by the name that it passes on.
 */
interface Borrowed {
  imports: Imported[];
  passed: string[];
  same: [string, string][];
}

/** Returns what a schema takes from other contracts. A name of its own, by a definition or its root, makes an import of that name go by its module's namespace. */
async function borrowed(place: Place, schema: string, read: JSONSchema): Promise<Borrowed> {
  const all: unknown = read["$defs"];
  const entries = Object.entries(isSchema(all) ? all : {});
  // Each reference by the definitions that are it alone, in the schema's order.
  const aliases = new Map<string, string[]>();
  for (const [key, value] of entries) {
    if (isElsewhere(value)) {
      aliases.set(value.$ref, [...(aliases.get(value.$ref) ?? []), named(key)]);
    }
  }
  const own = entries.filter(([, value]) => !isElsewhere(value)).map(([key]) => named(key));
  const found = await Promise.all(
    [...elsewhere(read)].map((reference) => resolved(place, schema, reference)),
  );
  apart(schema, found);
  const wanted = found.map((one) => aliases.get(one.reference)?.[0] ?? one.name);
  const lists = [...aliases.values()];
  const taken = new Set([...own, rooted(read, schema), ...lists.flat()]);
  const imports = found.map((one, at) => {
    const alias = aliases.get(one.reference)?.[0];
    const shared = wanted.filter((name) => name === one.name).length > 1;
    const plain = alias === undefined && (taken.has(one.name) || shared);
    const local = plain ? `${one.space}.${one.name}` : (alias ?? wanted[at] ?? one.name);
    return Object.assign(one, { local });
  });
  const same = lists.flatMap(([first = "", ...others]) =>
    others.map((other): [string, string] => [other, first]),
  );
  return { imports, passed: lists.map(([first = ""]) => first), same };
}

/** Returns the lines that import the types of other contracts and pass on those that it defines by them, or none. */
function headed({ imports, passed, same }: Borrowed): string[] {
  const modules = [...new Set(imports.map(({ module }) => module))].toSorted();
  const lines: string[] = [];
  for (const module of modules) {
    const from = imports.filter((one) => one.module === module);
    const spaced = from.find(({ local }) => local.includes("."));
    const plain = from.filter(({ local }) => !local.includes("."));
    const names = plain.map(({ name, local }) => (name === local ? name : `${name} as ${local}`));
    if (spaced !== undefined) {
      lines.push(`import type * as ${spaced.space} from "${module}";`);
    }
    if (names.length > 0) {
      lines.push(`import type { ${names.toSorted().join(", ")} } from "${module}";`);
    }
  }
  const head = lines.length > 0 ? [lines.join("\n")] : [];
  const on = passed.length > 0 ? [`export type { ${passed.toSorted().join(", ")} };`] : [];
  // By code unit, as every list here is sorted, so that no machine's locale orders them otherwise.
  const also = same.map(([other, first]) => `export type ${other} = ${first};`).toSorted();
  return [...head, ...on, ...(also.length > 0 ? [also.join("\n")] : [])];
}

/**
 * Returns the declarations that the parts of a schema wrote, each once: a declaration that two
 * parts write is the one of the part that it is named for, and one that a definition's part writes
 * by a name of the compiler's own, and that no other reads, is no type of the contract.
 */
function merged(parts: [string, string][], root: string, types: Set<string>): Map<string, string> {
  const kept = new Map<string, string>();
  const helpers = new Set<string>();
  for (const [owner, text] of parts) {
    for (const [declared, declaration] of declarations(text)) {
      if (!kept.has(declared) || declared === owner) {
        kept.set(declared, declaration);
      }
      if (owner !== root && !types.has(declared)) {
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
  return kept;
}

/**
 * Returns what is written beside the type of a set that may grow: the values that its contract knows, in
 * the contract's order, as a constant and as a type; or nothing where the schema states none. The set's own
 * type stays a text, since a value that only a newer program knows is one of the set too.
 */
function knownOf(name: string, schema: unknown): string[] {
  const values: unknown = isSchema(schema) ? schema["x-known-values"] : undefined;
  if (!isSchema(values)) {
    return [];
  }
  const constant = `${name.replaceAll(/(?<=[a-z0-9])(?=[A-Z])/gu, "_").toUpperCase()}_VALUES`;
  const lines = Object.keys(values).map((value) => `  ${JSON.stringify(value)},\n`);
  return [
    `/**\n * Each value of \`${name}\` that its contract knows.\n */\nexport const ${constant} = [\n${lines.join("")}] as const;`,
    `/**\n * A value of \`${name}\` that its contract knows.\n */\nexport type Known${name} = (typeof ${constant})[number];`,
  ];
}

/** Returns the header of a generated file, which names the contract that it is written from. */
function banner(contract: string): string {
  return `// SPDX-License-Identifier: Apache-2.0
// Written from \`${contract}\`, and never by hand, by:
//     ${COMMAND}`;
}

/** Returns the types that a schema states, as its generated file holds them: what it imports from other contracts, its root's type, and a type for each of its definitions, each once, and beside each of these what `knownOf` writes. */
export async function written(schema: string, place: Place = HERE): Promise<string> {
  const raw: unknown = referenced(JSON.parse(await readFile(new URL(schema, place.root), "utf8")));
  if (!isSchema(raw)) {
    throw new TypeError(`\`${schema}\` is no schema`);
  }
  untitled(schema, raw);
  contained(schema, raw);
  const taken = await borrowed(place, schema, raw);
  const { imports } = taken;
  const read = imported(raw, new Map(imports.map(({ reference, local }) => [reference, local])));
  const all: unknown = isSchema(read) ? read["$defs"] : undefined;
  const given: unknown = raw["$defs"];
  const mine = Object.entries(isSchema(given) ? given : {}).filter(
    ([, value]) => !isElsewhere(value),
  );
  const definitions = mine.map(([key]): [string, unknown] => [key, isSchema(all) ? all[key] : {}]);
  const options = {
    // A field that the schema does not name is the reader's to pass over, and is no part of the type.
    additionalProperties: false,
    bannerComment: "",
    // Each definition is written once, by its own name, and no type that it reaches is written with it.
    declareExternallyReferenced: false,
  };
  const name = named(schema.replaceAll(/^.*\/|\.json$/gu, ""));
  // A root that is one of its definitions, by its title, is written as that definition.
  const own = definitions.some(([key]) => key === raw.title);
  const roots: [string, JSONSchema][] = own || !isSchema(read) ? [] : [[name, read]];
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
  const kept = merged(parts, name, new Set(each.map(([owner]) => owner)));
  // What another contract defines is imported, and never declared again here.
  for (const { local } of imports.filter((one) => !one.local.includes("."))) {
    kept.delete(local);
  }
  const stated = new Map<string, unknown>(mine.map(([key, value]) => [named(key), value]));
  if (!own) {
    stated.set(rooted(raw, schema), raw);
  }
  const types = [...kept].flatMap(([type, text]) => [text].concat(knownOf(type, stated.get(type))));
  return `${[banner(schema), ...headed(taken), ...types].join("\n\n")}\n`;
}

/** Returns whether the committed text, or none where the file does not exist, is not what its contract says now. */
export function stale(committed: string | undefined, text: string): boolean {
  return committed !== text;
}

/** Writes a file where it is stale, or with `check` only finds that it is. Returns the line that says so, or none. */
async function renew(check: boolean, path: string, text: string, place: Place): Promise<string[]> {
  const at = new URL(path, place.root);
  const committed = existsSync(at) ? await readFile(at, "utf8") : undefined;
  if (!stale(committed, text)) {
    return [];
  }
  if (check) {
    process.exitCode = 1;
    return [`stale ${path}: run \`${COMMAND}\`, and commit what it writes`];
  }
  await mkdir(new URL("./", at), { recursive: true });
  await writeFile(at, text);
  return [`wrote ${path}`];
}

/** Removes a module that no contract writes, or with `check` only finds it. Returns the line that says so. */
async function removed(check: boolean, path: string, place: Place): Promise<string> {
  if (check) {
    process.exitCode = 1;
    return `stale ${path}: run \`${COMMAND}\`, which removes it, and commit what it changes`;
  }
  await rm(new URL(path, place.root));
  return `removed ${path}`;
}

/** Returns each module of the calls, by its path, as its generated file holds it. */
export async function called(place: Place = HERE): Promise<[string, string][]> {
  const head = banner(`${place.schemas}${DOCUMENT}`);
  return [...(await calls(place))].map(([path, text]) => [path, `${head}\n\n${text}`]);
}

/** Writes each module that is stale and removes each that no contract writes, or with `check` only finds them. Returns the lines that say so. */
export async function generate(check: boolean, place: Place = HERE): Promise<string[]> {
  const types = (await files(place)).map(async ({ path, schema }): Promise<[string, string]> => [
    path,
    await written(schema, place),
  ]);
  const modules = [...(await Promise.all(types)), ...(await called(place))];
  const said = await Promise.all(modules.map(([path, text]) => renew(check, path, text, place)));
  const left = await Promise.all((await orphans(place)).map((path) => removed(check, path, place)));
  return [...said.flat(), ...left];
}

if (import.meta.main) {
  const words = process.argv.slice(2);
  const check = words.length === 1 && words[0] === "--check";
  if (!check && words.length > 0) {
    throw new Error("give nothing, which writes the files, or `--check`");
  }
  for (const line of await generate(check)) {
    // oxlint-disable-next-line eslint/no-console -- this is a program, and the line is what it says
    console.log(line);
  }
}
