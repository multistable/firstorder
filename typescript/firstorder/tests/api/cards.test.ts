// SPDX-License-Identifier: Apache-2.0
// What the calls of cards take, by their types. `tsc` judges it: a body that the program reads, and
// that a type below does not hold, fails there. The tests of `crates/hosts/firstorder` make each call
// to the program, and by no type, since they hand each body over as JSON.
import { expect, test } from "vitest";

import { link } from "../../src/api/cards.ts";
import type { Target } from "../../src/contracts/card-view.ts";
import { Unanswered } from "../../src/send.ts";

/** The id of the card that a link points at. */
const OTHER = "019b5a3e-7c10-7000-8000-000000000002";

/**
 * What a link points at may be a text to its caller and to its reader, as the program takes it and gives it.
 *
 * Scenario: a card is tied to another, whose id is written out as a text, by a call at an address that is none, so that nothing is sent; and what a link of a card's view points at is written so too.
 *
 * Expected behavior:
 * - each is of its type, to the compiler;
 * - the call fails as unanswered, as every call at no address does.
 */
test("a link points at a card by its id", async () => {
  const seen: Target = { form: "card", locator: OTHER };

  const call = link(
    { url: "", token: "fo_laptop_made-up" },
    { org: "local", card: "FO-1", key: "link-1" },
    {
      link: "019b5a3e-7c10-7000-8000-000000000003",
      kind: "duplicate",
      target: { form: "card", locator: OTHER },
    },
  );

  await expect(call).rejects.toBeInstanceOf(Unanswered);
  expect(seen.locator).toBe(OTHER);
});
