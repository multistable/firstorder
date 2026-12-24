// SPDX-License-Identifier: Apache-2.0
// The parts of a contract's schema that the compiler reads, and what `generate.ts` refuses of
// them before it compiles the contract: a title below its root, where the compiler reads the part.
import type { JSONSchema } from "json-schema-to-typescript";

/** Returns whether a value read from a schema is an object of it, and no list. */
export function isSchema(value: unknown): value is JSONSchema {
  return typeof value === "object" && value !== null && !Array.isArray(value);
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

/** Fails where a schema gives a part below its root a title that the compiler reads, naming the contract, the part's place, what the compiler names by it and the fix. */
export function untitled(schema: string, raw: JSONSchema): void {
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
}
