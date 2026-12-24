// SPDX-License-Identifier: Apache-2.0
// Writes the package's types from the schemas of `contracts/`, a module for each, with a type
// for the root and for each definition of the schema. It follows kinegraph's at d1a5293.
//
// Run from the repository's root:
//
// - `pnpm --dir typescript/firstorder run generate` writes each file that is stale, and prints `wrote <path>`, and
//   removes each module that no schema writes, and prints `removed <path>`;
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
// part's, which it then declares nowhere, so such a contract fails, and says to remove it.
import { existsSync } from "node:fs";
import { readdir, readFile, rm, writeFile } from "node:fs/promises";

import { compile, type JSONSchema } from "json-schema-to-typescript";

const COMMAND = "pnpm --dir typescript/firstorder run generate";

/** Where the generator reads and writes: a root, from which every path is named, the folder of the schemas, and the folder of the modules written from them. */
export interface Place {
  root: URL;
  schemas: string;
  modules: string;
}

/** The repository's own place. */
const HERE: Place = {
  root: new URL("../../", import.meta.url),
  schemas: "contracts/",
  modules: "typescript/firstorder/src/contracts/",
};

/** Returns each generated file, and the schema that it is written from: one for each schema. */
export async function files(place: Place = HERE): Promise<{ path: string; schema: string }[]> {
  const names = await readdir(new URL(place.schemas, place.root));
  const schemas = names.filter((name) => name.endsWith(".json")).toSorted();
  return schemas.map((name) => ({
    path: `${place.modules}${name.replace(/\.json$/u, ".ts")}`,
    schema: `${place.schemas}${name}`,
  }));
}

