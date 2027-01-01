// SPDX-License-Identifier: Apache-2.0
// The marks of the kit, held to the signed boards by their markup.
import { expect, test } from "vitest";

import { Sent } from "../src/action/index.ts";
import { Mark, SHAPES, TONES } from "../src/state/index.ts";
import { drawn, signed } from "./helpers/signed.ts";

/** The elements that a person presses. */
const PRESSES = new Set(["a", "button"]);

/** Every mark of a state that the kit draws, and that of an act on its way, as React writes it. */
const MARKS = new Set(
  ([...SHAPES, "dots"] as const).flatMap((shape) =>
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
 * - the boards draw three marks of a state, one of them that of an act on its way;
 * - the kit draws each of them with the same markup.
 */
test("the mark of a state is drawn as the signed boards draw it", () => {
  const marks = signed("k-mark").filter(({ within }) => !PRESSES.has(within));

  expect(marks).toHaveLength(3);
  expect(marks.filter(({ markup }) => !MARKS.has(markup))).toEqual([]);
});

/**
 * The mark of an act on its way is drawn as the signed board draws it, letter for letter.
 *
 * Scenario: the sign-off that the board of an act's three steps draws on its way is drawn with the kit.
 *
 * Expected behavior:
 * - the boards draw one such mark but for the confirmed one, and the kit's is the same, so that a screen
 *   reader says it as it comes, by its role.
 */
test("an act on its way is drawn as the signed board draws it", () => {
  const sending = signed("k-sent", "additions")
    .map(({ markup }) => markup)
    .filter((markup) => !markup.includes("k-sent--confirmed"));

  expect(sending).toEqual([drawn(<Sent act="sign-off" />)]);
  expect(sending[0]).toContain('role="status"');
});
