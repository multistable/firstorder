// SPDX-License-Identifier: Apache-2.0
// The generator over contracts placed in a folder of their own: what it refuses of a title below a
// contract's root, and of a reference within it that could reach a titled part, and where a title
// names nothing.
import { expect, test } from "vitest";

import { written } from "../generate.ts";
import { header, placed, SIGHTING } from "./placed.ts";

/** The two halves of the refusal of a title below a contract's root: why, by what the compiler names, and the fix, which says where a generated contract's title comes from. */
const DEFINITION = "the definition's type, in place of its key";
const PART = "the part's type, where it reads the part, and declares it nowhere";
const REMOVE =
  "a title stands at a contract's root alone, so remove it. In a contract that `cargo xtask gen` writes, a title comes from a doc comment that opens with `#`, from a `title` given to schemars, or from `crates/wire/src/generated.rs`";

/**
 * A title below a contract's root is refused, since the compiler names a definition's type by it, in place of its key, and another part's, which it declares nowhere; a title at the root, a field named `title` and a value that holds one are no such part.
 *
 * Scenario: one contract's field `s` is a part titled `Seen` beside its field `t`, the sighting's root, which is also `Seen`; one titles a definition; one titles a part deep within a definition; one gives a field a title beside its reference to a definition; one extends a part titled `Seen` beside a field that is the sighting's root, and one extends a list whose second part is titled; one titles a field whose key holds `/`, and one a definition whose key holds `~`; one titles an entry of `definitions`, which the generator does not declare, as it does an entry of `$defs`; and one has a titled root, a field named `title`, and a default and a constant that hold a title.
 *
 * Expected behavior:
 * - each but the last is refused, by the contract and the place of the titled part, a pointer whose keys are escaped as a JSON pointer's are (`~` as `~0`, `/` as `~1`), with what the compiler names by it, a definition's type for an entry of `$defs` or a part's for any other, and the fix, which removes the title;
 * - the last is written.
 */
test("a title below a contract's root is refused", async () => {
  const part = { title: "Seen", type: "object", properties: { q: { type: "string" } } };
  const deep = { type: "object", properties: { e: { anyOf: [part, { type: "null" }] } } };
  const beside = { $ref: "#/$defs/N", title: "Seen" };
  const place = await placed({
    "a.json": { title: "U", type: "object", properties: { s: part, t: { $ref: "b.json" } } },
    "b.json": SIGHTING,
    "c.json": { properties: { d: { $ref: "#/$defs/D" } }, $defs: { D: part } },
    "d.json": { $defs: { D: deep } },
    "e.json": {
      title: "V",
      type: "object",
      properties: { title: { type: "string" }, o: { type: "object", default: { title: "o" } } },
      $defs: { K: { const: { title: "k" } } },
    },
    "f.json": { properties: { s: beside }, $defs: { N: { type: "string" } } },
    "g.json": { title: "U", type: "object", properties: { t: { $ref: "b.json" } }, extends: part },
    "h.json": {
      title: "U",
      type: "object",
      extends: [{ $ref: "#/$defs/E" }, part],
      $defs: { E: { type: "object" } },
    },
    "i.json": { properties: { "a/b": part } },
    "j.json": { $defs: { "a~b": part } },
    "k.json": {
      title: "U",
      type: "object",
      properties: { d: { $ref: "#/definitions/D" } },
      definitions: { D: part },
    },
  });

  const refused = [
    ["a.json", "#/properties/s", PART],
    ["c.json", "#/$defs/D", DEFINITION],
    ["d.json", "#/$defs/D/properties/e/anyOf/0", PART],
    ["f.json", "#/properties/s", PART],
    ["g.json", "#/extends", PART],
    ["h.json", "#/extends/1", PART],
    ["i.json", "#/properties/a~1b", PART],
    ["j.json", "#/$defs/a~0b", DEFINITION],
    ["k.json", "#/definitions/D", PART],
  ].map(([file = "", at = "", what = ""]) =>
    expect(written(`contracts/${file}`, place)).rejects.toThrow(
      `\`contracts/${file}\` gives \`${at}\` a title, by which the compiler names ${what}: ${REMOVE}`,
    ),
  );

  await Promise.all(refused);
  await expect(written("contracts/e.json", place)).resolves.toContain("export interface V {");
});

/** The refusal of a reference within a contract to a part that is neither its root nor a definition: its two forms, why, and the fix. */
const WITHIN =
  "a reference within a contract is `#` or `#/$defs/<Name>`, its root or one of its definitions, which are the parts that the generator declares. The compiler writes the part that any other reaches where the reference stands, and names it by its title, if it has one, though the generator declares no such type: make the part a definition, and refer to it there";

