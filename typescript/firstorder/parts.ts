// SPDX-License-Identifier: Apache-2.0
// The parts of a contract's schema that the compiler reads, and what `generate.ts` refuses of
// them before it compiles the contract: a reference within it to a part that is neither its root
// nor a definition, and a title below its root, where the compiler reads the part.
import type { JSONSchema } from "json-schema-to-typescript";

/** Returns whether a value read from a schema is an object of it, and no list. */
export function isSchema(value: unknown): value is JSONSchema {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** The two forms of a reference within a contract: to its root, and to one of its definitions, which are the parts that the generator declares. */
const WITHIN = /^#(?:\/\$defs\/[^/]+)?$/u;

/** Returns each reference within a schema, wherever it stands, that is of neither form, once. */
function astray(node: unknown, found: Set<string> = new Set()): Set<string> {
  const reference: unknown = isSchema(node) ? node.$ref : undefined;
  if (typeof reference === "string" && reference.startsWith("#") && !WITHIN.test(reference)) {
    found.add(reference);
  }
  if (Array.isArray(node) || isSchema(node)) {
    for (const value of Object.values(node)) {
      astray(value, found);
    }
  }
  return found;
}

/**
 * Fails where a schema refers within itself to a part that is neither its root nor a definition,
 * naming the contract and the reference. The compiler reads the part that such a reference reaches
 * where the reference stands, and names its type by its title, which the walk of titles does not
 * see where the part stands under a keyword that it does not read.
 */
export function contained(schema: string, raw: JSONSchema): void {
  const [reference] = astray(raw);
  if (reference !== undefined) {
    throw new Error(
      `\`${schema}\` refers to \`${reference}\`: a reference within a contract is \`#\` or \`#/$defs/<Name>\`, its root or one of its definitions, which are the parts that the generator declares. The compiler writes the part that any other reaches where the reference stands, and names it by its title, if it has one, though the generator declares no such type: make the part a definition, and refer to it there`,
    );
  }
}

/**
 * The keywords whose value the compiler reads as parts of a schema, below its root, and may name a
 * type for: a schema, a list of schemas, or schemas by name. It reads no other, as `not` or `if`,
 * but where a reference reaches it, which `contained` refuses.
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

/** Fails where a schema gives a part below its root a title that the compiler reads, naming the contract, the part's place, what the compiler names by it and the fix. */
export function untitled(schema: string, raw: JSONSchema): void {
  const [title] = titled(raw);
  if (title !== undefined) {
    // An entry of the root's `$defs`, which the generator declares, is declared by its title; any
    // other part, as an entry of `definitions`, nowhere.
    const what = /^#\/\$defs\/[^/]+$/u.test(title)
      ? "the definition's type, in place of its key"
      : "the part's type, where it reads the part, and declares it nowhere";
    throw new Error(
      `\`${schema}\` gives \`${title}\` a title, by which the compiler names ${what}: a title stands at a contract's root alone, so remove it. In a contract that \`cargo xtask gen\` writes, a title comes from a doc comment that opens with \`#\`, from a \`title\` given to schemars, or from \`crates/wire/src/generated.rs\``,
    );
  }
}
