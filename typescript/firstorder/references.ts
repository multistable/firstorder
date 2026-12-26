// SPDX-License-Identifier: Apache-2.0
// What a reference into another contract names, as that contract's module declares it, by which
// the generator imports a type. It follows kinegraph's at d1a5293.
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";

import type { JSONSchema } from "json-schema-to-typescript";

import { isSchema } from "./parts.ts";

/** Where the generator reads and writes: a root, from which every path is named, the folder of the contracts, the folder of the modules of their types, and the folder of the modules of the calls. */
export interface Place {
  root: URL;
  schemas: string;
  modules: string;
  calls: string;
}

/** Returns the name of a definition's type: `card.created` is `CardCreated`. */
export function named(key: string): string {
  return key.replaceAll(/(?:^|[^A-Za-z0-9]+)([A-Za-z0-9])/gu, (_whole, first: string) =>
    first.toUpperCase(),
  );
}

/** Returns the name of a function, a field or a namespace: `hand-back` is `handBack`. */
export function lowered(key: string): string {
  return named(key).replace(/^./u, (first) => first.toLowerCase());
}

/**
 * A type that a module imports from the module of another contract: the reference that names it,
 * that module, the type's name there, and the name that it goes by here. That is its own name, or,
 * where a type of this module goes by it already, its name in the module's namespace, as
 * `refusal.Refusal`.
 */
export interface Imported {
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
export function isElsewhere(node: unknown): node is { $ref: string } {
  return (
    isSchema(node) &&
    Object.keys(node).length === 1 &&
    typeof node.$ref === "string" &&
    !node.$ref.startsWith("#")
  );
}

/** Returns the name of the type that the generator writes for a schema's root: that of its title, or of its file. */
export function rooted(read: JSONSchema, schema: string): string {
  const title = typeof read.title === "string" ? read.title : undefined;
  return named(title ?? schema.replaceAll(/^.*\/|\.json$/gu, ""));
}

/**
 * Returns the type that a reference of `schema` into another contract names, as that contract's
 * module names it; or fails, with the contract and the reference. A definition that is such a
 * reference alone is followed on, so that two that name one another, and so name no type, fail.
 */
export async function resolved(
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
  const space = lowered(base);
  if (!IDENTIFIER.test(space) || RESERVED.has(space)) {
    throw fails(
      `the name of \`${target}\` gives its module the namespace \`${space}\`, which TypeScript takes for no name: rename the contract`,
    );
  }
  return { reference, contract: target, module: `./${base}.ts`, space, name, local: name };
}