/**
 * A reference within a contract to a part that is neither its root nor one of its definitions is refused, since the compiler reads that part where the reference stands, and names it by its title, which the generator declares nowhere; a reference to the root or to a definition is written.
 *
 * Scenario: beside a field `t` that is the sighting's root, `Seen`, a contract's field `s` refers to a part titled `Seen` under `not`, one's under `dependentSchemas`, one's under a field's `not`, one's under a key that is no keyword, and one's under a definition's `not`; one's field `s` refers to the `not` beside a description, as a field with a doc comment is written, and one's field is `anyOf` that reference and `null`; one's field refers to a part titled `When` under `if`; one's refers to a `not` titled `D` beside its own definition `D`; one's field refers to its root, and one's to an untitled definition.
 *
 * Expected behavior:
 * - each but the last two is refused, by the contract and its reference, with the two forms of a reference within a contract, why, and the fix;
 * - the last two are written, the one's field as its root's type, and the other's as its definition's.
 */
test("a reference within a contract to neither its root nor a definition is refused", async () => {
  const part = { type: "object", properties: { q: { type: "string" } } };
  const seen = { title: "Seen", ...part };
  const t = { $ref: "b.json" };
  const u = { title: "U", type: "object" };
  const place = await placed({
    "b.json": SIGHTING,
    "not.json": { ...u, properties: { s: { $ref: "#/not" }, t }, not: seen },
    "dependent.json": {
      ...u,
      properties: { s: { $ref: "#/dependentSchemas/x" }, t },
      dependentSchemas: { x: seen },
    },
    "deep.json": {
      ...u,
      properties: { r: { type: "string", not: seen }, s: { $ref: "#/properties/r/not" }, t },
    },
    "other.json": { ...u, properties: { s: { $ref: "#/x-parts/P" }, t }, "x-parts": { P: seen } },
    "defined-not.json": {
      ...u,
      properties: { s: { $ref: "#/$defs/D/not" }, t },
      $defs: { D: { not: seen } },
    },
    "described.json": {
      ...u,
      properties: { s: { $ref: "#/not", description: "seen" }, t },
      not: seen,
    },
    "any.json": {
      ...u,
      properties: { s: { anyOf: [{ $ref: "#/not" }, { type: "null" }] }, t },
      not: seen,
    },
    "if.json": { ...u, properties: { s: { $ref: "#/if" } }, if: { title: "When", ...part } },
    "own.json": {
      ...u,
      properties: { s: { $ref: "#/not" } },
      not: { title: "D", type: "string" },
      $defs: { D: { type: "number" } },
    },
    "rooted.json": { ...u, properties: { next: { $ref: "#" } } },
    "defined.json": { ...u, properties: { d: { $ref: "#/$defs/D" } }, $defs: { D: part } },
  });

  const texts = await Promise.all(
    ["rooted.json", "defined.json"].map((file) => written(`contracts/${file}`, place)),
  );
  const refused = [
    ["not.json", "#/not"],
    ["dependent.json", "#/dependentSchemas/x"],
    ["deep.json", "#/properties/r/not"],
    ["other.json", "#/x-parts/P"],
    ["defined-not.json", "#/$defs/D/not"],
    ["described.json", "#/not"],
    ["any.json", "#/not"],
    ["if.json", "#/if"],
    ["own.json", "#/not"],
  ].map(([file = "", reference = ""]) =>
    expect(written(`contracts/${file}`, place)).rejects.toThrow(
      `\`contracts/${file}\` refers to \`${reference}\`: ${WITHIN}`,
    ),
  );

  await Promise.all(refused);
  expect(texts).toEqual([
    `${header("rooted.json")}\nexport interface U {\n  next?: U;\n}\n`,
    `${header("defined.json")}\nexport interface U {\n  d?: D;\n}\n\nexport interface D {\n  q?: string;\n}\n`,
  ]);
});

/**
 * A title under a keyword whose part the compiler reads no type from, such as `not` or `if`, names nothing, and is written.
 *
 * Scenario: a contract's field `s` is a string that is `not` a part titled `Never`; and for each keyword of a part that the compiler does not read, a contract beside its field `s` holds a part titled `Never` there: one, a list, or parts by name.
 *
 * Expected behavior:
 * - each is written as its root's interface with its field alone, and names nothing by the title.
 */
test("a title where the compiler reads no part is written", async () => {
  const part = { title: "Never", type: "object", properties: { q: { type: "string" } } };
  const one = "contains else if not propertyNames then unevaluatedItems unevaluatedProperties";
  const keywords: [string, unknown][] = [
    ...one.split(" ").map((key): [string, unknown] => [key, part]),
    ["prefixItems", [part]],
    ["dependentSchemas", { s: part }],
  ];
  const s = { type: "string" };
  const schemas: [string, Record<string, unknown>][] = [
    ["noted", { properties: { s: { ...s, not: part } } }],
    ...keywords.map(([key, value]): [string, Record<string, unknown>] => [
      key,
      { properties: { s }, [key]: value },
    ]),
  ];
  const place = await placed(
    Object.fromEntries(
      schemas.map(([name, schema]) => [`${name}.json`, { title: "N", type: "object", ...schema }]),
    ),
  );

  const texts = await Promise.all(
    schemas.map(([name]) => written(`contracts/${name}.json`, place)),
  );

  const root = "export interface N {\n  s?: string;\n}\n";
  expect(texts).toEqual(schemas.map(([name]) => `${header(`${name}.json`)}\n${root}`));
});
