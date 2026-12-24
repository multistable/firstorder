// SPDX-License-Identifier: Apache-2.0
// The generator over contracts placed in a folder of their own: what it refuses of a title below a
// contract's root.
import { expect, test } from "vitest";

import { written } from "../generate.ts";
import { placed, SIGHTING } from "./placed.ts";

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
