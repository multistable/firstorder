// SPDX-License-Identifier: Apache-2.0
// The area `ask` of the kit, held to the signed boards by its markup.
import { expect, test } from "vitest";

import { Button } from "../src/action/index.ts";
import { Ask, Asks } from "../src/ask/index.ts";
import { boards, parts, press } from "./helpers/page.ts";

/** What waits for a person on the boards: what it wants, how long it has waited, its words, and each answer with its look. */
const ASKS = [
  [
    "Your answer",
    "15\u00A0min",
    "Count the refunds by the day they settled, or by the day they were made?",
    [
      ["person", "By the day they settled"],
      ["quiet", "By the day they were made"],
    ],
  ],
  [
    "Your acceptance",
    "5\u00A0h\u00A015\u00A0min",
    "It is small, it touches the account pages alone, and the kit's tokens already carry a dark theme.",
    [
      ["person", "Accept"],
      ["quiet", "Ask for changes"],
    ],
  ],
  [
    "Your word",
    "4\u00A0h\u00A035\u00A0min",
    "It opened a connection to the production orders database, which its brief does not name.",
    [
      ["quiet", "Clear it"],
      ["quiet", "Close it"],
    ],
  ],
] as const;

/**
 * Every item of the signed boards that waits for a person is the kit's.
 *
 * Scenario: the question, the acceptance and the word that the boards ask of their reader are drawn,
 * each with its two answers, small as at a desk and regular as on a phone.
 *
 * Expected behavior:
 * - the kit's six lists and the boards' are the same, and neither has one that the other lacks.
 */
test("every ask is drawn as the signed boards draw it", () => {
  const drawn = parts(
    ASKS.flatMap(([wants, waited, says, answers]) =>
      (["small", "regular"] as const).map((size) => (
        <Asks key={wants + size}>
          <Ask wants={wants} waited={waited} says={says}>
            {answers.map(([look, word]) => (
              <Button key={word} look={look} size={size} onPress={press}>
                {word}
              </Button>
            ))}
          </Ask>
        </Asks>
      )),
    ),
  );

  expect(drawn).toHaveLength(6);
  expect(drawn).toEqual(boards("k-items"));
});
