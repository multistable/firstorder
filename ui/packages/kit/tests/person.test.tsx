// SPDX-License-Identifier: Apache-2.0
// The area `person` of the kit, held to the signed boards by its markup.
import { expect, test } from "vitest";

import { Who } from "../src/person/index.ts";
import { boards, parts } from "./helpers/page.ts";

/**
 * Every person of the signed boards is the kit's, and so is the room that is left where there is none.
 *
 * Scenario: the five people whose initials the boards draw are drawn, and nobody, as beside the words
 * of an agent.
 *
 * Expected behavior:
 * - the kit's six and the boards' are the same, and neither has one that the other lacks.
 */
test("every person is drawn as the signed boards draw them", () => {
  const drawn = parts([
    <Who key="nobody" />,
    ...["TR", "PL", "JH", "MO", "DQ"].map((initials) => <Who key={initials} initials={initials} />),
  ]);

  expect(drawn).toEqual(boards("k-who"));
});
