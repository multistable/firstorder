// SPDX-License-Identifier: Apache-2.0
// The generator over contracts placed in a folder of their own: what it writes for a reference
// into another contract, and what it refuses.
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

import { expect, onTestFinished, test } from "vitest";

import { generate, type Place, written } from "../generate.ts";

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

/** The header of each module that the generator writes for a contract of a place. */
function header(file: string): string {
  return `// SPDX-License-Identifier: Apache-2.0
// Written from \`contracts/${file}\`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate
`;
}

/** A contract whose root and note others refine, import, and name again. */
const SIGHTING = {
  title: "Seen",
  type: "object",
  properties: { p: { type: "number" } },
  $defs: { Note: { type: "number" } },
};

/** A contract that refines the sighting's root under the root's own name, and defines a note of its own beside the sighting's. */
const VERDICT = {
  title: "Verdict",
  type: "object",
  properties: {
    seen: { $ref: "#/$defs/Seen" },
    n: { $ref: "#/$defs/Note" },
    m: { $ref: "b.json#/$defs/Note" },
  },
  $defs: {
    Seen: {
      allOf: [{ $ref: "b.json" }, { type: "object", properties: { more: { type: "string" } } }],
    },
    Note: { type: "string" },
  },
};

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

/**
 * An import whose name the module holds already goes by its module's namespace, so the module's own type keeps its name.
 *
 * Scenario: a contract refines the sighting's root under the root's own name, and defines a note beside the sighting's note, which it also reads; both are written.
 *
 * Expected behavior:
 * - the first imports the sighting's module as a namespace, and its own `Seen` and `Note` are declared, the one refining `b.Seen`, and its field `m` is `b.Note`;
 * - the sighting's module is written as it would be alone.
 */
test("an import of a name that the module holds goes by its module's namespace", async () => {
  const place = await placed({ "a.json": VERDICT, "b.json": SIGHTING });

  await generate(false, place);

  const verdict = `${header("a.json")}
import type * as b from "./b.ts";

export interface Verdict {
  seen?: Seen;
  n?: Note;
  m?: b.Note;
}

export type Seen = b.Seen & {
  more?: string;
};

export type Note = string;
`;
  const seen = `${header("b.json")}
export interface Seen {
  p?: number;
}

export type Note = number;
`;
  expect([await module(place, "a.ts"), await module(place, "b.ts")]).toEqual([verdict, seen]);
});

/**
 * Two definitions that are the same reference alone are each a type of the module.
 *
 * Scenario: a contract's `A` and `B` are each the sighting's note alone, and its root reads both.
 *
 * Expected behavior:
 * - the note is imported once, under the first, which is passed on, and the second is declared as the first.
 */
test("two definitions that are the same reference are each a type", async () => {
  const twice = { $ref: "b.json#/$defs/Note" };
  const place = await placed({
    "a.json": {
      title: "W",
      type: "object",
      properties: { a: { $ref: "#/$defs/A" }, b: { $ref: "#/$defs/B" } },
      $defs: { A: twice, B: twice },
    },
    "b.json": SIGHTING,
  });

  const text = await written("contracts/a.json", place);

  expect(text).toBe(`${header("a.json")}
import type { Note as A } from "./b.ts";

export type { A };

export type B = A;

export interface W {
  a?: A;
  b?: B;
}
`);
});

/**
 * The definitions that are one reference alone are declared in the order of their names' code units, which no machine's locale changes.
 *
 * Scenario: a contract's `Note`, `ab`, `a-b` and `aC` are each the sighting's note alone, which makes the names `Note`, `Ab`, `AB` and `AC`; a locale that folds case orders the last three `Ab`, `AB`, `AC`.
 *
 * Expected behavior:
 * - the note is imported under `Note`, which is passed on, and the other three are declared as it, in the order `AB`, `AC`, `Ab`.
 */
test("the definitions that are one reference are ordered by code unit", async () => {
  const note = { $ref: "b.json#/$defs/Note" };
  const place = await placed({
    "a.json": { title: "W", $defs: { Note: note, ab: note, "a-b": note, aC: note } },
    "b.json": SIGHTING,
  });

  const text = await written("contracts/a.json", place);

  expect(text).toContain(`export type { Note };

export type AB = Note;
export type AC = Note;
export type Ab = Note;
`);
});

/** The two halves of the refusal of a title below a contract's root: why, by what the compiler names, and the fix, which says where a generated contract's title comes from. */
const DEFINITION = "the definition's type, in place of its key";
const PART = "the part's type, where it reads the part, and declares it nowhere";
const REMOVE =
  "a title stands at a contract's root alone, so remove it. In a contract that `cargo xtask gen` writes, a title comes from a doc comment that opens with `#`, from a `title` given to schemars, or from `crates/wire/src/generated.rs`";

