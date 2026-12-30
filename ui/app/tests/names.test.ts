// SPDX-License-Identifier: Apache-2.0
// What the app reads of its neighbours: the kit, the design system's sheet and the TypeScript client,
// each by a name of its own manifest, which is all that a package manager lets it reach.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

import { read } from "firstorder/api/cards";
import { Mark } from "firstorder-kit/state";
import { expect, test } from "vitest";

/**
 * The app reads the kit, the sheet and the TypeScript client by their names.
 *
 * Scenario: the kit's mark and a call of the client are imported by name, and the sheet is looked up
 * by its name.
 *
 * Expected behavior:
 * - both imports give a function;
 * - the sheet's name leads to the stylesheet that draws the kit's button.
 */
test("the app reads the kit, the sheet and the TypeScript client by name", () => {
  const sheet = createRequire(import.meta.url).resolve("firstorder-design-system/page.css");

  expect([typeof Mark, typeof read]).toEqual(["function", "function"]);
  expect(readFileSync(sheet, "utf8")).toContain(".k-button");
});
