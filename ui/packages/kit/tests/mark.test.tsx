// SPDX-License-Identifier: Apache-2.0
// The marks of the kit, held to the signed boards by their markup.
import { expect, test } from "vitest";

import { Mark, SHAPES, TONES } from "../src/state/index.ts";
import { drawn, signed } from "./helpers/signed.ts";

/** The elements that a person presses. */
const PRESSES = new Set(["a", "button"]);

/** Every mark that the kit draws, as React writes it. */
const MARKS = new Set(
  SHAPES.flatMap((shape) =>
    TONES.flatMap((tone) =>
      (["regular", "small", "tiny"] as const).map((size) =>
        drawn(<Mark shape={shape} tone={tone} size={size} />),
      ),
    ),
  ),
);

/**
 * Each state's mark that a signed board draws is one of the kit's, letter for letter.
 *
 * Scenario: every mark of the signed boards is read, but those that stand in a link or in a button,
 * which are the marks of a press and not of a state.
 *
 * Expected behavior:
 * - the boards draw two marks of a state;
 * - the kit draws each of them with the same markup.
 */
test("the mark of a state is drawn as the signed boards draw it", () => {
  const marks = signed("k-mark").filter(({ within }) => !PRESSES.has(within));

  expect(marks).toHaveLength(2);
  expect(marks.filter(({ markup }) => !MARKS.has(markup))).toEqual([]);
});
