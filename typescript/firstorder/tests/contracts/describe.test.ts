// SPDX-License-Identifier: Apache-2.0
// The type of what `describe` answers. `tsc` judges it: a line below that should be an error and
// is none fails there.
import { expect, test } from "vitest";

import type { Description } from "../../src/contracts/describe.ts";

/**
 * The type holds a description as the program gives one, and no other.
 *
 * Scenario: a description with some of the rows, contexts and layers that a program may list is written as the type, so that it keeps no copy of the program's own lists; then one fault at a time is planted: no version, no rows, and a field that the schema does not name.
 *
 * Expected behavior:
 * - the description is of the type;
 * - each planted one is an error to the compiler.
 */
test("the type holds a description as the program gives one, and no other", () => {
  const described: Description = {
    name: "firstorder",
    version: "0.1.0-alpha.1",
    rows: ["hosts", "contexts", "utils"],
    contexts: ["board", "access"],
    layers: ["api", "domain"],
  };

  // @ts-expect-error: the schema requires `version`.
  const unversioned: Description = { name: "firstorder", rows: [], contexts: [] };
  // @ts-expect-error: the schema requires `rows`.
  const rowless: Description = { name: "firstorder", version: "0.1.0", contexts: [] };
  // @ts-expect-error: the schema names no `licence`.
  const licensed: Description = { ...described, licence: "Apache-2.0" };

  expect(["version" in unversioned, "rows" in rowless, "licence" in licensed]).toEqual([
    false,
    false,
    true,
  ]);
});