/**
 * A title below a contract's root is refused, since the compiler names a definition's type by it, in place of its key, and another part's, which it declares nowhere; a title at the root, a field named `title` and a value that holds one are no such part.
 *
 * Scenario: one contract's field `s` is a part titled `Seen` beside its field `t`, the sighting's root, which is also `Seen`; one titles a definition; one titles a part deep within a definition; one gives a field a title beside its reference to a definition; one extends a part titled `Seen` beside a field that is the sighting's root, and one extends a list whose second part is titled; and one has a titled root, a field named `title`, and a default and a constant that hold a title.
 *
 * Expected behavior:
 * - each but the last is refused, by the contract and the place of the titled part, with what the compiler names by it, a definition's type or a part's, and the fix, which removes the title;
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
  });

  const refused = [
    ["a.json", "#/properties/s", PART],
    ["c.json", "#/$defs/D", DEFINITION],
    ["d.json", "#/$defs/D/properties/e/anyOf/0", PART],
    ["f.json", "#/properties/s", PART],
    ["g.json", "#/extends", PART],
    ["h.json", "#/extends/1", PART],
  ].map(([file = "", at = "", what = ""]) =>
    expect(written(`contracts/${file}`, place)).rejects.toThrow(
      `\`contracts/${file}\` gives \`${at}\` a title, by which the compiler names ${what}: ${REMOVE}`,
    ),
  );

  await Promise.all(refused);
  await expect(written("contracts/e.json", place)).resolves.toContain("export interface V {");
});

/**
 * A reference into another contract of any other form than the two is refused.
 *
 * Scenario: a contract refers to the sighting by a path that climbs, by a path within a folder, by a fragment of another keyword, by an empty fragment, and by a pointer below a definition.
 *
 * Expected behavior:
 * - each is refused, by the contract and the reference, with the two forms.
 */
test("a reference of another form is refused with the two forms", async () => {
  const forms = [
    "../b.json",
    "x/b.json",
    "b.json#/definitions/Note",
    "b.json#",
    "b.json#/$defs/Note/type",
  ];
  const schemas = Object.fromEntries(
    forms.map((form, at) => [`r${at}.json`, { properties: { r: { $ref: form } } }]),
  );
  const place = await placed({ ...schemas, "b.json": SIGHTING });

  const refused = forms.map((form, at) =>
    expect(written(`contracts/r${at}.json`, place)).rejects.toThrow(
      `\`contracts/r${at}.json\` refers to \`${form}\`: a reference into another contract is \`<file>.json\` or \`<file>.json#/$defs/<Name>\``,
    ),
  );

  await Promise.all(refused);
});

/**
 * A reference to a definition by a name that every object answers to is refused as one that the contract does not define.
 *
 * Scenario: a contract refers to the sighting's `constructor`, `toString`, `hasOwnProperty`, `valueOf` and `__proto__`, which it does not define.
 *
 * Expected behavior:
 * - each is refused, by the contract and the reference, as a definition that the sighting does not hold.
 */
test("a definition by a name that every object has is not found", async () => {
  const keys = ["constructor", "toString", "hasOwnProperty", "valueOf", "__proto__"];
  const schemas = Object.fromEntries(
    keys.map((key) => [`${key}-of.json`, { properties: { r: { $ref: `b.json#/$defs/${key}` } } }]),
  );
  const place = await placed({ ...schemas, "b.json": SIGHTING });

  const refused = keys.map((key) =>
    expect(written(`contracts/${key}-of.json`, place)).rejects.toThrow(
      `\`contracts/${key}-of.json\` refers to \`b.json#/$defs/${key}\`: \`contracts/b.json\` defines no \`${key}\``,
    ),
  );

  await Promise.all(refused);
});

/**
 * A contract is imported from only where its name makes a namespace of its own.
 *
 * Scenario: contracts refer to `2fa.json`, `delete.json` and `default.json`, whose names make no namespace; another refers to both `card-x.json` and `card_x.json`, whose names make one.
 *
 * Expected behavior:
 * - each of the first three is refused, by the contract, the reference and the namespace, which TypeScript takes for no name;
 * - the last is refused, by both references and both contracts.
 */
test("a contract whose name makes no namespace of its own is refused", async () => {
  const bad = ["2fa", "delete", "default"];
  const kept = bad.map((name): [string, unknown] => [`${name}.json`, SIGHTING]);
  const reads = bad.map((name): [string, unknown] => [
    `of-${name}.json`,
    { properties: { r: { $ref: `${name}.json` } } },
  ]);
  const place = await placed({
    ...Object.fromEntries([...kept, ...reads]),
    "card-x.json": SIGHTING,
    "card_x.json": SIGHTING,
    "cards.json": {
      properties: {
        x: { $ref: "card-x.json#/$defs/Note" },
        y: { $ref: "card_x.json#/$defs/Note" },
      },
    },
  });

  const refused = bad.map((name) =>
    expect(written(`contracts/of-${name}.json`, place)).rejects.toThrow(
      `\`contracts/of-${name}.json\` refers to \`${name}.json\`: the name of \`contracts/${name}.json\` gives its module the namespace \`${name}\`, which TypeScript takes for no name: rename the contract`,
    ),
  );

  await Promise.all(refused);
  await expect(written("contracts/cards.json", place)).rejects.toThrow(
    "`contracts/cards.json` refers to `card-x.json#/$defs/Note` and `card_x.json#/$defs/Note`: `contracts/card-x.json` and `contracts/card_x.json` would both be imported as `cardX`: rename one of them",
  );
});