/** Returns each module of the folder of generated files that no schema writes now, such as one whose schema moved. */
export async function orphans(place: Place = HERE): Promise<string[]> {
  const owed = new Set((await files(place)).map(({ path }) => path));
  const names = await readdir(new URL(place.modules, place.root));
  const modules = names
    .filter((name) => name.endsWith(".ts"))
    .map((name) => `${place.modules}${name}`);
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

/**
 * A type that a module imports from the module of another contract: the reference that names it,
 * that module, the type's name there, and the name that it goes by here. That is its own name, or,
 * where a type of this module goes by it already, its name in the module's namespace, as
 * `refusal.Refusal`.
 */
interface Imported {
  reference: string;
  contract: string;
  module: string;
  space: string;
  name: string;
  local: string;
}

/** The two forms of a reference into another contract, which stands in the same folder. */
const ELSEWHERE = /^(?<file>[\w.-]+\.json)(?:#\/\$defs\/(?<key>[^/]+))?$/u;

/** A name that TypeScript takes for a namespace, as far as its letters go. */
const IDENTIFIER = /^[A-Za-z_$][\w$]*$/u;

/** The words that TypeScript reserves, which no namespace may be named. */
const RESERVED = new Set(
  [
    "await break case catch class const continue debugger default delete do else enum export",
    "extends false finally for function if implements import in instanceof interface let new null",
    "package private protected public return static super switch this throw true try typeof var",
    "void while with yield",
  ]
    .join(" ")
    .split(" "),
);

/** Returns whether a schema is a reference into another contract, and nothing beside it. */
function isElsewhere(node: unknown): node is { $ref: string } {
  return (
    isSchema(node) &&
    Object.keys(node).length === 1 &&
    typeof node.$ref === "string" &&
    !node.$ref.startsWith("#")
  );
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

/**
 * The keywords whose value the compiler reads as parts of a schema, below its root, and may name a
 * type for: a schema, a list of schemas, or schemas by name. It reads no other, as `not` or `if`.
 */
const ONE = new Set("additionalItems additionalProperties extends items".split(" "));
const LIST = new Set("allOf anyOf extends items oneOf".split(" "));
const NAMED = new Set("$defs definitions patternProperties properties".split(" "));

/** Returns each part that a keyword's value holds, by its place, a pointer below `at`. */
function held(key: string, value: unknown, at: string): [string, unknown][] {
  if (NAMED.has(key) && isSchema(value)) {
    // A name is escaped as a JSON pointer's is: `~` as `~0`, and then `/` as `~1`.
    return Object.entries(value).map(([name, part]) => [
      `${at}/${name.replaceAll("~", "~0").replaceAll("/", "~1")}`,
      part,
    ]);
  }
  if (LIST.has(key) && Array.isArray(value)) {
    return value.map((part: unknown, index): [string, unknown] => [`${at}/${index}`, part]);
  }
  return ONE.has(key) ? [[at, value]] : [];
}

/** Returns the place of each part of a schema, below its root, that the compiler reads and that has a title, which it would name a type by. */
function titled(node: JSONSchema, at = "#"): string[] {
  const found: string[] = [];
  for (const [key, value] of Object.entries(node)) {
    for (const [place, part] of held(key, value, `${at}/${key}`)) {
      if (isSchema(part)) {
        found.push(...(typeof part.title === "string" ? [place] : []), ...titled(part, place));
      }
    }
  }
  return found;
}

/** Returns the schema with each reference into another contract written as the name of the type that it imports. */
function imported(node: unknown, names: Map<string, string>): unknown {
  if (isElsewhere(node)) {
    return { tsType: names.get(node.$ref) };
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

/** Returns the name of the type that the generator writes for a schema's root: that of its title, or of its file. */
function rooted(read: JSONSchema, schema: string): string {
  const title = typeof read.title === "string" ? read.title : undefined;
  return named(title ?? schema.replaceAll(/^.*\/|\.json$/gu, ""));
}

/**
 * Returns the type that a reference of `schema` into another contract names, as that contract's
 * module names it; or fails, with the contract and the reference. A definition that is such a
 * reference alone is followed on, so that two that name one another, and so name no type, fail.
 */
async function resolved(
  place: Place,
  schema: string,
  reference: string,
  seen: string[] = [],
): Promise<Imported> {
  const fails = (why: string): Error =>
    new Error(`\`${schema}\` refers to \`${reference}\`: ${why}`);
  const form = ELSEWHERE.exec(reference)?.groups;
  const file = form?.["file"];
  if (file === undefined) {
    throw fails(
      "a reference into another contract is `<file>.json` or `<file>.json#/$defs/<Name>`",
    );
  }
  const target = `${place.schemas}${file}`;
  const at = new URL(target, place.root);
  if (!existsSync(at)) {
    throw fails(`\`${target}\` does not exist`);
  }
  const read: unknown = JSON.parse(await readFile(at, "utf8"));
  const key = form?.["key"];
  const all: unknown = isSchema(read) ? read["$defs"] : undefined;
  // A definition is one of the contract's own keys, and never a name that every object answers to, as `constructor`.
  const defined = isSchema(all) && key !== undefined && Object.hasOwn(all, key);
  const definition: unknown = key === undefined ? read : defined ? all[key] : undefined;
  if (!isSchema(read) || definition === undefined) {
    throw fails(`\`${target}\` defines no \`${key ?? "root"}\``);
  }
  const whole = key === undefined ? target : `${target}#/$defs/${key}`;
  if (seen.includes(whole)) {
    throw fails(`it leads back to itself, through ${seen.join(" and ")}, and so names no type`);
  }
  if (isElsewhere(definition)) {
    await resolved(place, target, definition.$ref, [...seen, whole]);
  }
  const name = key === undefined ? rooted(read, target) : named(key);
  const base = file.replace(/\.json$/u, "");
  const space = named(base).replace(/^./u, (first) => first.toLowerCase());
  if (!IDENTIFIER.test(space) || RESERVED.has(space)) {
    throw fails(
      `the name of \`${target}\` gives its module the namespace \`${space}\`, which TypeScript takes for no name: rename the contract`,
    );
  }
  return { reference, contract: target, module: `./${base}.ts`, space, name, local: name };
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

/** Returns the types that a schema states, as its generated file holds them: what it imports from other contracts, its root's type, and a type for each of its definitions, each once. */
export async function written(schema: string, place: Place = HERE): Promise<string> {
  const raw: unknown = referenced(JSON.parse(await readFile(new URL(schema, place.root), "utf8")));
  if (!isSchema(raw)) {
    throw new TypeError(`\`${schema}\` is no schema`);
  }
  const [title] = titled(raw);
  if (title !== undefined) {
    // A definition of the root is declared by its title; any other part, nowhere.
    const what = /^#\/(?:\$defs|definitions)\/[^/]+$/u.test(title)
      ? "the definition's type, in place of its key"
      : "the part's type, where it reads the part, and declares it nowhere";
    throw new Error(
      `\`${schema}\` gives \`${title}\` a title, by which the compiler names ${what}: a title stands at a contract's root alone, so remove it. In a contract that \`cargo xtask gen\` writes, a title comes from a doc comment that opens with \`#\`, from a \`title\` given to schemars, or from \`crates/wire/src/generated.rs\``,
    );
  }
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
  const banner = `// SPDX-License-Identifier: Apache-2.0
// Written from \`${schema}\`, and never by hand, by:
//     ${COMMAND}`;
  return `${[banner, ...headed(taken), ...kept.values()].join("\n\n")}\n`;
}

/** Returns whether the committed text, or none where the file does not exist, is not what its schema says now. */
export function stale(committed: string | undefined, text: string): boolean {
  return committed !== text;
}

/** Writes a file where it is stale, or with `check` only finds that it is. Returns the line that says so, or none. */
async function renew(
  check: boolean,
  path: string,
  schema: string,
  place: Place,
): Promise<string[]> {
  const at = new URL(path, place.root);
  const committed = existsSync(at) ? await readFile(at, "utf8") : undefined;
  const text = await written(schema, place);
  if (!stale(committed, text)) {
    return [];
  }
  if (check) {
    process.exitCode = 1;
    return [`stale ${path}: run \`${COMMAND}\`, and commit what it writes`];
  }
  await writeFile(at, text);
  return [`wrote ${path}`];
}

/** Removes a module that no schema writes, or with `check` only finds it. Returns the line that says so. */
async function removed(check: boolean, path: string, place: Place): Promise<string> {
  if (check) {
    process.exitCode = 1;
    return `stale ${path}: run \`${COMMAND}\`, which removes it, and commit what it changes`;
  }
  await rm(new URL(path, place.root));
  return `removed ${path}`;
}

/** Writes each module that is stale and removes each that no schema writes, or with `check` only finds them. Returns the lines that say so. */
export async function generate(check: boolean, place: Place = HERE): Promise<string[]> {
  const listed = await files(place);
  const said = await Promise.all(
    listed.map(({ path, schema }) => renew(check, path, schema, place)),
  );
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
