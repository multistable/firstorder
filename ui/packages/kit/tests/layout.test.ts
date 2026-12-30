// SPDX-License-Identifier: Apache-2.0
// The kit's own layout, held to the parts that it lays out: no part waits on a sheet of whoever draws it.
import { readdirSync, readFileSync } from "node:fs";

import { expect, test } from "vitest";

/** The kit's sources. */
const SOURCES = new URL("../src/", import.meta.url);

/** The sheets that the kit is drawn with: the design system's, then the kit's own. */
const SHEETS = ["../../../design-system/page/firstorder.css", "../src/layout.css"].map((sheet) =>
  readFileSync(new URL(sheet, import.meta.url), "utf8"),
);

/** Returns each class that a part's source writes for itself, but what it works out as it is drawn. */
function classesIn(source: string): string[] {
  return [...source.matchAll(/className=(?:"([^"]*)"|\{`([^`]*)`\})/gu)].flatMap(
    ([, plain = "", worked = ""]) =>
      `${plain} ${worked.replaceAll(/\$\{[^}]*\}/gu, " ")}`.split(/\s+/u).filter(Boolean),
  );
}

/** Returns each of these classes that no sheet has a rule for. */
function undrawn(classes: readonly string[]): string[] {
  return classes.filter(
    (name) => !SHEETS.some((sheet) => new RegExp(String.raw`\.${name}(?![\w-])`, "u").test(sheet)),
  );
}

/**
 * Every class that a part of the kit writes is drawn by the design system's sheet or by the kit's own.
 *
 * Scenario: the classes that the kit's sources write are read, and with them one that no sheet has.
 *
 * Expected behavior:
 * - the parts write classes that the kit's own layout alone draws, such as `row` and `now`;
 * - of all that they write each has a rule, and the one that no sheet has is found.
 */
test("every class of a part is drawn by the design system's sheet or by the kit's", () => {
  const written = readdirSync(SOURCES, { recursive: true, encoding: "utf8" })
    .filter((file) => file.endsWith(".tsx"))
    .flatMap((file) => classesIn(readFileSync(new URL(file, SOURCES), "utf8")));

  expect(written).toEqual(expect.arrayContaining(["row", "col", "cell", "note", "now", "float"]));
  expect(undrawn([...written, "of-no-sheet"])).toEqual(["of-no-sheet"]);
});
